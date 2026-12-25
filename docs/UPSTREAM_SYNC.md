# 上游同步与本地迭代

## 当前基线

- Fork：`https://github.com/fjcanyue/oryx`，远端名 `origin`。
- 上游：`https://github.com/wmahfoudh/oryx`，远端名 `upstream`。
- 本次功能基线：上游 **v1.5.0**。标签 `v1.5.0` 指向 `90459f6`（`chore: 1.5.0`）；2026-12-23 合入的是其后的 `upstream/main` 提交 `636827b`（v1.5.0 之后的 3 个维护提交：分发配方、winget 描述、README 图片），自上次的 `6eb94ff` 起共 197 个提交。当前已合入的上游位置是 `636827b`。此前：2026-12-01 合入 v1.4.0（`5f02805`，134 个提交），2026-12-04 合入其后的 `6eb94ff`（6 个文档提交）。
- 历次同步合并都直接落在 `main` 上：`404028b`（v1.2.2）、`b12f265`（v1.3.0）、`8425db9`（v1.4.0）、`1936e04`（v1.4.0 之后的文档提交）、`c7232da`（v1.5.0：合并前的本地提交 `8b7df1f`，共同祖先 `6eb94ff`）。
- 本次对象来自 `.source/oryx` 的 Git 仓库，以 `git fetch <本地路径> +main:refs/remotes/upstream/main` 更新跟踪分支，再 `git merge --no-commit --no-ff upstream/main`，绕开 GitHub fetch 的 SSL 中断。
- 包版本随上游为 `1.5.0`，本地 Mermaid 使用 Merman `=0.13.1`，`Cargo.toml` 的最低 Rust 版本仍为 **1.95**（Merman 0.13 的下限），不能退回上游的 1.89（上游 `Cargo.toml` 至今仍写 1.89）；`rust-toolchain.toml` 随上游钉在 1.100.1，构建实际用的就是它。
- Mermaid 渲染器（Merman `=0.13.1`，2026-12-24 从 0.11 升级）：特性是 `all-diagrams + parity-svg + layout-dagre + layout-cytoscape + math`。`complete-svg` 已不存在；0.11 内置的 Dagre 和 `complete-svg` 带上的 Cytoscape 在 0.13 各自成特性，缺引擎的图族直接报错，所以两个都留。请求上显式写 `with_output_profile(MermaidV12Parity)` 和 `with_prefer_shoal_layout(false)`：0.13 的默认输出档是 Auto，会把不带设置的图交给 Compact 生产器，那套标记没有 Mermaid 的类名和 themeVariables，主题投影钉不住；Shoal 布局本构建没编入，写死是为了防止特性并集哪天把它带进来。适配只在 `src/doc/mermaid.rs`，逐项见 `docs/MERMAN_THEME_COVERAGE.md` 的 “0.13.1 重审计”。可见变化三处：思维导图改用 tidy-tree 布局（Mermaid 13 的画法）；State/ER/Class 的标签视口不再裁切，宽度仍取自内置字体测量，所以测量保留；ER 基数标记的圆圈改用画布色。`RENDERER_VERSION` 升到 `oryx-merman-0.13-v1`，旧缓存全部失效。单测 `every_clipped_label_viewport_holds_its_line` 改名为 `every_label_viewport_holds_its_line`，并把 Mindmap、Requirement 纳入检查。
- HTML 解析器的版本（随 Merman 0.13.1 升级）：`html5ever` 和 `markup5ever_rcdom` 写的是 0.40（上游 0.39）。原因是 Merman 的标记解析在 0.40 上，留在 0.39 会让 HTML 解析器进两份。代价是 `src/doc/html.rs`（4 处）和 `src/doc/epub.rs`（2 处）里的 `.local.as_ref()` 改成了 `.local.as_str()`——0.40 的 `Atom` 多了一个 `AsRef` 实现，`as_ref()` 推断不出类型。**合并上游时保留这两行依赖和这 6 处改动**；上游哪天自己升到 0.40 也会做同样的改动。`roxmltree` 没动（仍是上游的 0.20）：0.21 是 Merman 的行、0.20 是 usvg 的行，Oryx 站在哪一边都是两份。
- 按键路由（上游 1.4.0）：`app.rs` 的按键阶梯改写为 `route::first` 和 `route::after`，次序是问题、全局开关、对话框、字段、编辑器或页面、余下的命令，规则在 `src/input/route.rs` 里有穷举测试。fork 的 Files 标签搜索视图排在编辑器或页面之前，它未认领的按键照旧落到 `edit_key` 和余下的规则；`/` 打开文件搜索挂在 `after` 无动作时，只在阅读态。更早的约定不变：fork 的调用统一传上游的 `key` 变量（有修饰键时为 Latin 键，否则为逻辑键）；上游 `Regex` 命令（find bar 的 `Alt+R`）与 fork sidebar 搜索的 `Alt+R` 作用域不同，共存。
- 输入法（上游 1.4.0）：上游自带输入法实现（`src/input/method.rs`，设置项 `Input method`，上游**默认关闭**，**fork 改为默认开启**，见下一条）。fork 原先自写的 IME 实现已删除，由它接管；侧栏搜索框作为一个输入法站点接入（`method::At::with_sidebar_search`、`CommitTo::SidebarSearch`），组合文本画在字段里。
- 输入法默认值（fork 与上游的有意差异，2026-12-11）：合并前 fork 的输入法常开；上游设置项默认关闭，合入后没打开它的窗口完全无法输入中文——winit 在 Windows 上建窗时解除输入法关联，只有 `set_ime_allowed(true)` 才恢复，而它只在设置开启且光标所在处接收文本时才调用。改动点：`src/platform/config.rs`（`Config::default` 的 `input_method: true`、测试 `the_input_method_starts_on_and_a_save_keeps_it_off`）、`src/ui/help.rs` 的输入法提示、FEATURES.md 的 “Input methods”、两份 README 的限制条目、CHANGELOG、`tests/field/input-method.md` 的开头。没有该键的旧配置读作开启；关闭会写入 `input_method = false` 并保留。上游若改动这些位置，合并时保留 fork 的默认开启，不要按上游测试名改回去。
- 视图（上游 1.4.0）：滚动与等待中的定位请求集中到 `View`（`src/app/view.rs`），每帧断言“同一时刻只有一个等待请求”。fork 的搜索跳转在落地前调用 `view.drop_waits()`。纵向坐标统一为 `DocY`（`f64`），`layout_mermaid` 系列与 `image_at` 已随之修改。
- `sidebar::fit` 采纳上游 widths 闭包（一次 shaping 的性能修复）；fork 的 `fit_with_source_len`（搜索高亮需要字节前缀长度）保留 measure 闭包签名，两者并存。上游 1.5.0 把 `fit` 挪到了 `parts`（`parts::fit`，签名不变），`fit_with_source_len` 仍在 `sidebar.rs`。
- 命令集（上游 1.5.0）：上游删掉了 `ExportSettings`（`Ctrl+Shift+P` 现在同样导出，PDF 的设置成了设置对话框的一个分页），新增 `Focus`、`Typewriter`。`Command::ALL` 共 70 项：上游 68 项加 fork 的 `SearchInFiles`、`CloseTab`；route 的用例数测试仍写 `Command::ALL.len() + 1`，不要改回字面量。
- 窗口的行与标签栏（上游 1.5.0）：上游把窗口分成 `Rows`（页面上方的留白、页面、下方的留白、状态栏），`redraw` 里读出 `top_px`（留白）、`view_px`、`bar_px`、`above_px`（状态栏之上的高度，也是侧栏的高度）。fork 的标签栏接在它上面，规则是“标签栏以下才是上游说的窗口”：
  - `App::rows(window_h)` 先减去 `top_px()`（标签栏的物理高度），所以 `Rows` 只描述标签栏以下的部分；`viewport_h()` 因此已经是页面的可用高度。
  - `page_top()` 是标签栏加留白。`pointer_y()` 必须经 `page_pointer_y(cursor.y, top_px(), rows.margin, rows.view)` 换算：先从窗口坐标减掉标签栏高度，再减页面留白并夹到页面行内。**上游的 `pointer_y()` 只调用 `page_y(cursor.y, rows.margin, rows.view)`，完全不认识 fork 的标签栏；合并 `src/app.rs` 时不能直接采用上游版本，也不能只保留 `page_y` 而丢掉 `page_pointer_y`。** 否则查看模式和编辑模式的点击、拖选、双击选词、三击选段、Shift 扩选、链接命中都会整体偏移一个标签栏高度（2026-12-25 已修复，回归测试 `the_tab_strip_is_taken_off_the_pointer_before_the_page_margin`）。`scrollbar_press()` 里 `y = pointer_y()` 已经是页面坐标，轨道点击跳转必须传 `drag_to(y)`，不要写成 `drag_to(cursor.y)`。fork 原先各处用 `view_y()` 做的换算都由这两个方法接管（上游在调用点统一用 `page_top()`，`drag_to` 里再减一次条带高度就重复了）；`view_y()`/`view_ui_y()` 只剩浮动条的命中测试和 `on_strip()` 在用。
  - `redraw` 里 `page_at`（页面的首行）是标签栏加留白，`doc_at`（文档列在标签栏下的首行）是查找、跳转、路径三个浮动条合成的地方：它们的画布高 `above_px`，用 `view_ui_y()` 命中。输入法的光标区域和组合文本框按 `page_top()` 平移。
  - 标签栏的画布是窗口宽、`strip_px` 高，从侧栏右缘起画，之后由侧栏的画布盖住左侧。窗口比标签栏还矮时 `strip_px` 取窗口高度（上游没有限制窗口的最小尺寸）。
  - **上游以后新增读取窗口高度或指针 y 的代码时：文档列的东西要用 `self.rows(size.height)`、`pointer_y()`/`page_top()`，或者减去 `top_px()`；窗口级的东西（状态栏、通知、对话框、侧栏、工具提示）不用。**
