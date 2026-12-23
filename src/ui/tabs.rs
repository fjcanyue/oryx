//! The tab strip above the document: the files open in this window, in
//! the order they opened, with the open file marked. A click on a tab
//! shows its file; a click on its cross, or a middle click, closes it.
//! Paint, layout and hit-testing live here. Which file is open is the
//! app's: a tab holds nothing of its document.
//!
//! The strip is as high as the sidebar's caption row and wears its
//! look, the active tab in full color with an accent underline and the
//! others at 60%, so the two read as one row of tabs across the window.

use std::path::{Path, PathBuf};

use crate::paint::painter::Painter;
use crate::style::fonts::BODY_FAMILY;
use crate::style::theme::Theme;
use crate::ui::overlay::{dim, hover_pill, secondary};
use crate::ui::parts::fit;
use crate::ui::scrollbar::STRIP_WIDTH;

/// The strip's height in logical units: the sidebar caption row's
/// (`parts::TABS_H`), so the two end on one line.
pub const HEIGHT: f32 = crate::ui::parts::TABS_H;
/// Where the first tab starts from the strip's left edge, and the room
/// between a tab's edge and what it holds.
const PAD: f32 = 10.0;
/// Between a label and the cross.
const GAP: f32 = 8.0;
/// The cross's width. Its place is kept on every tab, drawn or not, so
/// a tab keeps its width as the pointer moves over it.
const CLOSE_W: f32 = 18.0;
/// The narrowest a tab gets before the strip scrolls: room for a name
/// of some seven characters beside the cross.
const MIN_W: f32 = 112.0;
/// The label's size and top, the sidebar captions'.
const TEXT_SIZE: f32 = 15.0;
const TEXT_TOP: f32 = 7.0;
/// The mark of unsaved edits before the open file's name, and the room
/// it takes.
const DOT: f32 = 6.0;
const DOT_ROOM: f32 = 11.0;
/// How far one wheel line scrolls a strip that overflows.
const WHEEL_STEP: f32 = 48.0;

/// What stands under the pointer in the strip: a tab, or the cross of a
/// tab that shows one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Tab(usize),
    Close(usize),
}

impl Hit {
    /// The tab it is part of.
    pub fn index(self) -> usize {
        match self {
            Hit::Tab(index) | Hit::Close(index) => index,
        }
    }
}

/// The open files, in the order they opened, with what the last paint
/// placed for the mouse to read.
#[derive(Debug, Default)]
pub struct Tabs {
    files: Vec<PathBuf>,
    /// How far the strip is scrolled to the left, once the tabs do not
    /// fit.
    scroll: f32,
    /// The tab under the pointer.
    hover: Option<Hit>,
    /// Where the pointer last stood when the strip was asked, in the
    /// window's logical units: the tab under it is read again on every
    /// paint, since the tabs move under a pointer that stands still.
    pointer: Option<(f32, f32)>,
    /// The open file's tab, as last painted.
    active: Option<usize>,
    /// Each tab's x range in the window, as last painted.
    rects: Vec<(f32, f32)>,
    /// The strip's x range in the window, as last painted.
    span: (f32, f32),
    /// How far the strip can scroll.
    max_scroll: f32,
    /// The next paint brings the open file's tab whole into view.
    reveal: bool,
    /// The tabs moved since the pointer's tab was read: the next paint
    /// reads it again.
    rehover: bool,
}

/// What a tab is called: the file's name. A path that ends in none, a
/// drive or a parent row, shows as written.
pub fn title(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// The path as a reader writes it, for the tip over a tab. A canonical
/// path comes off Windows with a verbatim prefix (`\\?\C:\notes\a.md`,
/// and `\\?\UNC\server\share` for a network folder), which no one types.
pub fn shown_path(path: &Path) -> String {
    let text = path.display().to_string();
    match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_string(),
    }
}

/// The width a tab takes for a label `text_w` wide, when nothing
/// squeezes it. `dot` says the label follows the mark of unsaved edits.
pub(crate) fn natural(text_w: f32, dot: bool) -> f32 {
    PAD + if dot { DOT_ROOM } else { 0.0 } + text_w + GAP + CLOSE_W
}

