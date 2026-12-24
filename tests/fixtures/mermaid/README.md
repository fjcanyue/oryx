# Mermaid fixtures

Real diagram sources the renderer is judged against. A fixture is a
`.mmd` file holding exactly the fenced block content a document carries.

## Reproducing the artifacts

```
ORYX_DUMP_MERMAID=1 cargo test --test mermaid_fixtures
```

writes, per fixture, the adapter's own svg and the png Oryx's raster
path makes of it, under `target/mermaid-debug/` (override with
`ORYX_DUMP_MERMAID_DIR`). Without the variable nothing is written: the
product path stays pure memory. Compare the png against the Mermaid
Live Editor rendering of the same source — readable, nothing severely
overlapped — rather than pixel-for-pixel.

## state_cjk_business_flow.mmd

The business state flow (中文状态 + 长 transition label + 分支 + 回边)
whose rendering triggered the Merman migration. The labels
`排障后人工重跑（幂等重装）` and `Init()/InitialVar 任一步非0(71xx错误码)`
are verbatim from the original document; the states around them keep
the same shape: branches, back edges, long CJK labels, `[*]` ends.

### Baseline: mermaid-rs-renderer 0.3.1 — FAIL

Observed in the dumped artifacts:

- transition labels overlap each other
- nodes overlap labels
- CJK text placement incorrect
- back edge layout compressed

### Merman 0.7.0 — PASS (2026-09-22)

Judged on the dumped artifacts under both palettes against the
acceptance checklist (not pixel-perfect against the Mermaid Live
Editor):

- state nodes do not overlap each other, under light and dark
- transition labels do not cover states
- the three parallel edges around 正常运行/升级中 stay
  distinguishable; boxes may touch, reading does not break
- CJK text stays inside its label backgrounds, long labels wrap
- back edges (故障→未安装, 降级运行→正常运行) carry their own paths
- `[*]` start and end nodes present and correct
- the automated layers hold: finite sizes, no NaN/Infinity, no native
  `<foreignObject>`, every fixture rasterizes through Oryx's own
  `decode`

Remaining known imperfection, accepted: Merman spaces the labels of
parallel back-and-forth state edges tightly; per the migration design
no offset patching happens host-side. Fixtures judged 7–9/10 readable;
`state_cjk_business_flow` 7/10, every other fixture 9–10/10.

## Merman 0.11.0 — PASS (2026-11-24)

Upgraded from 0.8.0; the compatibility baseline moves from mermaid.js
12.1.0 to 12.3.0. The same checklist, judged on the dumped artifacts
under both palettes:

- every fixture renders and rasterizes through Oryx's own `decode`;
  no native `<foreignObject>`;
- state names and transition labels read in both palettes. Under 0.8
  the dark palette had painted them `#28253D` on `#21222C` — the
  Mermaid 12 default theme's text color, a regression the 0.8 gate
  missed because it looked at separation and overlap only. 0.11
  derives them from `textColor` again.
- `state_back_edge`: the round-trip labels `submit` and `request
  changes` are separate, and every label is whole;
- `state_cjk_business_flow`: the long CJK labels wrap inside their
  backgrounds, no severe overlap.

Sizes against 0.8: 18 of the 22 dumps changed, all through the layout
of labels. The three families whose labels the resvg-safe output clips
— State, ER, Class — now measure their text with Oryx's embedded faces
(`src/doc/mermaid_text.rs`), so a label takes the width it paints at:
`state_back_edge` 259 → 307, `class_basic` 153 → 191, `er_basic`
363 → 381. The rest moved by a few pixels (`flowchart_cjk_long`
1516 → 1519, `sequence_cjk` 659 → 661, `mindmap_cjk` 583x392 →
594x397).

Two behaviors of 0.11's output needed the adapter changed, beyond the
engine API (`MermaidEngine`, `SourcePresentationConfig`):