- 侧栏（上游 1.5.0）：上游重写了侧栏。`Sidebar::scene()` 产出纯数据的 `Scene`，`Kept::show` 只在场景变化时重画保留画布；新增固定行（`..` 与“定位打开的文件”“主目录”两个图标，`SideClick::Show`）、细滚动条（指针在列表上或滚动后一秒内显示，`note_scroll`、`bar_hides_at`、`end_bar_time`）、`moved_to`、`reveal_current`、`settle`。fork 的搜索视图没有并入 `Scene`，做法是：
  - `search_active()` 时 `redraw` 走 `Kept::show_search`，每帧由 `Sidebar::paint_search` 整幅重画（查询框的光标会闪烁，结果会陆续到达），画完把保留的场景置空，关闭搜索时树会重画一遍。
  - 几何：`list_top()` 在搜索视图下是 `sidebar_search::results_top()`，查询行占的是固定行的位置，固定行不画；`list_extent` 返回搜索结果的滚动与行数（`SidebarSearchState::row_count`）；`settle` 在搜索视图下只夹紧结果的滚动，不消耗树的 `reveal`（从搜索结果打开的文件，关闭搜索后树仍会滚到它那一行）。
  - 交互：`search_click` 和 `search_row_at` 处理结果行（先条带的滑块，后行；与树一致，滑块现在可以拖）；`hover_at` 在搜索视图下没有固定行的悬停。选中行移动导致结果滚动时调用 `note_scroll()`，细滚动条才会出现。
  - `sidebar_search.rs`：行底色改用 `parts::pill`，放大镜画在 `paint_tabs` 里（Files 标题格的右端，颜色随该标题），`draw_triangle` 保持 `pub(crate)`。
