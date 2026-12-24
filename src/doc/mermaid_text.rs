//! The diagram text measurer: Merman lays a label out at the width
//! Oryx's rasterizer paints it.
//!
//! Merman's own measurement is an estimate — deterministic and
//! font-agnostic — and its resvg-safe output sizes every State, ER and
//! Class label's box at that estimate. Oryx paints diagram text in its
//! embedded DejaVu Sans, which runs about a fifth wider than the
//! estimate, so laid out at the estimate each of those labels overran
//! its box — and, up to 0.11, which clipped them to it, lost its first
//! and last glyphs. Oryx therefore hands Merman the widths of the faces
//! it paints with: the advance widths read straight from the embedded
//! font tables, which is what the rasterizer sums for a run of glyphs.
//! Merman keeps its own wrapping rules and line heights.
//!
//! A glyph the embedded faces lack falls to a system font, which differs
//! per machine. The fullwidth scripts — the CJK languages among them —
//! paint one em per glyph in every one of them, so they measure one em;
//! anything else takes Merman's estimate, as it did before.

use std::sync::OnceLock;

use merman::svg::{
    DeterministicTextMeasurer, MeasurementProfileId, SvgEnvironment, TextMeasurementPolicy,
    TextMeasurementProfile, TextMeasurementProfileIdentity, TextMeasurer, TextStyle,
};
use ttf_parser::Face;
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

use crate::style::fonts::{BODY_BOLD, BODY_REGULAR, CODE_BOLD, CODE_REGULAR};

/// The font stack every diagram is laid out and painted in: the body
/// face Oryx embeds, with the generic family the rasterizer also
/// resolves to it.
pub(crate) const BODY_STACK: &str = "\"DejaVu Sans\", sans-serif";

/// The measurement profile's identity in Merman's render evidence.
/// Bump it when the widths below change.
pub(crate) const PROFILE_NAME: &str = "oryx-embedded-faces";
const PROFILE_VERSION: &str = "1";

/// Ink that crosses its advance — an oblique's last stroke, a glyph
/// drawn to its side bearing — still clips at a viewport edge that
/// clips, and shows past a ground painted to the line's width. A
/// pixel around a line keeps the antialiased edge of its end glyphs;
/// a centered line splits it between its two sides.
pub(crate) const INK_SLACK_PX: f64 = 1.0;

