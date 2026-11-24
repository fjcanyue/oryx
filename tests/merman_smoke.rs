//! The dependency probe: Merman 0.11, strict parsing, the resvg-safe
//! pipeline, one trivial flowchart. It proves the toolchain and feature
//! set (`complete-svg` plus `math`, no ELK) before any production code
//! names the crate.

use merman::svg::{SvgOutputPolicy, SvgPipelinePreset, SvgRenderOptions};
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
        },
    );
    let output = renderer.render(request).expect("the renderer succeeds");
    let RenderOutput::Svg(Some(svg)) = output else {
        panic!("a flowchart is detected");
    };
    let (svg, _evidence) = svg.into_parts();
    assert!(svg.starts_with("<svg"), "an svg document, got: {svg:.60}");
    assert!(svg.contains("viewBox="), "the size rides the viewBox");
}

/// The feature set the license and the parity baseline both rest on:
/// the ELK engine — translated Eclipse ELK sources, EPL-2.0, which
/// cannot go into Oryx's GPL-3.0-only binary — stays out, Cytoscape
/// carries the layout, and math labels stay in. `math` is the one that
/// can go quietly: the `complete-svg` aggregate implied it until 0.10
/// and stopped, so nothing but this assertion misses it.
#[test]
fn the_compiled_feature_set_leaves_elk_out_and_keeps_math() {
    assert!(
        !merman::svg::layout_elk_available(),
        "the ELK engine (EPL-2.0) is not compiled into an Oryx build"
    );
    assert!(
        merman::svg::layout_cytoscape_available(),
        "Cytoscape is the compiled layout engine"
    );
    assert!(
        merman::svg::math_available(),
        "`math` is named beside `complete-svg`: the aggregate no longer implies it"
    );
}
