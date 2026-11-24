//! Renderer throughput numbers, printed, never asserted: timings vary
// with machine and load, so they gate nothing. Run explicitly with
//!     cargo test --release --test mermaid_perf -- --ignored --nocapture
//! and read the numbers into the migration report.

use std::time::Instant;

use oryx::doc::mermaid::{render, MermaidPresentation};

fn business_flow() -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("mermaid")
            .join("state_cjk_business_flow.mmd"),
    )
    .expect("the fixture reads")
}

/// Thirty nodes, every node also branching: routing work, not just a
/// chain.
fn large_flowchart() -> String {
    let mut source = String::from("flowchart LR\n");
    for i in 0..30 {
        source.push_str(&format!("    N{i} --> N{}\n", i + 1));
        source.push_str(&format!("    N{i} -->|分支处理| F{i}\n"));
    }
    source
}

/// A state chain long enough to push the layout, with a third of the
/// states branching through a detour state and back.
fn large_state() -> String {
    let mut source = String::from("stateDiagram-v2\n    [*] --> S0\n");
    for i in 0..30 {
        source.push_str(&format!("    S{i} --> S{}\n", i + 1));
        if i % 3 == 0 {
            source.push_str(&format!("    S{i} --> D{i}: 分支检测\n"));
            source.push_str(&format!("    D{i} --> S{}: 分支恢复\n", i + 1));
        }
    }
    source.push_str("    S30 --> [*]\n");
    source
}

/// Six participants, forty CJK messages.
fn large_sequence() -> String {
    let mut source = String::from("sequenceDiagram\n");
    for p in 0..6 {
        source.push_str(&format!("    participant P{p}\n"));
    }
    for i in 0..40 {
        source.push_str(&format!(
            "    P{}->>P{}: 消息调用编号{i}\n",
            i % 6,
            (i + 1) % 6
        ));
    }
    source
}

fn timed(label: &str, source: &str) {
    let start = Instant::now();
    match render(
        source,
        &MermaidPresentation::from_oryx(&oryx::style::theme::Theme::default_dark()),
    ) {
        Ok(out) => println!(
            "{label}: {:?} ({} x {})",
            start.elapsed(),
            out.width as u32,
            out.height as u32
        ),
        // Merman admits rendering work through fixed internal budgets.
        // The 30-node branching stress figure sat 0.04% over one under
        // 0.8 and landed in the error panel; 0.11 lifts that false
        // rejection and the figure renders. A larger one can still be
        // refused, and the ceilings are internal consts with no
        // resource-policy override, so record a refusal and move on
        // rather than gate the report; every other failure stays hard.
        Err(oryx::doc::mermaid::MermaidError::Render(msg)) if msg.contains("resource limit") => {
            println!("{label}: SKIPPED ({msg})")
        }
        Err(err) => panic!("renders: {err}"),
    }
}

#[test]
#[ignore]
fn renderer_throughput() {
    timed("simple flowchart", "flowchart TD\n    A --> B");
    timed("real CJK state", &business_flow());
    timed("large state", &large_state());
    timed("large sequence", &large_sequence());
    timed("large flowchart", &large_flowchart());
    for count in [10, 50] {
        let source = business_flow();
        let start = Instant::now();
        for _ in 0..count {
            render(
                &source,
                &MermaidPresentation::from_oryx(&oryx::style::theme::Theme::default_dark()),
            )
            .expect("renders");
        }
        let total = start.elapsed();
        println!("{count} diagrams: {total:?} ({:?} each)", total / count);
    }
}