/// The tabs' widths in an available `avail`: their own when they fit,
/// else each narrowed to an equal share and no narrower than `MIN_W`.
/// Past that the tabs keep `MIN_W` and the strip scrolls by what is
/// left over, the second answer.
pub(crate) fn widths(natural: &[f32], avail: f32) -> (Vec<f32>, f32) {
    if natural.is_empty() || natural.iter().sum::<f32>() <= avail {
        return (natural.to_vec(), 0.0);
    }
    let cap = (avail / natural.len() as f32).max(MIN_W);
    let widths: Vec<f32> = natural.iter().map(|w| w.min(cap)).collect();
    let over = (widths.iter().sum::<f32>() - avail).max(0.0);
    (widths, over)
}

/// The tab that takes the place of the one at `index` once that is
/// gone: the one at its right, else the last one before it.
pub(crate) fn neighbor(files: &[PathBuf], index: usize) -> Option<PathBuf> {
    files
        .get(index + 1)
        .or_else(|| index.checked_sub(1).and_then(|before| files.get(before)))
        .cloned()
}

impl Tabs {
    pub fn new() -> Tabs {
        Tabs::default()
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// The file joins the strip at its right end, unless it stands
    /// there already. The next paint shows its tab.
    pub fn open(&mut self, path: &Path) {
        if self.position(path).is_none() {
            self.files.push(path.to_path_buf());
        }
        self.reveal = true;
        self.rehover = true;
    }

    /// Where the file's tab stands, if it has one.
    pub fn position(&self, path: &Path) -> Option<usize> {
        self.files.iter().position(|file| file == path)
    }

    /// The file of the tab at `index`.
    pub fn path(&self, index: usize) -> Option<&Path> {
        self.files.get(index).map(PathBuf::as_path)
    }

    /// The tab of `from` now shows `to`: a file saved under another
    /// name keeps its place. A `to` that had a tab of its own loses it.
    pub fn renamed(&mut self, from: &Path, to: &Path) {
        if let Some(index) = self.position(from) {
            if self.position(to).is_some() {
                self.files.remove(index);
            } else {
                self.files[index] = to.to_path_buf();
            }
        }
        self.reveal = true;
        self.rehover = true;
    }

    /// Takes the tab at `index` out. `neighbor` says which tab to open
    /// in its place, read before. The strip keeps its scroll: a tab in
    /// the background goes without the tabs in view moving, so several
    /// close in a row under the pointer. A tab that stood out of view to
    /// the left takes its width off the scroll.
    pub fn remove(&mut self, index: usize) {
        let placed = (self.rects.len() == self.files.len())
            .then(|| self.rects.get(index).copied())
            .flatten();
        if let Some((_, to)) = placed {
            let (left, _) = self.span;
            if to <= left + PAD {
                self.scroll = (self.scroll - self.rects[index].1 + self.rects[index].0).max(0.0);
            }
        }
        if index < self.files.len() {
            self.files.remove(index);
        }
        self.hover = None;
        self.rects.clear();
        self.rehover = true;
    }

    /// The tab to open once the one at `index` closes.
    pub fn neighbor(&self, index: usize) -> Option<PathBuf> {
        neighbor(&self.files, index)
    }

    /// The next paint brings the open file's tab whole into view.
    pub fn reveal(&mut self) {
        self.reveal = true;
    }

    /// Scrolls the strip by wheel `lines`. Answers whether the strip
    /// scrolls at all: one that fits leaves the wheel to the document.
    pub fn wheel(&mut self, lines: f32) -> bool {
        if self.max_scroll <= 0.0 {
            return false;
        }
        self.scroll = (self.scroll + lines * WHEEL_STEP).clamp(0.0, self.max_scroll);
        self.rehover = true;
        true
    }

    /// What stands under the pointer, in the window's logical units,
    /// read off the last paint; the pointer's tab is remembered, and
    /// its cross shows from then on. None off the strip.
    pub fn hover(&mut self, x: f32, y: f32) -> Option<Hit> {
        self.pointer = Some((x, y));
        self.hover = self.hit(x, y);
        self.hover
    }

    /// The pointer left the window.
    pub fn leave(&mut self) -> bool {
        self.pointer = None;
        self.hover.take().is_some()
    }

    /// The tab under the pointer, as far as the strip knows.
    pub fn hovered(&self) -> Option<Hit> {
        self.hover
    }

    fn hit(&self, x: f32, y: f32) -> Option<Hit> {
        if self.rects.len() != self.files.len() || !(0.0..HEIGHT).contains(&y) {
            return None;
        }
        let (left, right) = self.span;
        if x < left || x >= right {
            return None;
        }
        let index = self
            .rects
            .iter()
            .position(|(from, to)| *from <= x && x < *to)?;
        // The cross shows on the open tab and on the one under the
        // pointer, so it is hit there and nowhere else.
        let shows_cross =
            Some(index) == self.active || matches!(self.hover, Some(hit) if hit.index() == index);
        let on_cross = x >= self.rects[index].1 - PAD - CLOSE_W;
        Some(if on_cross && shows_cross {
            Hit::Close(index)
        } else {
            Hit::Tab(index)
        })
    }

    /// The tab's x range in the window as last painted.
    #[cfg(test)]
    pub(crate) fn rect(&self, index: usize) -> Option<(f32, f32)> {
        self.rects.get(index).copied()
    }

    /// How far the strip is scrolled.
    #[cfg(test)]
    pub(crate) fn scroll(&self) -> f32 {
        self.scroll
    }

    /// Paints the strip from `x0` across `width`, in the window's
    /// logical units. `active` is the open file's tab, `dirty` whether
    /// that file has unsaved edits: its tab carries the mark. The
    /// rectangles of the paint stay for the mouse. Answers whether the
    /// tab under the pointer is another's than it was: the tabs moved
    /// since the pointer last asked, and its tip and its hand are to be
    /// read again.
    pub fn draw(
        &mut self,
        painter: &mut Painter,
        theme: &Theme,
        x0: f32,
        width: f32,
        active: Option<usize>,
        dirty: bool,
    ) -> bool {
        let ui = &theme.ui;
        painter.fill(x0, 0.0, width, HEIGHT, 0.0, ui.sidebar_bg);
        self.active = active;
        self.span = (x0, x0 + width);
        self.rects.clear();
        if self.files.is_empty() {
            self.max_scroll = 0.0;
            let moved = std::mem::take(&mut self.rehover);
            return self.pointer.is_some() && moved;
        }
        // Every label is measured as the open tab's, the bold one: a tab
        // keeps its width when the open file changes.
        let natural: Vec<f32> = self
            .files
            .iter()
            .enumerate()
            .map(|(index, path)| {
                let w = painter.measure(&title(path), BODY_FAMILY, TEXT_SIZE, 700);
                natural(w, Some(index) == active && dirty)
            })
            .collect();
        let avail = (width - PAD - STRIP_WIDTH).max(0.0);
        let (widths, max_scroll) = widths(&natural, avail);
        self.max_scroll = max_scroll;
        // Where each tab starts before the strip's scroll.
        let starts: Vec<f32> = widths
            .iter()
            .scan(0.0, |at, w| {
                let start = *at;
                *at += w;
                Some(start)
            })
            .collect();
        let was_scroll = self.scroll;
        if self.reveal {
            self.reveal = false;
            if let Some(index) = active.filter(|index| *index < widths.len()) {
                let (from, to) = (starts[index], starts[index] + widths[index]);
                if to - self.scroll > avail {
                    self.scroll = to - avail;
                } else if from < self.scroll {
                    self.scroll = from;
                }
            }
        }
        self.scroll = self.scroll.clamp(0.0, max_scroll);
        let moved = std::mem::take(&mut self.rehover) || self.scroll != was_scroll;
        // A strip with no pointer over it has no tab of the pointer's
        // to be another's.
        let mut moved = self.pointer.is_some() && moved;
        let hover = self.hover;
        painter.clip(Some((x0, 0.0, width, HEIGHT)));
        for (index, path) in self.files.iter().enumerate() {
            let from = x0 + PAD + starts[index] - self.scroll;
            let w = widths[index];
            self.rects.push((from, from + w));
            let is_active = Some(index) == active;
            let dot = is_active && dirty;
            let hovered = matches!(hover, Some(hit) if hit.index() == index);
            // The tab under the pointer wears the sidebar's pointed
            // pill; its label, like the active tab's, is in full color.
            if hovered && !is_active {
                painter.fill(
                    from + 2.0,
                    4.0,
                    w - 4.0,
                    HEIGHT - 8.0,
                    6.0,
                    hover_pill(ui.sidebar_fg),
                );
            }
            let label = fit(
                &title(path),
                w - PAD - GAP - CLOSE_W - if dot { DOT_ROOM } else { 0.0 },
                |text| painter.advances(text, BODY_FAMILY, TEXT_SIZE, 700),
            );
            painter.text(
                from + PAD + if dot { DOT_ROOM } else { 0.0 },
                TEXT_TOP,
                &label,
                BODY_FAMILY,
                TEXT_SIZE,
                if is_active { 700 } else { 400 },
                if is_active || hovered {
                    ui.sidebar_fg
                } else {
                    secondary(ui.sidebar_fg)
                },
            );
            if dot {
                painter.fill(
                    from + PAD,
                    (HEIGHT - DOT) / 2.0,
                    DOT,
                    DOT,
                    DOT / 2.0,
                    ui.sidebar_fg,
                );
            }
            if is_active || hovered {
                let (cx, cy) = (from + w - PAD - CLOSE_W / 2.0, HEIGHT / 2.0);
                let on_cross = matches!(hover, Some(Hit::Close(at)) if at == index);
                let color = if on_cross {
                    ui.sidebar_fg
                } else {
                    dim(ui.sidebar_fg)
                };
                painter.line(cx - 3.5, cy - 3.5, cx + 3.5, cy + 3.5, 1.4, color);
                painter.line(cx - 3.5, cy + 3.5, cx + 3.5, cy - 3.5, 1.4, color);
            }
            if is_active {
                painter.fill(from, HEIGHT - 2.0, w, 2.0, 1.0, ui.sidebar_dir);
            }
        }
        painter.clip(None);
        // The tabs move under a pointer that stands still: one closes
        // or opens, the strip scrolls, the window gives the strip
        // another width. The tab under the pointer is read again on the
        // fresh paint, and the caller hears that its tip is another's.
        if let Some((x, y)) = self.pointer {
            let under = self.hit(x, y);
            if under != self.hover {
                self.hover = under;
                moved = true;
            }
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::fonts::FontStore;
    use crate::style::theme::Rgba;
    use tiny_skia::Pixmap;

    fn tab(name: &str) -> PathBuf {
        PathBuf::from(format!("/notes/{name}"))
    }

    /// Paints the strip `w` wide into a fresh canvas.
    fn painted(
        tabs: &mut Tabs,
        theme: &Theme,
        fonts: &mut FontStore,
        w: u32,
        active: Option<usize>,
        dirty: bool,
    ) -> Pixmap {
        let mut pixmap = Pixmap::new(w, HEIGHT as u32).unwrap();
        let mut painter = Painter::new(&mut pixmap, fonts, None, 1.0);
        tabs.draw(&mut painter, theme, 0.0, w as f32, active, dirty);
        pixmap
    }

    /// Paints the strip `w` wide and answers whether the tab under the
    /// pointer is another's than it was.
    fn repaint(
        tabs: &mut Tabs,
        theme: &Theme,
        fonts: &mut FontStore,
        w: u32,
        active: Option<usize>,
    ) -> bool {
        let mut pixmap = Pixmap::new(w, HEIGHT as u32).unwrap();
        let mut painter = Painter::new(&mut pixmap, fonts, None, 1.0);
        tabs.draw(&mut painter, theme, 0.0, w as f32, active, false)
    }

    fn rgba(pixmap: &Pixmap, x: f32, y: f32) -> (u8, u8, u8, u8) {
        let p = pixmap.pixel(x as u32, y as u32).unwrap();
        (p.red(), p.green(), p.blue(), p.alpha())
    }

    fn opaque(c: Rgba) -> (u8, u8, u8, u8) {
        (c.r, c.g, c.b, 255)
    }

    /// Whether two places in the strip are the same to the pixel.
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn a_file_joins_once_at_the_right_end() {
        let mut tabs = Tabs::new();
        assert!(tabs.is_empty());
        tabs.open(&tab("a.md"));
        tabs.open(&tab("b.md"));
        tabs.open(&tab("a.md"));
        assert_eq!(tabs.len(), 2, "a file with a tab keeps it");
        assert_eq!(tabs.position(&tab("a.md")), Some(0));
        assert_eq!(tabs.position(&tab("b.md")), Some(1));
        assert_eq!(tabs.path(1), Some(tab("b.md").as_path()));
        assert_eq!(tabs.path(2), None, "no tab past the end");
    }

    #[test]
    fn the_neighbor_is_the_tab_at_the_right_else_the_one_before() {
        let files = [tab("a.md"), tab("b.md"), tab("c.md")];
        assert_eq!(neighbor(&files, 0), Some(tab("b.md")));
        assert_eq!(neighbor(&files, 1), Some(tab("c.md")));
        assert_eq!(neighbor(&files, 2), Some(tab("b.md")), "the last tab's");
        assert_eq!(neighbor(&files[..1], 0), None, "nothing left");
        assert_eq!(neighbor(&[], 0), None);
    }

    #[test]
    fn the_widths_are_the_tabs_own_until_they_do_not_fit() {
        assert_eq!(widths(&[], 300.0), (vec![], 0.0));
        assert_eq!(widths(&[100.0, 120.0], 220.0), (vec![100.0, 120.0], 0.0));
        // An equal share each, the narrow one keeping its own width.
        assert_eq!(widths(&[200.0, 100.0], 240.0), (vec![120.0, 100.0], 0.0));
        // No narrower than the minimum: the strip scrolls.
        let (widths, over) = widths(&[200.0, 200.0], 150.0);
        assert_eq!(widths, vec![MIN_W, MIN_W]);
        assert_eq!(over, 2.0 * MIN_W - 150.0);
    }

    #[test]
    fn the_title_is_the_file_name() {
        assert_eq!(title(Path::new("/notes/plan.md")), "plan.md");
        assert_eq!(title(Path::new("notes\\plan.md")), "plan.md");
        assert_eq!(title(Path::new("plan.md")), "plan.md");
        assert_eq!(title(Path::new("..")), "..", "a parent row has no name");
    }

    #[test]
    fn a_verbatim_path_reads_as_written() {
        let path = Path::new(r"\\?\C:\notes\plan.md");
        assert_eq!(title(path), "plan.md", "the tab names the file");
        assert_eq!(
            shown_path(path),
            r"C:\notes\plan.md",
            "the tip writes the path"
        );
        assert_eq!(
            shown_path(Path::new(r"\\?\UNC\server\share\a.md")),
            r"\\server\share\a.md",
            "a network folder"
        );
        assert_eq!(shown_path(Path::new("/home/me/a.md")), "/home/me/a.md");
    }

    #[test]
    fn a_file_saved_under_another_name_keeps_its_tab() {
        let mut tabs = Tabs::new();
        tabs.open(&tab("a.md"));
        tabs.open(&tab("b.md"));
        tabs.renamed(&tab("a.md"), &tab("saved.md"));
        assert_eq!(tabs.position(&tab("saved.md")), Some(0), "in its place");
        assert_eq!(tabs.position(&tab("a.md")), None);
        // Onto a file that has a tab: that one stands, the first goes.
        tabs.renamed(&tab("saved.md"), &tab("b.md"));
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs.path(0), Some(tab("b.md").as_path()));
    }

    #[test]
    fn a_press_lands_on_a_tab_and_on_its_cross() {
        let theme = Theme::default_dark();
        let mut fonts = FontStore::new();
        let mut tabs = Tabs::new();
        tabs.open(&tab("notes.md"));
        tabs.open(&tab("plan.md"));
        assert_eq!(tabs.hover(20.0, HEIGHT / 2.0), None, "nothing painted yet");
        let _ = painted(&mut tabs, &theme, &mut fonts, 600, Some(0), false);
        let (a0, a1) = tabs.rect(0).unwrap();
        let (b0, b1) = tabs.rect(1).unwrap();
        assert!(a0 >= PAD && a1 > a0 && b0 >= a1 && b1 < 600.0 - STRIP_WIDTH);
        assert_eq!(tabs.hover(a0 + 2.0, HEIGHT / 2.0), Some(Hit::Tab(0)));
        // The open tab shows its cross.
        assert_eq!(
            tabs.hover(a1 - PAD - 2.0, HEIGHT / 2.0),
            Some(Hit::Close(0))
        );
        // Another tab shows it once the pointer is on the tab.
        tabs.hover(b0 + 2.0, HEIGHT / 2.0);
        assert_eq!(
            tabs.hover(b1 - PAD - 2.0, HEIGHT / 2.0),
            Some(Hit::Close(1)),
            "under the pointer"
        );
        assert!(tabs.leave());
        assert_eq!(tabs.hover(b1 - PAD - 2.0, HEIGHT / 2.0), Some(Hit::Tab(1)));
        assert_eq!(tabs.hover(a1 - PAD - 2.0, 0.0), Some(Hit::Close(0)));
        assert_eq!(tabs.hover(a0 + 2.0, HEIGHT), None, "under the strip");
        assert_eq!(tabs.hover(b1 + 40.0, HEIGHT / 2.0), None, "past the tabs");
    }

    #[test]
    fn the_open_tab_wears_the_accent_and_the_others_stay_plain() {
        let theme = Theme::default_dark();
        let mut fonts = FontStore::new();
        let mut tabs = Tabs::new();
        tabs.open(&tab("notes.md"));
        tabs.open(&tab("plan.md"));
        let pixmap = painted(&mut tabs, &theme, &mut fonts, 600, Some(1), false);
        let (a0, _) = tabs.rect(0).unwrap();
        let (b0, _) = tabs.rect(1).unwrap();
        let bg = opaque(theme.ui.sidebar_bg);
        assert_eq!(rgba(&pixmap, a0 + 2.0, 2.0), bg, "the strip's ground");
        assert_eq!(rgba(&pixmap, 598.0, 2.0), bg);
        assert_eq!(
            rgba(&pixmap, b0 + 30.0, HEIGHT - 1.5),
            opaque(theme.ui.sidebar_dir),
            "the open tab's underline"
        );
        assert_eq!(
            rgba(&pixmap, a0 + 30.0, HEIGHT - 1.5),
            bg,
            "no underline under another tab"
        );
        // No line of the strip's own runs under the tabs: the row ends
        // as the sidebar's captions do, with the underline alone.
        assert_eq!(rgba(&pixmap, a0 + 30.0, HEIGHT - 0.5), bg);
        assert_eq!(rgba(&pixmap, 598.0, HEIGHT - 0.5), bg);
    }

    #[test]
    fn a_strip_that_overflows_scrolls_and_brings_the_open_tab_back() {
        let theme = Theme::default_dark();
        let mut fonts = FontStore::new();
        let mut tabs = Tabs::new();
        for index in 0..12 {
            tabs.open(&tab(&format!("{index}.md")));
        }
        let _ = painted(&mut tabs, &theme, &mut fonts, 300, Some(0), false);
        let first = tabs.rect(0).unwrap();
        assert_eq!(first.0, PAD, "the first tab starts at the strip's left");
        assert!(tabs.wheel(1.0), "the wheel is the strip's");
        assert!(tabs.scroll() > 0.0);
        let _ = painted(&mut tabs, &theme, &mut fonts, 300, Some(0), false);
        assert!(tabs.rect(0).unwrap().0 < PAD, "the first tab scrolled out");
        // The last tab, opened, comes whole into view.
        tabs.open(&tab("11.md"));
        let _ = painted(&mut tabs, &theme, &mut fonts, 300, Some(11), false);
        let (from, to) = tabs.rect(11).unwrap();
        assert!(from >= PAD, "the open tab's left edge: {from}");
        assert!(to <= 300.0 - STRIP_WIDTH, "its right edge: {to}");
        // A strip that fits leaves the wheel alone.
        let mut fits = Tabs::new();
        fits.open(&tab("a.md"));
        let _ = painted(&mut fits, &theme, &mut fonts, 600, Some(0), false);
        assert!(!fits.wheel(3.0));
        assert_eq!(fits.scroll(), 0.0);
    }

    #[test]
    fn the_wheel_stops_at_the_strip_ends() {
        let theme = Theme::default_dark();
        let mut fonts = FontStore::new();
        let mut tabs = Tabs::new();
        for index in 0..12 {
            tabs.open(&tab(&format!("{index}.md")));
        }
        let _ = painted(&mut tabs, &theme, &mut fonts, 300, Some(0), false);
        assert!(tabs.wheel(-5.0), "an overflowing strip takes the wheel");
        assert_eq!(tabs.scroll(), 0.0, "no further than the left end");
        tabs.wheel(1000.0);
        let end = tabs.scroll();
        assert!(end > 0.0);
        tabs.wheel(1000.0);
        assert_eq!(tabs.scroll(), end, "no further than the right end");
    }

    #[test]
    fn a_removed_tab_leaves_nothing_for_the_mouse_until_the_next_paint() {
        let theme = Theme::default_dark();
        let mut fonts = FontStore::new();
        let mut tabs = Tabs::new();
        tabs.open(&tab("a.md"));
        let _ = painted(&mut tabs, &theme, &mut fonts, 600, Some(0), false);
        let (from, _) = tabs.rect(0).unwrap();
        assert!(tabs.hover(from + 2.0, HEIGHT / 2.0).is_some());
        tabs.remove(0);
        assert_eq!(tabs.rect(0), None);
        assert_eq!(tabs.hover(from + 2.0, HEIGHT / 2.0), None);
        tabs.remove(7);
        assert!(tabs.is_empty());
    }

    #[test]
    fn a_tab_closed_in_the_background_leaves_the_tabs_in_view_where_they_are() {
        let theme = Theme::default_dark();
        let mut fonts = FontStore::new();
        let mut tabs = Tabs::new();
        for index in 0..12 {
            tabs.open(&tab(&format!("{index}.md")));
        }
        let _ = painted(&mut tabs, &theme, &mut fonts, 300, Some(11), false);
        let end = tabs.scroll();
        let hidden_left = tabs.rect(0).unwrap();
        assert!(
            hidden_left.1 <= PAD,
            "scrolled to its end, the first tab is out of view"
        );
        let last = tabs.rect(11).unwrap();
        // The last tab goes: the strip comes back by its width, its end
        // staying on the strip's.
        tabs.remove(11);
        let _ = painted(&mut tabs, &theme, &mut fonts, 300, Some(10), false);
        assert!(
            near(tabs.scroll(), end - (last.1 - last.0)),
            "{}",
            tabs.scroll()
        );
        let kept: Vec<(f32, f32)> = (0..11).map(|index| tabs.rect(index).unwrap()).collect();
        // A tab out of view to the left goes: it takes its width off the
        // scroll, and the tabs in view keep their places.
        tabs.remove(0);
        let _ = painted(&mut tabs, &theme, &mut fonts, 300, Some(9), false);
        assert!(
            near(
                tabs.scroll(),
                end - (last.1 - last.0) - (hidden_left.1 - hidden_left.0)
            ),
            "{}",
            tabs.scroll()
        );
        for index in 0..10 {
            assert!(
                near(tabs.rect(index).unwrap().0, kept[index + 1].0),
                "tab {index} keeps its place"
            );
        }
    }

    #[test]
    fn the_tab_under_a_still_pointer_is_read_again_once_the_tabs_move() {
        let theme = Theme::default_dark();
        let mut fonts = FontStore::new();
        let mut tabs = Tabs::new();
        for name in ["a.md", "b.md", "c.md"] {
            tabs.open(&tab(name));
        }
        assert!(
            !repaint(&mut tabs, &theme, &mut fonts, 600, Some(0)),
            "no pointer"
        );
        let (from, _) = tabs.rect(1).unwrap();
        assert_eq!(tabs.hover(from + 2.0, HEIGHT / 2.0), Some(Hit::Tab(1)));
        assert!(
            !repaint(&mut tabs, &theme, &mut fonts, 600, Some(0)),
            "nothing moved"
        );
        // The tab under the pointer goes: the one at its right takes its
        // place, and the pointer's tab is that one now.
        tabs.remove(1);
        assert!(repaint(&mut tabs, &theme, &mut fonts, 600, Some(0)));
        assert_eq!(tabs.hovered(), Some(Hit::Tab(1)));
        // The strip scrolls under the pointer: the tab leaves it.
        let mut many = Tabs::new();
        for index in 0..12 {
            many.open(&tab(&format!("{index}.md")));
        }
        let _ = painted(&mut many, &theme, &mut fonts, 300, Some(0), false);
        let (from, _) = many.rect(1).unwrap();
        assert_eq!(many.hover(from + 2.0, HEIGHT / 2.0), Some(Hit::Tab(1)));
        assert!(!repaint(&mut many, &theme, &mut fonts, 300, Some(0)));
        assert!(many.wheel(4.0));
        assert!(repaint(&mut many, &theme, &mut fonts, 300, Some(0)));
        assert_ne!(
            many.hovered(),
            Some(Hit::Tab(1)),
            "the strip moved under it"
        );
        // The pointer gone, the strip's moves are no one's.
        assert!(many.leave());
        many.remove(0);
        assert!(!repaint(&mut many, &theme, &mut fonts, 300, Some(0)));
        assert_eq!(many.hovered(), None);
        many.wheel(1.0);
        assert!(!repaint(&mut many, &theme, &mut fonts, 300, Some(0)));
    }
}