- 指针与悬停（上游 1.5.0）：`update_hover` 改成了返回“是否有变化”的 `read_pointer`，由 `point()` 和每帧的 `redraw` 调用。fork 的标签悬停（手形光标、整条路径的提示、关闭叉）移植在里面：`on_tab` 参与光标和提示，标签栏盖住的页面不读链接；指针离开窗口或有拖拽占用时 `read_pointer` 调 `tabs.leave()`。标签在静止的指针下移动后（`tabs.draw` 返回 true），`about_to_wait` 改调 `point()` 重读。
- 标签栏的样式（跟随上游 1.5.0 的侧栏外观）：`tabs::HEIGHT` 取 `parts::TABS_H`；活动标签全色并带强调色下划线，其余 60%，指针下的标签用侧栏的 `hover_pill`；条带不再画自己的底线（上游的侧栏标题行已经没有）。
- 其他随上游改动的小适配：图片查看器的说明条改用 `parts::field_box`（静息字段的造型；旧搜索栏胶囊的常量已不存在）；`close_document` 补 `cfg.measures = wanted_measures()`（上游 1.5.0 的行距随文档种类而定，`open_file` 新增了这一行）；`show_notice` 带上了类别（`Done`/`Failed`/`Info`）。
- 工具链与本地验证（2026-12-23）：`rust-toolchain.toml` 是 1.100.1，本机没有装；这台机器的磁盘接近全满，装它并全量重编依赖会把盘写满，所以这次合并在本机用 `cargo +1.99.1` 验证（代码在 1.99.1 上也编译，`Cargo.toml` 的下限仍是 1.95）。结果见“兼容处理与回归范围”。GitHub 上的 `Fork regression checks` 当时是停用状态，1.100.1 上的结果没有跑过。

本地已经设置 `upstream` 远程和 `git config --local rerere.enabled true`。它们是本机 Git 配置，不会随代码克隆；新机器需要重新设置。`rerere` 记录每次冲突的解法，今后相同冲突可以复用，但仍需审查和测试。

## 保留真实的合并历史

同步使用 Git 三方合并，保留上游提交作为 merge commit 的第二个父节点。这样下一次 Git 从最近的上游共同祖先计算差异，只处理新增变化。

不要用整目录覆盖、逐个 cherry-pick 全部上游提交，或把上游同步 PR squash 成一个普通提交。这些做法会丢失上游祖先关系，后续重复处理已经合过的变化。同步 PR 使用 **Create a merge commit**；本地功能 PR 可以按项目习惯整理提交。

完成同步时，用独立的 merge commit 记录两个父节点；不要仅保存文件变更后丢弃合并状态。工作区里未跟踪的设计文档（`docs/MERMAID_*.md`）不属于同步提交；逐个暂存实际解决的文件，不要使用 `git add .` 将它们混入。

