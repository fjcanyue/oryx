# Merman 0.11 主题变量覆盖矩阵（Theme Coverage Inventory）

本文档是 Oryx ↔ Merman 的主题契约：固定 `merman = "=0.11.0"`（`Cargo.lock` pin，
`all-diagrams + complete-svg + math`，无 ELK）下，按 Diagram Family 记录 renderer
实际消费的颜色变量、视觉语义、语义类别、以及 Oryx 侧的语义角色来源。升级
Merman 后必须重新审计（重新核对本表），因为 family renderer 消费的变量可能改变。

数据来源（0.11）：`merman-render-0.11.0/src/svg/parity/`（公共 CSS 与 state 等
family 的 parity 输出）、各 family 自己的 `<family>/theme/` 目录（ER、Class、
Gantt、GitGraph、Pie、Architecture、Requirement、Quadrant、Treemap、TreeView、
Usecase、Venn、Packet、Ishikawa、EventModeling）、`src/config.rs`（`fontFamily`
等公共取值顺序），以及 `merman-core-0.11.0/src/theme.rs`（Mermaid 默认主题的
派生计算）。`src/diagram_theme/` 是 0.10 起的 `DiagramTheme` 编译层——Oryx 不
挂接 theme（不用 `RenderRequest::with_theme`），仅作对照。

## 0.11 重审计（2026-11-24）

机械核对（对 `merman-render` 非测试源码提取读取 themeVariables 的字面量）：

- **Oryx 投影的 76 个命名变量在 0.11 里全部仍被读取**，0 个失效（其中 59 个
  同时以裸名和 `themeVariables.<名>` 路径两种形式出现，17 个形式不变）；带索引的
  系列（`gitN`/`gitInvN`/`gitBranchLabelN`/`pieN`/`cScaleN`/`cScalePeerN`/
  `cScaleLabelN`/`cScaleInvN`/`vennN`/`fillTypeN`/`actorN`）全部仍被读取。
- **固定 selector 不变**，只是加了图 id 作用域：`#<id> .entityBox{fill:mainBkg;
  stroke:nodeBorder}`、`#<id> .relationshipLabelBox{fill:tertiaryColor;…}`、
  `#<id> .reqBox{fill:requirementBackground;…}`。`erEdgeLabelBackground` 仍只在
  主题名为 `redux-color`/`redux-dark-color` 时读取。
- **fontFamily**：`themeVariables.fontFamily` 优先于顶层键（legacy mirror 只在
  themeVariables 缺失时把顶层键复制过去）；Class 读取时顶层键优先。Oryx 现在
  **两级都写**同一个正文字体栈，GitGraph 提交标签不再落到 Mermaid 默认字体栈。
- **优先级不变**（单测 `frontmatter_theme_variables_outrank_the_host`）：
  图源 frontmatter / `%%{init}%%` 覆盖 site config，`classDef`/`style` 最高。
- **状态图标签颜色**：0.8 时 `stateLabelColor`/`transitionLabelColor` 落到
  Mermaid 12 默认主题的 `#28253D`，暗色主题下状态名与迁移标签不可读（0.7 为
  Oryx 文字色）；0.11 的默认主题派生改为跟随 `textColor`，暗色下回到
  `#F8F8F2`。Oryx 投影未改。

下表「Oryx 角色」一栏记录的是**意图**。实际由投影写入的只有 `src/doc/
mermaid_theme.rs` 的 `vars` 模块列出的那些：Common 的 `background`/`textColor`/
`lineColor`/`titleColor`/note 三项/cluster 两项，通用节点图的 primary/secondary/
tertiary 各三项加 `mainBkg`/`nodeBorder`/`nodeTextColor`/`edgeLabelBackground`，
以及 Sequence/Requirement/Gantt/GitGraph/Pie/Architecture/Quadrant/categorical
各节。**其余行不由 Oryx 写入**，取值来自 renderer 的回落链或默认主题。本次
全图族暗色渲染审查观察到的实际影响：