/// The two weights of each family Oryx paints a diagram with: the body
/// face, and the code face where a label asks for monospace. The
/// obliques share their upright twin's advances.
struct Faces {
    body: [Face<'static>; 2],
    code: [Face<'static>; 2],
}

/// The embedded faces, parsed once. `None` when a table fails to read —
/// the embedded bytes are fixed at build time, so this cannot happen
/// outside a broken build — and the caller then keeps Merman's estimate.
fn faces() -> Option<&'static Faces> {
    static FACES: OnceLock<Option<Faces>> = OnceLock::new();
    FACES
        .get_or_init(|| {
            let pair = |regular: &'static [u8], bold: &'static [u8]| {
                Some([Face::parse(regular, 0).ok()?, Face::parse(bold, 0).ok()?])
            };
            Some(Faces {
                body: pair(BODY_REGULAR, BODY_BOLD)?,
                code: pair(CODE_REGULAR, CODE_BOLD)?,
            })
        })
        .as_ref()
}

/// The scripts every fallback font draws one em wide: the Hangul jamo,
/// the CJK punctuation and radicals, kana, the ideographs, the Hangul
/// syllables, and the fullwidth forms.
fn is_fullwidth(c: char) -> bool {
    matches!(u32::from(c),
        0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE10..=0xFE19
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6)
}

/// The advance of one character, in CSS pixels at the style's size.
fn advance_px(face: &Face<'_>, c: char, style: &TextStyle) -> f64 {
    // Control and format characters shape to nothing: a line break a
    // candidate carries, the soft hyphen, the joiners.
    if matches!(
        c.general_category(),
        GeneralCategory::Control | GeneralCategory::Format
    ) {
        return 0.0;
    }
    if let Some(glyph) = face.glyph_index(c) {
        let em = f64::from(face.units_per_em());
        return f64::from(face.glyph_hor_advance(glyph).unwrap_or(0)) / em * style.font_size;
    }
    if is_fullwidth(c) {
        return style.font_size;
    }
    // A mark the face lacks still sits on the glyph before it.
    if matches!(
        c.general_category(),
        GeneralCategory::NonspacingMark | GeneralCategory::EnclosingMark
    ) {
        return 0.0;
    }
    DeterministicTextMeasurer::default()
        .measure(&c.to_string(), style)
        .width
}

/// A bold weight, as the rasterizer resolves it against the two weights
/// each embedded family ships: 600 and up rounds to the bold face.
fn is_bold(weight: Option<&str>) -> bool {
    match weight.map(str::trim) {
        Some("bold" | "bolder") => true,
        Some(other) => other.parse::<u16>().is_ok_and(|value| value >= 600),
        None => false,
    }
}

/// A font stack that ends in monospace or names a Courier: the code
/// face answers both.
fn is_monospace(family: Option<&str>) -> bool {
    family.is_some_and(|stack| {
        stack.split(',').any(|name| {
            let name = name
                .trim()
                .trim_matches(|c: char| c == '"' || c == '\'')
                .to_ascii_lowercase();
            name == "monospace" || name.contains("courier")
        })
    })
}

/// The width of one complete line, in CSS pixels: what the rasterizer
/// advances across its glyphs, plus the ink slack. Finite and never
/// negative, as the measurement contract requires.
pub(crate) fn line_width_px(text: &str, style: &TextStyle) -> f64 {
    let Some(faces) = faces() else {
        return DeterministicTextMeasurer::default()
            .measure(text, style)
            .width;
    };
    let family = if is_monospace(style.font_family.as_deref()) {
        &faces.code
    } else {
        &faces.body
    };
    let face = &family[usize::from(is_bold(style.font_weight.as_deref()))];
    let mut width = INK_SLACK_PX;
    for c in text.chars() {
        width += advance_px(face, c, style);
    }
    if text.is_empty() {
        0.0
    } else {
        width.max(0.0)
    }
}

/// The SVG environment every diagram renders under: Merman's
/// deterministic defaults, with text measured at the widths Oryx's
/// embedded faces paint.
pub(crate) fn svg_environment() -> SvgEnvironment {
    static POLICY: OnceLock<Option<TextMeasurementPolicy>> = OnceLock::new();
    let environment = SvgEnvironment::deterministic();
    let Some(policy) = POLICY
        .get_or_init(|| {
            faces()?;
            let measurer = DeterministicTextMeasurer::default().with_width_callback(line_width_px);
            let identity = TextMeasurementProfileIdentity::new(
                MeasurementProfileId::new(PROFILE_NAME).ok()?,
                PROFILE_VERSION,
            )
            .ok()?;
            Some(TextMeasurementPolicy::uniform(TextMeasurementProfile::new(
                identity, measurer,
            )))
        })
        .as_ref()
    else {
        return environment;
    };
    environment.with_text_measurement_policy(policy.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(size: f64) -> TextStyle {
        TextStyle {
            font_family: Some("\"DejaVu Sans\", sans-serif".to_string()),
            font_size: size,
            font_weight: None,
            font_style: None,
        }
    }

    fn close(got: f64, want: f64) -> bool {
        (got - want).abs() < 0.01
    }

    /// The advances come from the embedded face itself. `request
    /// changes` at 14 px is 116.79 px of advances in DejaVu Sans — the
    /// width its label viewport takes under the measurer — where
    /// Merman's estimate answers 88.9: the fifth by which the line ran
    /// past its box, and — while the viewport clipped — lost its end
    /// glyphs.
    #[test]
    fn widths_are_the_embedded_face_s_advances() {
        let style = style(14.0);
        assert!(
            close(
                line_width_px("request changes", &style),
                116.79 + INK_SLACK_PX
            ),
            "{}",
            line_width_px("request changes", &style)
        );
        let estimate = DeterministicTextMeasurer::default()
            .measure("request changes", &style)
            .width;
        assert!(
            estimate < line_width_px("request changes", &style) - INK_SLACK_PX - 10.0,
            "Merman's estimate ({estimate}) runs narrower than the painted text"
        );
        assert_eq!(line_width_px("", &style), 0.0);
    }

    /// Bold letters carry more advance than the same letters regular,
    /// and a wider letter more than a narrow one.
    #[test]
    fn weight_and_glyph_decide_the_advance() {
        let regular = style(14.0);
        let mut bold = style(14.0);
        bold.font_weight = Some("bold".to_string());
        assert!(line_width_px("Agent", &bold) > line_width_px("Agent", &regular));
        assert!(line_width_px("m", &regular) > line_width_px("i", &regular));
        assert!(line_width_px("300", &regular) > line_width_px("3", &regular));
    }

    /// A fullwidth glyph the face lacks measures one em; a combining
    /// mark, a joiner and a soft hyphen measure nothing.
    #[test]
    fn fullwidth_glyphs_take_an_em_and_invisible_ones_nothing() {
        let style = style(16.0);
        assert!(close(line_width_px("中", &style), 16.0 + INK_SLACK_PX));
        assert_eq!(line_width_px("中", &style), line_width_px("文", &style));
        assert_eq!(
            line_width_px("e\u{301}", &style),
            line_width_px("e", &style)
        );
        assert_eq!(
            line_width_px("a\u{200d}b", &style),
            line_width_px("ab", &style)
        );
        assert_eq!(
            line_width_px("co\u{ad}op", &style),
            line_width_px("coop", &style)
        );
    }

    /// A label that asks for monospace measures at the code face's
    /// fixed advance, whichever letter it holds.
    #[test]
    fn monospace_labels_measure_at_the_code_advance() {
        let mut style = style(14.0);
        style.font_family = Some("\"Courier New\", monospace".to_string());
        assert_eq!(line_width_px("iii", &style), line_width_px("WWW", &style));
        assert!(close(line_width_px("i", &style) - INK_SLACK_PX, 8.4));
    }

    /// The contract Merman holds the callback to: finite, never
    /// negative, scaling with the size.
    #[test]
    fn every_answer_is_finite_non_negative_and_scales() {
        let small = style(10.0);
        let large = style(20.0);
        for text in ["", " ", "\u{301}", "中文 Latin العربية 🙂", "\t\n"] {
            let width = line_width_px(text, &small);
            assert!(
                width.is_finite() && width >= 0.0,
                "{text:?} measures {width}"
            );
        }
        assert!(
            (line_width_px("wider", &large) - INK_SLACK_PX)
                > (line_width_px("wider", &small) - INK_SLACK_PX)
        );
    }

    /// The environment Oryx renders under is built, carries the
    /// profile, and stays deterministic otherwise.
    #[test]
    fn the_environment_measures_through_the_profile() {
        let routes = svg_environment().text_measurement_routes();
        assert!(routes
            .iter()
            .all(|route| { route.primary.profile().as_str() == PROFILE_NAME }));
    }
}