## 下次升级流程

下面以将来的 `v1.6.0` 为示例；实际执行时替换为已经发布并确认的标签。命令中的 `rtk` 是本项目的终端代理。历次同步都直接在 `main` 上合并（见“当前基线”）；走下面的同步分支时，多出的只是合并前的一道 CI，其余步骤相同。

首次克隆后设置：

```sh
rtk git remote add upstream https://github.com/wmahfoudh/oryx.git
rtk git config --local rerere.enabled true
```

先确认工作区干净，再更新远端；已有未提交工作先独立保存，不与升级混在一起：

```sh
rtk git status --short
rtk git fetch upstream
rtk git fetch upstream tag v1.6.0
rtk git switch main
rtk git pull --ff-only origin main
rtk git switch -c sync/upstream-v1.6.0
rtk git merge-base HEAD v1.6.0
rtk git diff --stat v1.5.0 v1.6.0
rtk git merge --no-ff --no-commit v1.6.0
```

如果上游已在 `.source/oryx` 更新，也可只从本地导入所需标签，无需联网：

```sh
rtk git -C .source/oryx status --short
rtk git -C .source/oryx show --no-patch v1.6.0
rtk git fetch --no-tags ./.source/oryx refs/tags/v1.6.0:refs/tags/v1.6.0
```

本地导入读取已提交的标签对象，不会带入 `.source/oryx` 中未提交的文件。不要强制覆盖同名标签；若标签冲突，先核实来源。`upstream/main` 只是观察上游开发的跟踪分支，发布升级以明确标签为准。

处理冲突后，逐个暂存实际解决的文件，检查不存在未解决项，再验证：

```sh
rtk git diff --name-only --diff-filter=U
rtk git diff --cached --stat
rtk cargo check --workspace --all-targets --locked -j 1
rtk cargo test --workspace --locked -j 1
rtk git diff --check v1.6.0 -- src Cargo.toml Cargo.lock docs .github
rtk git commit -m "Merge upstream/main: 上游 v1.6.0 合入"
```

然后将同步分支推送到自己的 fork，创建 PR，等待 `Fork regression checks`。合并同步 PR 时保留 merge commit。下一次发布就以这次标签作为增量审查起点。

`Cargo.lock` 优先保留两侧已锁定的依赖。只有合并后的 `Cargo.toml` 确实要求更新时，才让 Cargo 修正锁文件并审查差异；不要借同步运行全量 `cargo update`。锁文件有冲突时逐块保留两侧已钉的版本（v1.4.0 这次是 `rustix` 1.1.6 与 `thiserror` 2.0.21 并存，另加上游新增的 `memchr` 依赖项），再以 `cargo check --locked` 校验。v1.5.0 这次：上游删掉了 `chrono` 和它的依赖链（jiff、defmt、portable-atomic、windows-core 等），`serde_json` 升到 1.0.157，`syntect` 改指 `vendor/syntect`；fork 的 `thiserror` 2.0.21 保留（上游仍是 2.0.18），`hashbrown` 0.17.1 同时带 `equivalent`（fork 的依赖图）和 `foldhash`（上游经 `hashlink` 引入），oryx 的 `fancy-regex` 指向 0.21.0（0.20.2 仍是 merman 的）。按块手工合完后 `cargo metadata --locked` 报需要更新；让 cargo 自己修正时，它只改了三处 `fancy-regex` 的指向和两条条目的排序。

Windows 上默认并发编译多个测试程序可能耗尽提交内存并报“页面文件太小”（1455）。先使用 `-j 1` 降低编译并发，不要因此删除锁文件或升级依赖。CI 同样使用单个构建任务。

若磁盘或 PDB 调试符号生成成为瓶颈，可执行 `rtk cargo test --workspace --locked -j 1 --config profile.test.debug=0`。这只关闭测试构建的调试符号，仍保留断言及完整测试；CI 默认使用此设置。清理构建缓存前确认路径在本项目 `target/` 内，不要改动源码或用户配置。

`tests/fixtures/huge.rs` 和 `huge.md` 不入库，按需生成。上游 1.4.0 起 `layout::rows` 的一个单测读取 `huge.rs`，全新检出（CI runner 也是）没有它，该测试会以 NotFound 失败。跑测试前先生成：

```sh
cargo test --test perf dump_huge_fixture -- --ignored
```

## 本地扩展的边界