| 未投影变量 | 现象（暗色主题） | 处理 |
| --- | --- | --- |
| Gantt 关键任务文字（类 `critText0` 无专属规则，沿用 `taskTextColor`） | 深色字压在暗红色的 `critBkgColor` 条上，难读 | 既有缺口，待单独处理 |
| C4 关系标签 | `#444444`，很暗 | 既有缺口，待单独处理 |

与颜色并列的两条输出契约（`src/doc/mermaid.rs`、`src/doc/mermaid_text.rs`）：

- **画布底色走 `SvgOutputPolicy.root_background_color`**，不以宿主后处理器的
  形式挂在管线上：后处理器入口把任何处理器都当作公式封存之后的不透明修改，
  含数学公式的图会整张拒绝渲染。
- **文本按 Oryx 内置字体的实际 advance 测量**：resvg-safe 输出把 State/ER/Class
  标签裁剪到测量出的视口宽度，Merman 自己的估算比 DejaVu Sans 窄约 20%，
  不换测量就会切掉每个标签的首尾字形。

## 注入链路与优先级（0.11）

```text
Oryx site config → SourcePresentationConfig
  → MermaidEngine::with_site_config → Renderer::with_presentation_engine
  ├─ themeVariables = MermaidPresentation 投影 + fontFamily（全部显式）
  ├─ fontFamily（顶层，同一字体栈）
  └─ family_config 键（根级 diagram config，现时为空）
────────────────────────────────────────────────────────────
图源 frontmatter / %%{init}%%    → 在 site config 之上合并（用户配置优先）
classDef / style / inline style  → 最高（源码级样式）
```

0.7 的 `HostThemeProfile.roles → put_theme_roles` 派生层在 Oryx 路径中不经过
（Oryx 投影显式覆盖全部契约变量，含 git/pie/cScale/venn/fillType 全系列
categorical）；0.8 的 `HostTheme` 与 0.10 的 `DiagramTheme` 两套编译层 Oryx
均不使用。site config 里另有顶层 `fontFamily`（同一字体栈），供读取顶层键的
family 使用。

注意一个跨版本保持的契约细节（0.7–0.11 相同；0.11 按源码核对）：
`%%{init}%%` 里只写 `primaryColor` 不会派生进 flowchart 的节点填充——family
读的是 `themeVariables.mainBkg`（`svg/parity/flowchart/render_config.rs`），而
默认主题计算器只在 `mainBkg` 缺失时用主题默认主色兜底，不从 `primaryColor`
推导。用户要改节点
填充需直接写 `mainBkg`（Oryx 的投影两个都设，故 host 侧无此问题）。

Oryx 的投影：`MermaidPresentation`（`src/doc/mermaid_theme.rs`）= palette +
显式 theme_variables + family_config。Oryx 显式设置的变量全部写入
`theme_variables`，因此对 renderer 默认值保持确定胜出。

## 语义类别图例

- **Structural**：只能来自 canvas / surface* / label_surface / border / line / text。
- **Categorical**：数据系列区分，来自 series[]。
- **Status**：语义状态，来自 alerts（info/success/warning/danger 及其 status_surface）。
- **Accent**：高饱和强调，仅用于真正的强调标记。

## Common（所有 family 共享基础）

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `background` | 画布底色 | Structural | `canvas` |
| `textColor` | 基础文字 | Structural | `text` |
| `lineColor` | 连线/箭头基色 | Structural | `line` |
| `errorBkgColor` / `errorTextColor` | 错误占位 | Status | `danger` / `text` |
| `fontFamily` / `fontSize` | 字体 | — | body 字体 |