- **Label viewports.** The resvg-safe output clips each State, ER and
  Class label to the box Merman's text estimate sizes, and the
  estimate runs about a fifth narrower than DejaVu Sans. Under the
  estimate every such label lost its first and last glyphs (`submit`
  read `ubmi`, `BOOKMARK` read `)OOKMAR`); labels are now measured at
  the embedded faces' own advances.
- **Formulas.** `math` is named beside `complete-svg` (the aggregate
  stopped implying it in 0.10), and the canvas moved from a host
  postprocessor to `SvgOutputPolicy`: a postprocessor of the host's
  own is an opaque edit after the formulas are sealed, and the
  renderer then refuses the whole diagram.

The 30-node branching stress figure of `tests/mermaid_perf.rs`, which
0.8 rejected 0.04% over its selector budget, renders again.

## Merman 0.13.1 — PASS (2026-12-23)

Upgraded from 0.11.0. The renderer's input semantics move to mermaid.js
13.0.0; the SVG Oryx consumes stays the Mermaid 12.4.1 Parity markup, now
asked for by name (`SvgOutputProfile::MermaidV12Parity`), because 0.13's
default output profile sends a plain diagram to its Compact producer. The
engine API the adapter uses is unchanged; the two layout engines 0.11
built in became features (`layout-dagre`, `layout-cytoscape`), and both
are kept, since 0.13 fails a family whose engine is missing instead of
drawing it another way.

The automated layers hold, and an A/B against 0.11 — the eleven fixtures
under both palettes, each version dumped with `ORYX_DUMP_MERMAID=1 cargo
test --test mermaid_fixtures` — reads:

- eight of the 22 dumps are pixel-identical (`flowchart_basic`,
  `flowchart_cjk_long`, `sequence_cjk`, `pie_basic`, under both palettes);
- twelve keep their size to a tenth of a pixel and differ in 0.4–3.3% of
  their pixels: antialiasing at the edges, since paths are now written
  with `H`/`V`/`Z` and arcs, and in ER the fill of the cardinality
  markers, whose circles now take the canvas color rather than the node
  fill;
- `mindmap_cjk` changes layout, 594x397 → 625x162. Under Mermaid 13
  semantics a mindmap takes the built-in tidy tree — the root in the
  middle, the branches alternating sides — where 0.11 drew it with Dagre
  as a graph of boxes. Kept: it is how Mermaid draws one.

The SVGs are a fifth to a third smaller for flowcharts and state diagrams.

One change in the output needed a test rewritten rather than the adapter:
the State, ER and Class label viewports are no longer clipped
(`overflow: visible`). Their width — and the ground painted under an edge
label — still comes from the text measurement, so labels are still
measured with Oryx's embedded faces, and
`every_label_viewport_holds_its_line` now also covers Mindmap and
Requirement, whose viewports still clip.

## Throughput (2026-09-22, Windows, release, one core of the dev box)

`cargo test --release --test mermaid_perf -- --ignored --nocapture`:

| case | latency | size |
| --- | --- | --- |
| simple flowchart | 4.4 ms | 86×174 |
| real CJK state (`state_cjk_business_flow`) | 28.7 ms | 969×714 |
| large state (40 states, third branching) | 168 ms | 105×4264 |
| large sequence (6 actors × 40 messages) | 3.9 ms | 1250×1931 |
| large flowchart (30 nodes + 30 branches) | 41 ms | 6117×1682 |
| 10 diagrams | 201 ms total | ~20 ms each |
| 50 diagrams | 1.05 s total | ~21 ms each |

Per-diagram cost stays flat as the count grows, so the per-render
`HeadlessRenderer` construction and host-theme compilation cost
nothing worth caching — the pool workers (1–4, unchanged) absorb the
load off the UI thread. Release binary: 33.0 MB with Merman against
22.6 MB before (+10.4 MB, the parity layout stack). Memory is not
instrumented; the MediaCache byte budget is unchanged.