| 扩展 | 主要独立代码 | 与上游接触的位置 | 升级时重点验证 |
| --- | --- | --- | --- |
| Mermaid | `src/doc/mermaid.rs`、`src/doc/mermaid_text.rs`、`src/doc/mermaid_theme.rs` | `BlockKind`、Markdown 解析、媒体缓存、布局（`layout_mermaid`、`DocY`）、HTML/PDF 导出；`Cargo.toml` 的 `merman`、`html5ever`、`markup5ever_rcdom` 三行和 `src/doc/html.rs`、`src/doc/epub.rs` 的 6 处 `as_str()` | 新增文档遍历是否覆盖 Mermaid；异步渲染、中文、主题切换、复制与导出；合并后 Parity 输出档与两个布局特性还在 |
| 图片查看器 | `src/ui/viewer.rs` | `src/ui/overlay.rs`（`scroll_at`、`refine_at`）、`src/app.rs`（`open_viewer`、`overlay_result`、滚轮分发）、`src/layout/engine.rs` 的 `image_at`；说明条借用 `parts::field_box` 的字段造型 | 点击图片或图表、滚轮缩放、`0`/`1`、`Ctrl+C`；上游改 `Overlay` trait、滚轮分发或重绘流程时 |
| Workspace search | `src/workspace_search/`、`src/ui/sidebar_search.rs` | `src/app.rs`（按键路由、`PendingSearchJump`、`redraw` 里侧栏的 `show_search` 分支）、`src/input/route.rs`、`src/input/method.rs`、`src/ui/sidebar.rs`（`search_active`、`list_top`、`list_extent`、`settle`、`search_click`、`paint_search`、`Kept::show_search`）、快捷键表 | 焦点/输入法、搜索根目录、未保存缓冲区、结果跳转、侧栏刷新与第二窗口；上游改侧栏的行高、固定行或 `Scene` 时 |
| 标签页 | `src/ui/tabs.rs` | `src/app.rs`（`top_px`、`rows()`、`page_top()`、`page_pointer_y()`/`pointer_y()`、`scrollbar_press`、`redraw` 的 `strip_px`/`page_at`/`doc_at`、`read_pointer` 的标签悬停、`open_file` 末尾的钩子、`close_document`）、`src/ui/confirm.rs`（`Pending::CloseTab`）、快捷键表的 “Tabs” 分区；`tabs::HEIGHT` 取 `parts::TABS_H` | 文档列的坐标换算（指针、滚动条、三个浮动条、输入法的光标区域）；合并后查看/编辑模式的单击落点与拖选范围是否对齐鼠标；关闭最后一个标签回到欢迎页；上游改 `Rows`、`page_y`、`pointer_y`、`open_file`、`redraw`、`read_pointer` 或确认框的 `Pending` 时 |
| 输入法默认开启 | `src/platform/config.rs`（`Config::default` 及其测试） | `src/ui/help.rs` 的输入法提示、FEATURES.md 的 “Input methods”、两份 README 的限制条目、CHANGELOG、`tests/field/input-method.md` | 上游改默认值、设置对话框或输入法文档时保留 fork 的开启；设置里关掉后重启仍是关 |
| Fork 工程维护 | `docs/UPSTREAM_SYNC.md`、`.github/workflows/fork-ci.yml` | Git 配置、工具链、发布流程 | Rust 最低版本、锁文件、测试门禁、标签来源 |

新增检索算法、缓存、取消和结果处理放在独立模块；`app.rs` 尽量只增加少量调用和事件分发。下次整理 Workspace search 时，可单独把 App 的搜索集成方法提取到 `src/app/workspace_search.rs`，使用同一个 `App` 的 `impl`；先补充应用状态测试，再做不改变行为的搬移。版本升级时不将大规模重构混入其中。

扩展新的 `BlockKind` 时，编译器会发现穷尽匹配遗漏，但有兜底分支的遍历可能静默丢失内容。每次升级都要审查上游新增的文档消费者，例如 1.2.2 新增的 HTML 复制。1.4.0 新增的 `src/layout/rows.rs`（代码行的行数估算）和 `src/paint/preview.rs`（大文件测量期间的预览图，只针对整篇是一个代码块的文件）不触及 Mermaid 块，无需改动。不要靠通配分支吞掉本地节点。

每个功能、修复、格式整理分别提交；避免在功能 PR 中全库格式化、批量重命名或修改与功能无关的上游文档。Fork 专属设计和维护说明放在 `docs/`；README 里 fork 的内容集中在 “What this fork adds” 一节、顶部的语言切换和两处句子（标签页、mermaid 与查看器），其余段落保持上游原文，减少与上游高频文档区域争用。`README.zh-CN.md` 是 README 的中文版，上游没有这个文件：每次同步后，对照上游对 `README.md` 的改动把它更新一遍，fork 新增功能的说明两份 README 都要有。上游 1.5.0 把 README 整个重写成了“日常编辑器”的结构，fork 的内容照旧落回上面几处（“What this fork adds” 一节原样保留）；上游原文里有两句对本 fork 不成立，做了改动：“Files and folders” 里的 “(no tabs for the moment 🙂)” 换成标签页那一句，“Why Oryx?” 末尾的 “I hope next release will finally bring mermaid diagrams” 删去。中文版与英文版逐行同构（标题层级、图片、表格行、列表项一致），上游作者的第一人称写成“上游作者”。

