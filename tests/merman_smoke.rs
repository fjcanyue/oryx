//! The dependency probe: Merman 0.13, strict parsing, the Parity
//! producer through the resvg-safe pipeline, one trivial flowchart. It
//! proves the toolchain and feature set (`parity-svg`, the two layouts,
//! `math`, no ELK) before any production code names the crate.

use merman::svg::{SvgOutputPolicy, SvgOutputProfile, SvgPipelinePreset, SvgRenderOptions};
use merman::{
    MermaidEngine, OperationControl, ParseOptions, RenderOutput, RenderRequest, Renderer,
    SourcePresentationConfig, SvgRequest,
};

#[test]
fn a_trivial_flowchart_renders_through_the_resvg_safe_pipeline() {
    let renderer = Renderer::new()
        .with_presentation_engine(
            MermaidEngine::new()
                .with_site_config(SourcePresentationConfig::from_value(serde_json::json!({}))),
        )
        .with_parse_options(ParseOptions::strict());
    let request = RenderRequest::svg(
        "flowchart TD\n    A --> B",
        OperationControl::new(),
        SvgRequest {
            options: SvgRenderOptions::default(),
            pipeline: Some(
                SvgOutputPolicy {
                    preset: SvgPipelinePreset::ResvgSafe,
                    root_background_color: Some("#ffffff".to_string()),
                    ..SvgOutputPolicy::default()
                }
                .pipeline(),
            ),
            ..SvgRequest::default()
        }
        .with_output_profile(SvgOutputProfile::MermaidV12Parity)
        .with_prefer_shoal_layout(false),
    );
    let output = renderer.render(request).expect("the renderer succeeds");
    let RenderOutput::Svg(Some(svg)) = output else {
        panic!("a flowchart is detected");
    };
    assert_eq!(
        svg.output_profile(),
        SvgOutputProfile::MermaidV12Parity,
        "the Parity producer answered"
    );
    let (svg, _evidence) = svg.into_parts();
    assert!(svg.starts_with("<svg"), "an svg document, got: {svg:.60}");
    assert!(svg.contains("viewBox="), "the size rides the viewBox");
}

/// The feature set the license and the parity baseline both rest on:
/// the ELK engine — translated Eclipse ELK sources, EPL-2.0, which
/// cannot go into Oryx's GPL-3.0-only binary — stays out; Dagre and
/// Cytoscape, the engines every family rendered with up to 0.11, are
/// in — since 0.13 a family whose engine is missing fails instead of
/// rendering — and math labels stay in. `math` is the one that can go
/// quietly: the `complete-svg` aggregate implied it until 0.10 and
/// stopped, so nothing but this assertion misses it.
#[test]
fn the_compiled_feature_set_leaves_elk_out_and_keeps_math() {
    assert!(
        !merman::svg::layout_elk_available(),
        "the ELK engine (EPL-2.0) is not compiled into an Oryx build"
    );
    assert!(
        merman::svg::layout_dagre_available(),
        "Dagre is compiled: the graph families' own engine"
    );
    assert!(
        merman::svg::layout_cytoscape_available(),
        "Cytoscape is compiled: the architecture family's engine"
    );
    assert!(
        merman::svg::math_available(),
        "`math` is named on its own: no aggregate implies it"
    );
}