## 通用节点图（Flowchart / Class / State / Block / Ishikawa / Info）

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `primaryColor` / `mainBkg` | 节点填充 | Structural | `surface` |
| `nodeBorder` / `primaryBorderColor` | 节点描边 | Structural | `border` |
| `nodeTextColor` / `primaryTextColor` | 节点文字 | Structural | `text` |
| `titleColor` | 标题 | Structural | `text` |
| `tertiaryColor` | 次级容器/衍生底 | Structural | `label_surface` |
| `edgeLabelBackground` | 边标签底 | Structural | `label_surface` |
| `clusterBkg` / `clusterBorder` | 子图容器 | Structural | `surface_muted` / `border` |
| `arrowheadColor` | 箭头 | Structural | `line` |
| `stateBkg` / `stateBorder` / `stateLabelColor` | 状态节点 | Structural | `surface` / `border` / `text` |
| `transitionColor` / `transitionLabelColor` | 状态迁移 | Structural | `line` / `text` |
| `compositeBackground` / `compositeTitleBackground` | 组合状态底 | Structural | `canvas` |
| `altBackground` | 交替分区底 | Structural | `surface_muted` |
| `labelBackgroundColor` | 标签底 | Structural | `label_surface` |
| `rowOdd` / `rowEven` | 类图属性行交替底 | Structural | `surface` / `surface_alt` |
| `noteBkgColor` / `noteTextColor` / `noteBorderColor` | 注释框 | Structural | `surface_alt` / `text` / `border` |

## Sequence

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `actorBkg` | actor 盒填充 | Structural | `surface` |
| `actorBorder` | actor 盒描边 | Structural | `border` |
| `actorTextColor` | actor 文字 | Structural | `text` |
| `actorLineColor` | 生命线 | Structural | `line` |
| `signalColor` / `signalTextColor` | 消息线与文字 | Structural | `line` / `text` |
| `labelBoxBkgColor` | 控制块（loop/alt）标签底 | Structural | `label_surface` |
| `labelBoxBorderColor` | 控制块标签描边 | Structural | `border` |
| `labelTextColor` / `loopTextColor` | 控制块文字 | Structural | `text` |
| `activationBkgColor` / `activationBorderColor` | 激活条 | Structural | `surface_alt` / `border` |
| `sequenceNumberColor` | 消息序号 | Structural | `text` |
| `noteBkgColor` / `noteTextColor` / `noteBorderColor` | Note | Structural | `surface_alt` / `text` / `border` |

## ER

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `mainBkg` | `.entityBox` 填充 | Structural | `surface` |
| `nodeBorder` | `.entityBox` 描边 | Structural | `border` |
| `nodeTextColor` | 实体文字 | Structural | `text` |
| `lineColor` | `.relationshipLine` | Structural | `line` |
| `tertiaryColor` | `.relationshipLabelBox` 填充 | Structural | `label_surface` |
| `edgeLabelBackground` | 边标签底 | Structural | `label_surface` |
| `erEdgeLabelBackground` | ER 专属标签底 | — | **仅在 theme 名为 `redux-color`/`redux-dark-color` 时读取**（0.7–0.11 相同，0.11 位于 `er/theme/`）；Oryx 走 themeVariables 直通、无 theme 名，不生效，勿设置 |

## Requirement

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `requirementBackground` | 需求盒填充 | Structural | `surface` |
| `requirementBorderColor` | 需求盒描边 | Structural | `border` |
| `requirementTextColor` | 需求文字 | Structural | `text` |
| `relationColor` | 关系线 | Structural | `line` |
| `relationLabelBackground` | 关系标签底 | Structural | `label_surface` |
| `relationLabelColor` | 关系标签文字 | Structural | `text` |
| `requirementEdgeLabelBackground` | 元素标签底 | Structural | `label_surface` |
| `edgeLabelBackground` | 边标签底 | Structural | `label_surface` |