## 兼容处理与回归范围

历次同步后仍然有效的处理：

- 同时保留上游新增的快捷键与 `SearchInFiles`，快捷键完整性测试检查二者。
- 欢迎页提示补充工作区搜索快捷键；内置语法参考兼容 Windows CRLF 和 LF，正确去除元数据。
- 修正 Mermaid 文档样例不配对的外层围栏，避免内置帮助将后续语法内容误作代码；同时检查图表及其源码示例都能出现在帮助中。
- 搜索跳转适配上游的 `Place` 定位，并在落地前清掉其他等待中的定位请求（`View::drop_waits`）；同文件跳转记录返回位置；新建空文件保留上游自动进入编辑模式的行为。
- 启动 Workspace search 时关闭文档查找/跳转框。输入法按“谁持有键盘”分发：侧栏搜索框持有键盘时，输入法在其中启用，提交的文本进入查询框并重新搜索；问题、对话框和其他字段打开时仍优先。
- 搜索等待未保存确认时保留目标；取消确认后清理目标。
- 上游检测到侧栏目录变化时刷新搜索索引；拖入新目录时同步搜索根目录。
- 中键和 `Ctrl+Enter` 在搜索列表中使用搜索结果，避免误打开底层树中同一索引的文件；树刷新和隐藏文件切换保留搜索状态。隐藏文件开关沿用上游的树显示语义，搜索仍遵守其原有隐藏路径与 ignore 规则。
- 富文本复制完整 Mermaid 块时内嵌 PNG，部分选择或渲染失败时保留转义后的源码；纯文本复制和 Markdown 复制保持原有语义。
- 标签页：文档列顶部给标签栏预留 `tabs::HEIGHT`（与侧栏标题行同高）。自上游 1.5.0 起，窗口的行先扣掉标签栏再分给留白、页面和状态栏（`App::rows`），指针和绘制都从 `page_top()`、`page_pointer_y()`/`pointer_y()`、`page_at`、`doc_at` 算起；行号框、滚动条、光标和查找/跳转/路径三个浮动条画在条带以下，上游绘制函数的签名都没改。上游以后新增读取窗口高度、鼠标 y 或视口高度的代码时，文档列的东西同样要扣掉 `top_px`（规则见“当前基线”）。**特别注意 `pointer_y()`：上游实现只减 `rows.margin`，合并时被覆盖会让查看模式和编辑模式的鼠标选中整体错开一个标签栏高度；保留 `page_pointer_y`，并运行回归测试 `the_tab_strip_is_taken_off_the_pointer_before_the_page_margin`。** 标签是单文档模型上的导航条：切换就是 `open_file`，未保存的修改照旧先询问。

自动门禁是 `Fork regression checks`（`.github/workflows/fork-ci.yml`），在推送到 `main`、打开 PR 和手动触发时运行。Linux 上运行上游与本地的整个 Rust workspace 测试，包含分发配方。Windows 上运行 workspace 单元测试，以及 Mermaid 全主题矩阵、中文 fixture、布局、PDF、HTML 复制的集成测试；工作区搜索、快捷键和侧栏在库单元测试中覆盖。性能测量用例原本标记为 ignored，不在普通 CI 内；需要时单独运行 release 模式测量。全新检出没有按需生成的 `tests/fixtures/huge.rs`，而上游 1.4.0 起一个单测读取它，所以工作流在跑测试前先生成这两个夹具。

Windows 单元门禁明确排除两个合并前就存在的 Unix 路径断言：`app::tests::theme_dirs_from_adds_the_system_data_dirs_after_the_user_dir` 和 `app::tests::theme_dirs_from_reads_each_xdg_data_dirs_entry_in_order`。它们分别写死 `/usr/share` 默认值和冒号分隔的 XDG 路径，Linux 门禁仍运行它们。保留上游测试源码，不将这类既存平台问题混入功能合并。

本机直接运行全量 Windows 测试还会遇到打包测试的环境限制：没有 `sh`、Linux/glibc 工具链，且部分文本断言要求 LF，而本地 `core.autocrlf=true`。上游 1.3.0、1.4.0 带入的 `app::tests::the_input_log_is_a_build_option_that_is_off_by_default`（读 `Cargo.toml`）和 `ui::help::tests::the_math_page_is_the_reference_with_a_way_back`（读 `MATH.md`）属于这一类。因此不能把本机全量命令称为全部通过；打包门禁安排在 Linux，Windows 验证使用工作流中的相应命令。若之后专门改善跨平台打包测试，应独立提交。

2026-12-23（v1.5.0 合入后；本机 `cargo +1.99.1`，`-j 1`，`profile.test.debug=0`，`--test-threads=2`）的实测：

- `cargo check --workspace --all-targets --locked` 通过。
- lib：1965 通过、6 失败、14 忽略。bin：244 通过、3 失败、1 忽略。失败的 9 个里 5 个是上面说的本机预存问题（根路径 `parent_row_absent_at_the_filesystem_root`、`MATH.md` 的 CRLF、`Cargo.toml` 的 CRLF、`theme_dirs_from_*` 两个）；另外 4 个是上游 1.5.0 新增的测试，在这台 Windows 上失败，与 fork 的改动无关：
  - `style::fonts::tests::a_character_no_font_has_is_drawn_by_the_face_of_the_missing_characters` 和 `style::fonts::tests::the_box_answers_each_weight`：都要求 U+0378 由“缺字字体”（Oryx Missing）绘制，本机的整形器给的是 DejaVu Sans / Segoe UI。上游的 `FontStore::new` 和 `style/missing.rs` fork 没有改过（`fonts.rs` 的 fork 改动只是把内置字体的字节暴露成静态量）；原因没有深究，推测与本机的系统字体有关（本机装了 854 个字体）。上游的 CI 只在 Linux 上跑库测试。
  - `ui::statusbar::tests::the_home_folder_is_written_as_a_tilde`：期望值用 `MAIN_SEPARATOR` 拼出来，而被测函数只把 `~` 后面的第一个分隔符换成平台的，Windows 上必然失败。
  - `ui::confirm::tests::a_press_in_the_time_of_a_double_click_answers_nothing`：先创建确认框、再创建 `FontStore`，最后一步读真实时钟；本机加载字体库超过了 450 毫秒的双击窗口，单独运行也失败。
- 集成测试：layout 284 通过（2 忽略）、copy_html 48、export 58 通过（1 失败：`a_character_no_font_has_embeds_the_face_of_its_box`，原因同上面的缺字字体；2 忽略）、mermaid_fixtures 3、mermaid_theme_matrix 5、merman_smoke 2、input_method 7（1 忽略）、jumps 2、books 1（5 忽略）、comic 18、covenant 2、epub 34、fb2 13、kindle 11、math_page 4。未跑：packaging、folders、perf/perf_mem、fuzz（默认忽略）、mermaid_perf 和 search_perf（测量用）。
- `cargo fmt --all --check` 仍是预存的 15 处（`mermaid_theme.rs`、`mermaid_theme_matrix.rs`、`images.rs`）。
- GitHub 上的 `Fork regression checks` 是停用状态。它若重新启用，Windows 任务会撞上上面 4 个上游新测试和 `parent_row_absent_at_the_filesystem_root`，需要把它们加进该任务的 `--skip` 名单（Linux 任务不受影响）。

2026-12-24（Merman 0.13.1 升级、HTML 解析器统一到 0.40；本机 `cargo +1.99.1`、`-j 1`、`profile.test.debug=0`、`--test-threads=2`）的实测：

- `cargo check --workspace --all-targets --locked` 通过（只有预存的 `tests/folders.rs` 未用 import 警告）。`cargo clippy --all-targets`（在 html5ever 0.40 统一之前、0.13.1 适配完成后跑的）只在 `src/ui/viewer.rs:229`（`type_complexity`）和 `tests/folders.rs:8`（未用 import）报预存的两项；改动过的文件无警告，之后 `html.rs`、`epub.rs` 只把 6 处 `.as_ref()` 改成 `.as_str()`，最终 check 无新警告。`src/doc/mermaid.rs`、`src/doc/mermaid_text.rs`、`tests/merman_smoke.rs`、`src/doc/html.rs`、`src/doc/epub.rs` 通过 `rustfmt --check --edition 2021`，全库 fmt 的预存 15 处不变。
- lib：1964 通过、7 失败、14 忽略（671.77s）。7 个失败与 2026-12-23 的清单一致（`layout::rows` 缺按需生成的 `huge.rs`、`style::fonts` 两项缺字字体、`ui::help` 的 `MATH.md` 行尾、`ui::sidebar` 根路径、`ui::statusbar` 的 `~` 分隔符、`ui::confirm` 双击计时）；`doc::mermaid` 全部通过，含补上 XML 实体反转义并把 Mindmap、Requirement 纳入的 `every_label_viewport_holds_its_line`。
- 集成测试：merman_smoke 2、mermaid_fixtures 3、mermaid_theme_matrix 5、copy_html 48、epub 34（3 忽略）、fb2 13（1 忽略）、kindle 11（1 忽略）、comic 18（1 忽略）全过。前四项验证 0.13.1 的输出与主题契约，后五项验证 `html5ever`/`markup5ever_rcdom` 0.40（copy_html、epub、fb2、kindle 都经过 `doc::html` 的 walker 改动路径）。layout（284 通过、2 忽略）和 export（58 通过、1 失败为预存的缺字字体、2 忽略）在 12-23 已按 0.13.1 跑过；本次的解析器统一不经过 PDF/布局导出路径。