## Gantt

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `sectionBkgColor` | 分区底 | Structural | `surface_muted` |
| `sectionBkgColor2` | 分区底（第二色） | Structural | `surface_alt` |
| `altSectionBkgColor` | 交替分区底 | Structural | `surface_muted` |
| `gridColor` | 网格线 | Structural | `border` |
| `todayLineColor` | 今日线 | Accent | `accent` |
| `taskBkgColor` | 任务条 | Categorical | `series[0]` |
| `taskBorderColor` | 任务条描边 | Structural | `border` |
| `taskTextColor` | 任务条内文字 | Categorical | `on_series[0]` |
| `taskTextOutsideColor` | 条外文字 | Structural | `text` |
| `taskTextDarkColor` | 深色任务文字 | Structural | `text` |
| `taskTextClickableColor` | 可点击任务文字 | Accent | `accent` |
| `activeTaskBkgColor` | 活动任务条 | Categorical | `series[1]` |
| `activeTaskBorderColor` | 活动任务描边 | Accent | `accent` |
| `doneTaskBkgColor` / `doneTaskBorderColor` | 完成任务 | Structural | `surface_alt` / `border` |
| `critBkgColor` | 关键任务底 | Status | `status_surface(danger)` |
| `critBorderColor` | 关键任务描边 | Status | `danger` |
| `excludeBkgColor` | 排除区间底 | Structural | `surface_alt` |
| `vertLineColor` | 竖直刻度线 | Status | `warning` |
| `titleColor` / `titleTextColor` | 标题 | Structural | `text` |

## GitGraph

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `git0`..`git7` | 分支提交点/线 | Categorical | `series[0..8]`（超过 8 分支 renderer 循环取模） |
| `gitInv0`..`git7` | 分支反色（填充对比） | Categorical | `on_series[0..8]` |
| `gitBranchLabel0`..`git7` | 分支标签文字 | Categorical | `on_series[0..8]` |
| `commitLabelColor` / `commitLabelBackground` | 提交标签 | Structural | `text` / `label_surface` |
| `commitLineColor` | 提交连线 | Structural | `line` |
| `tagLabelColor` / `tagLabelBackground` / `tagLabelBorder` | 标签（tag） | Structural | `text` / `surface_alt` / `border` |

## Pie

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `pie1`..`pie12` | 扇区（按 label 顺序循环） | Categorical | `series[0..12]` |
| `pieStrokeColor` | 扇区间隔描边 | Structural | `canvas` |
| `pieOuterStrokeColor` | 外圈描边 | Structural | `border` |
| `pieTitleTextColor` | 标题 | Structural | `text` |
| `pieSectionTextColor` | 扇区文字 | Structural | `text` |
| `pieLegendTextColor` | 图例文字 | Structural | `text` |

## Categorical Scale（Timeline / Kanban / Mindmap / Treemap / Venn / Journey / XYChart / Radar）

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `cScale0`..`cScale11` | 分区/曲线/节点系列色 | Categorical | `series[N]` |
| `cScalePeer0`..`cScalePeer11` | 同系列伴随填充 | Categorical | `series[N]` |
| `cScaleLabel0`..`cScale11` | 系列标签文字 | Categorical | `on_series[N]` |
| `cScaleInv0`..`cScaleInv11` | 系列反色 | Categorical | `on_series[N]` |
| `venn1`..`venn12` | Venn 圆 | Categorical | `series[N]` |
| `vennTitleTextColor` / `vennSetTextColor` | Venn 文字 | Structural | `text` |
| `fillType0`..`fillType11` | Journey 面部/填充类型 | Categorical | `series[N]` |
| `actor0`..`actor11` | Journey 参与者 | Categorical | `series[N]` |
| `xyChart.plotColorPalette` | XY 曲线（逗号串） | Categorical | `series` joined |
| `xyChart.accentColor` | XY 强调色 | Categorical | `series[0]` |
| `xyChart.backgroundColor` | XY 画布 | Structural | `canvas` |
| `xyChart.titleColor` / 轴色 | XY 标题/轴 | Structural | `text` / `line` |
| `faceColor` | Journey 笑脸 | Structural | `surface` |
| `border2` | Journey 边框 | Structural | `border` |
| `tertiaryColor`（Timeline disabled_fill / Journey） | 禁用/衍生底 | Structural | `label_surface` |

## Architecture

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `archEdgeColor` / `archEdgeArrowColor` | 边与箭头 | Structural | `line` |
| `archGroupBorderColor` | 分组边框 | Structural | `border` |
| `textColor` / `lineColor` / `primaryBorderColor` | 基础 | Structural | `text` / `line` / `border` |

## Sankey

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `mainBkg` / `background` | 标签底 | Structural | `surface` / `canvas` |
| `textColor` | 标签文字 | Structural | `text` |
| `sankey.nodeColors`（diagram config） | 节点色映射 | Categorical | **按图配置，键为节点 id，主题层无法预知；0.7 默认内置 tableau10**。需要时由用户按图通过 frontmatter 覆盖 |

## Quadrant

| Variable | 视觉元素 | 类别 | Oryx 角色 |
| --- | --- | --- | --- |
| `quadrant1..4Fill` | 象限底 | Structural | `surface` / `surface_alt` / `canvas` / `surface_muted` |
| `quadrant1..4TextFill` | 象限文字 | Structural | `text` |
| `quadrantPointFill` | 数据点 | Categorical | `series[0]` |
| `quadrantPointTextFill` / `quadrantTitleFill` | 点/标题文字 | Structural | `text` |
| `quadrantInternal/ExternalBorderStrokeFill` | 象限分隔线 | Structural | `border` |

## 根级 diagram config（`site_config`，非 themeVariables）

0.7 由 `put_diagram_config` 从 host roles 自动派生以下配置；之后的等价派生
位于编译层（0.8 的 HostTheme、0.10 的 `DiagramTheme`），**Oryx 均不经过**。这些
family 的标题/标签等长尾颜色现在由 renderer 默认值或 themeVariables 解析，
分区/系列着色仍走 `cScaleN`（Oryx 已显式投影）：

| Config | 键 | 状态 |
| --- | --- | --- |
| `packet` | `startByteColor` 等 | renderer 默认;showcase QA 观察 |
| `treemap` | `titleColor`/`labelColor` 等 | 同上；分区按 `cScaleN`（已投影） |
| `radar` | `axisColor`/`graticuleColor` | renderer 默认 |
| `treeView`（themeVariables 嵌套） | `labelColor`/`lineColor` | themeVariables 可达 |
| `c4` | 20 组 `{prefix}_bg_color` 等 | renderer 默认 |
| eventmodeling（em*） | `emUiFill`…`emEventStroke` | renderer 默认 |
| `sankey` | `nodeColors`/`linkColor` 等 | **按图配置，键为节点 id，主题层无法预知**。需要时由用户按图通过 frontmatter 覆盖 |

若 showcase QA（`examples/mermaid-theme-showcase.md`）发现这些 family 的
长尾颜色与主题明显不符，再评估把对应键加进 `family_config` 投影（届时
`THEME_POLICY_VERSION` 递增）。

## 基线问题（本设计的直接动因，已由新投影修复）

| 现象 | 根因链 |
| --- | --- |
| Sequence actor 盒意外绿色 | 旧 `MermaidTheme::host_profile` 把 `surface_alt` 设为 `accent`（`text.link`）→ `put_theme_roles` 的 `actorBkg ← actor_background.or(surface_alt)` 吃到 accent |
| ER 关系标签 `contains` 意外绿色 | 同一 `surface_alt = accent` → `tertiaryColor ← surface_muted.or(surface_alt)` → `.relationshipLabelBox{fill:tertiaryColor}` |

修复后契约：`secondaryColor = surface_alt`、`tertiaryColor = label_surface`，
Accent 永不进入任何 structural fill。回归测试固定于
`src/doc/mermaid.rs` 与 `tests/mermaid_theme_matrix.rs`。