打包体积（2026-12-24）：`%TEMP%\merman-size` 里一份与 `src/doc/mermaid.rs` 同调用形状的独立 recipe（`Renderer::with_presentation_engine`、`ResvgSafe` 管线、15 个图族各一例，含公式与中文），四份配方用同一 release 档（`opt-level=3`、`codegen-units=16`、`debug=0`、`strip="symbols"`，未开 LTO、不含 Oryx 自身代码），只作同档位相对比较：

- a：0.11.0 `complete-svg + math` ＝ 36,265,472 B（34.59 MiB）。
- b：0.13.1 本次特性集 `all-diagrams + parity-svg + layout-dagre + layout-cytoscape + math` ＝ 37,053,440 B（35.34 MiB），比 a 大 787,968 B（+2.17%）：升级本身没有缩小体积。
- c：0.13.1 去掉 `math` ＝ 31,416,320 B（29.96 MiB），比 b 小 5,637,120 B（−15.21%）。`math` 带入 ratex 排版栈（以及它自己的 `fancy-regex` 0.20），是单项里最大的一块；Oryx 现在支持图内 `$$…$$` 公式（单测 `formula_labels_typeset_through_the_resvg_safe_pipeline`），默认保留。若以后决定不要图内公式，这是一条 5.4 MiB 的取舍。
- d：0.13.1 上游默认特性 `svg + layout-shoal + native-compact`（另加 `math`）＝ 39,590,912 B（37.76 MiB），比 b 大 2,537,472 B（+6.85%）：显式特性比吃默认值更小，也避开了 Compact 生产器和 Shoal 布局。
- 已经落到 Oryx 上的两项：HTML 解析器随 0.40 统一后，依赖图里 `html5ever 0.39`、`markup5ever 0.39`、`markup5ever_rcdom 0.39`、`string_cache 0.9`、`string_cache_codegen 0.6`、`web_atoms 0.2`、`xml5ever 0.39` 七项消失，只剩 0.40 系列一份（stand-in recipe 不含 HTML 解析器，未单独计字节）；特性显式写明避开了默认的 Shoal/Compact。其余 release 档调整（`panic = "abort"`、`opt-level = "s"/"z"`）会影响行为或速度，未采用、未测。`roxmltree` 仍有两份（Oryx 的 0.20 与 usvg 同线，Merman 用 0.21），升到哪边都是两份，不动。

每次升级还需手动检查：标签栏与上游新界面的衔接（状态栏和页面留白之上、侧栏标题行旁边；窗口很矮时不崩）、侧栏搜索视图（查询行占固定行的位置、细滚动条、滑块可拖、关闭后树回到原处）；打开 `examples/mermaid-theme-showcase.md`，切换主题与编辑/阅读模式，复制到支持 HTML 的应用并导出 PDF；使用 `/` 和 `Ctrl+Shift+F` 搜索中文路径、修改未保存缓冲区、打开命中后前进/后退、测试保存/放弃/取消、切换 `Ctrl+G`、刷新侧栏与打开第二窗口；输入法在 fork 里默认开启，直接看编辑器、find bar（`Ctrl+F`）和侧栏两个搜索框里的候选位置与上屏，上游的 `tests/field/input-method.md` 列了各平台的手工步骤。

上游 `tests/field/cr.htm`、`crcrlf.htm`、`rom.bin` 等刻意包含特殊换行或二进制字节，Markdown fixture 也可能刻意保留行尾空格。不要为消除全局 `git diff --check` 提示改写这些样本，应针对本次手写代码检查空白。

## 版本和发布

上游标签（`v1.2.0` 至 `v1.5.0`）保持指向上游原始提交。Fork 发布使用不同标签，例如 **`v1.5.0-fork.1`**、`v1.5.0-fork.2`，并指向包含本地扩展的提交。

现有 `Release build` 工作流空标签时默认选择 `v<版本>`；导入上游标签后，**发布 fork 必须显式填写 fork 标签并选中正确的本地 ref**，否则可能将 fork 二进制关联到上游提交。不要移动或覆盖上游标签。后续发布流程改造应单独提交，可将显式 fork 标签和标签提交校验设为必填门禁。

上游 1.4.0 的 Windows zip 是便携副本：`oryx.exe` 旁带一个 `data` 目录，设置、主题和缓存都存在里面。fork 的 `Release build` 自行打包，产物仍是 `oryx-<version>-windows-x86_64.zip`，没有 `data` 目录，所以和以前一样使用 `%APPDATA%\oryx`。要让 fork 的 zip 也便携，在打包步骤里建一个空的 `data` 目录即可，这属于独立的发布流程改动。

`packaging/aur/`、`packaging/flathub/` 等上游分发配方中的仓库和校验和属于上游发行物，不能直接用于发布 fork。若需要自己的分发渠道，使用独立的 fork 配方/工作流维护，不要在每次同步时批量改写上游配方。
