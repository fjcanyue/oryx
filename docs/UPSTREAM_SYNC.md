# 上游同步与本地迭代

## 当前基线

- Fork：`https://github.com/fjcanyue/oryx`，远端名 `origin`。
- 上游：`https://github.com/wmahfoudh/oryx`，远端名 `upstream`。
- 本次功能基线：上游 **v1.4.0**。标签 `v1.4.0` 指向 `568bfce`（`chore: 1.4.0`）；2026-12-01 合入的是其后的 `upstream/main` 提交 `5f02805`（recipes 与文档两次维护提交），共 134 个提交。2026-12-04 再合入其后的 `6eb94ff`（v1.4.0 之后的 6 个文档提交：README 顶部与键盘操作一节的两张演示图及其 alt 文案），不涉及代码、测试与依赖。当前已合入的上游位置是 `6eb94ff`。
- 历次同步合并都直接落在 `main` 上：`404028b`（v1.2.2）、`b12f265`（v1.3.0）、`8425db9`（v1.4.0：合并前的本地提交 `9c1ab6e`，共同祖先 `84d04ca`，即 v1.3.0 发布后的 `chore: recipes for 1.3.0`）、`1936e04`（v1.4.0 之后的文档提交：合并前的本地提交 `1c3a60f`，共同祖先 `5f02805`）。
- 本次对象来自 `.source/oryx` 的 Git 仓库，以 `git fetch <本地路径> +main:refs/remotes/upstream/main` 更新跟踪分支，再 `git merge --no-commit --no-ff upstream/main`，绕开 GitHub fetch 的 SSL 中断。
- 包版本随上游为 `1.4.0`，本地 Mermaid 使用 Merman `=0.11.0`，最低 Rust 版本仍为 **1.95**，不能退回上游的 1.89（上游 `Cargo.toml` 至今仍写 1.89）；`rust-toolchain.toml` 随上游钉在 1.99.1。
- 按键路由（上游 1.4.0）：`app.rs` 的按键阶梯改写为 `route::first` 和 `route::after`，次序是问题、全局开关、对话框、字段、编辑器或页面、余下的命令，规则在 `src/input/route.rs` 里有穷举测试。fork 的 Files 标签搜索视图排在编辑器或页面之前，它未认领的按键照旧落到 `edit_key` 和余下的规则；`/` 打开文件搜索挂在 `after` 无动作时，只在阅读态。更早的约定不变：fork 的调用统一传上游的 `key` 变量（有修饰键时为 Latin 键，否则为逻辑键）；上游 `Regex` 命令（find bar 的 `Alt+R`）与 fork sidebar 搜索的 `Alt+R` 作用域不同，共存。
- 输入法（上游 1.4.0）：上游自带输入法实现（`src/input/method.rs`，设置项 `Input method`，上游**默认关闭**，**fork 改为默认开启**，见下一条）。fork 原先自写的 IME 实现已删除，由它接管；侧栏搜索框作为一个输入法站点接入（`method::At::with_sidebar_search`、`CommitTo::SidebarSearch`），组合文本画在字段里。
- 输入法默认值（fork 与上游的有意差异，2026-12-11）：合并前 fork 的输入法常开；上游设置项默认关闭，合入后没打开它的窗口完全无法输入中文——winit 在 Windows 上建窗时解除输入法关联，只有 `set_ime_allowed(true)` 才恢复，而它只在设置开启且光标所在处接收文本时才调用。改动点：`src/platform/config.rs`（`Config::default` 的 `input_method: true`、测试 `the_input_method_starts_on_and_a_save_keeps_it_off`）、`src/ui/help.rs` 的输入法提示、FEATURES.md 的 “Input methods”、两份 README 的限制条目、CHANGELOG、`tests/field/input-method.md` 的开头。没有该键的旧配置读作开启；关闭会写入 `input_method = false` 并保留。上游若改动这些位置，合并时保留 fork 的默认开启，不要按上游测试名改回去。
- 视图（上游 1.4.0）：滚动与等待中的定位请求集中到 `View`（`src/app/view.rs`），每帧断言“同一时刻只有一个等待请求”。fork 的搜索跳转在落地前调用 `view.drop_waits()`。纵向坐标统一为 `DocY`（`f64`），`layout_mermaid` 系列与 `image_at` 已随之修改。
- `sidebar::fit` 采纳上游 widths 闭包（一次 shaping 的性能修复）；fork 的 `fit_with_source_len`（搜索高亮需要字节前缀长度）保留 measure 闭包签名，两者并存。

本地已经设置 `upstream` 远程和 `git config --local rerere.enabled true`。它们是本机 Git 配置，不会随代码克隆；新机器需要重新设置。`rerere` 记录每次冲突的解法，今后相同冲突可以复用，但仍需审查和测试。

## 保留真实的合并历史

同步使用 Git 三方合并，保留上游提交作为 merge commit 的第二个父节点。这样下一次 Git 从最近的上游共同祖先计算差异，只处理新增变化。

不要用整目录覆盖、逐个 cherry-pick 全部上游提交，或把上游同步 PR squash 成一个普通提交。这些做法会丢失上游祖先关系，后续重复处理已经合过的变化。同步 PR 使用 **Create a merge commit**；本地功能 PR 可以按项目习惯整理提交。

完成同步时，用独立的 merge commit 记录两个父节点；不要仅保存文件变更后丢弃合并状态。工作区里未跟踪的设计文档（`docs/MERMAID_*.md`）不属于同步提交；逐个暂存实际解决的文件，不要使用 `git add .` 将它们混入。

## 下次升级流程

下面以将来的 `v1.5.0` 为示例；实际执行时替换为已经发布并确认的标签。命令中的 `rtk` 是本项目的终端代理。历次同步（四次）实际都直接在 `main` 上合并（见“当前基线”）；走下面的同步分支时，多出的只是合并前的一道 CI，其余步骤相同。

首次克隆后设置：

```sh
rtk git remote add upstream https://github.com/wmahfoudh/oryx.git
rtk git config --local rerere.enabled true
```

先确认工作区干净，再更新远端；已有未提交工作先独立保存，不与升级混在一起：

```sh
rtk git status --short
rtk git fetch upstream
rtk git fetch upstream tag v1.5.0
rtk git switch main
rtk git pull --ff-only origin main
rtk git switch -c sync/upstream-v1.5.0
rtk git merge-base HEAD v1.5.0
rtk git diff --stat v1.4.0 v1.5.0
rtk git merge --no-ff --no-commit v1.5.0
```

如果上游已在 `.source/oryx` 更新，也可只从本地导入所需标签，无需联网：

```sh
rtk git -C .source/oryx status --short
rtk git -C .source/oryx show --no-patch v1.5.0
rtk git fetch --no-tags ./.source/oryx refs/tags/v1.5.0:refs/tags/v1.5.0
```

本地导入读取已提交的标签对象，不会带入 `.source/oryx` 中未提交的文件。不要强制覆盖同名标签；若标签冲突，先核实来源。`upstream/main` 只是观察上游开发的跟踪分支，发布升级以明确标签为准。

处理冲突后，逐个暂存实际解决的文件，检查不存在未解决项，再验证：

```sh
rtk git diff --name-only --diff-filter=U
rtk git diff --cached --stat
rtk cargo check --workspace --all-targets --locked -j 1
rtk cargo test --workspace --locked -j 1
rtk git diff --check v1.5.0 -- src Cargo.toml Cargo.lock docs .github
rtk git commit -m "Merge upstream/main: 上游 v1.5.0 合入"
```

然后将同步分支推送到自己的 fork，创建 PR，等待 `Fork regression checks`。合并同步 PR 时保留 merge commit。下一次发布就以这次标签作为增量审查起点。

`Cargo.lock` 优先保留两侧已锁定的依赖。只有合并后的 `Cargo.toml` 确实要求更新时，才让 Cargo 修正锁文件并审查差异；不要借同步运行全量 `cargo update`。锁文件有冲突时逐块保留两侧已钉的版本（v1.4.0 这次是 `rustix` 1.1.6 与 `thiserror` 2.0.21 并存，另加上游新增的 `memchr` 依赖项），再以 `cargo check --locked` 校验。

Windows 上默认并发编译多个测试程序可能耗尽提交内存并报“页面文件太小”（1455）。先使用 `-j 1` 降低编译并发，不要因此删除锁文件或升级依赖。CI 同样使用单个构建任务。

若磁盘或 PDB 调试符号生成成为瓶颈，可执行 `rtk cargo test --workspace --locked -j 1 --config profile.test.debug=0`。这只关闭测试构建的调试符号，仍保留断言及完整测试；CI 默认使用此设置。清理构建缓存前确认路径在本项目 `target/` 内，不要改动源码或用户配置。

`tests/fixtures/huge.rs` 和 `huge.md` 不入库，按需生成。上游 1.4.0 起 `layout::rows` 的一个单测读取 `huge.rs`，全新检出（CI runner 也是）没有它，该测试会以 NotFound 失败。跑测试前先生成：

```sh
cargo test --test perf dump_huge_fixture -- --ignored
```

## 本地扩展的边界

| 扩展 | 主要独立代码 | 与上游接触的位置 | 升级时重点验证 |
| --- | --- | --- | --- |
| Mermaid | `src/doc/mermaid.rs`、`src/doc/mermaid_text.rs`、`src/doc/mermaid_theme.rs` | `BlockKind`、Markdown 解析、媒体缓存、布局（`layout_mermaid`、`DocY`）、HTML/PDF 导出 | 新增文档遍历是否覆盖 Mermaid；异步渲染、中文、主题切换、复制与导出 |
| 图片查看器 | `src/ui/viewer.rs` | `src/ui/overlay.rs`（`scroll_at`、`refine_at`）、`src/app.rs`（`open_viewer`、`overlay_result`、滚轮分发）、`src/layout/engine.rs` 的 `image_at` | 点击图片或图表、滚轮缩放、`0`/`1`、`Ctrl+C`；上游改 `Overlay` trait、滚轮分发或重绘流程时 |
| Workspace search | `src/workspace_search/`、`src/ui/sidebar_search.rs` | `src/app.rs`（按键路由、`PendingSearchJump`）、`src/input/route.rs`、`src/input/method.rs`、`src/ui/sidebar.rs`、快捷键表 | 焦点/输入法、搜索根目录、未保存缓冲区、结果跳转、侧栏刷新与第二窗口 |
| 标签页 | `src/ui/tabs.rs` | `src/app.rs`（`top_px` 与文档区坐标换算、`open_file` 末尾的钩子、`close_document`）、`src/ui/confirm.rs`（`Pending::CloseTab`）、快捷键表的 “Tabs” 分区 | 文档区顶部的坐标换算（鼠标、滚动条、三个浮动条）；关闭最后一个标签回到欢迎页；上游改 `open_file`、`redraw` 或确认框的 `Pending` 时 |
| 输入法默认开启 | `src/platform/config.rs`（`Config::default` 及其测试） | `src/ui/help.rs` 的输入法提示、FEATURES.md 的 “Input methods”、两份 README 的限制条目、CHANGELOG、`tests/field/input-method.md` | 上游改默认值、设置对话框或输入法文档时保留 fork 的开启；设置里关掉后重启仍是关 |
| Fork 工程维护 | `docs/UPSTREAM_SYNC.md`、`.github/workflows/fork-ci.yml` | Git 配置、工具链、发布流程 | Rust 最低版本、锁文件、测试门禁、标签来源 |

新增检索算法、缓存、取消和结果处理放在独立模块；`app.rs` 尽量只增加少量调用和事件分发。下次整理 Workspace search 时，可单独把 App 的搜索集成方法提取到 `src/app/workspace_search.rs`，使用同一个 `App` 的 `impl`；先补充应用状态测试，再做不改变行为的搬移。版本升级时不将大规模重构混入其中。

扩展新的 `BlockKind` 时，编译器会发现穷尽匹配遗漏，但有兜底分支的遍历可能静默丢失内容。每次升级都要审查上游新增的文档消费者，例如 1.2.2 新增的 HTML 复制。1.4.0 新增的 `src/layout/rows.rs`（代码行的行数估算）和 `src/paint/preview.rs`（大文件测量期间的预览图，只针对整篇是一个代码块的文件）不触及 Mermaid 块，无需改动。不要靠通配分支吞掉本地节点。

每个功能、修复、格式整理分别提交；避免在功能 PR 中全库格式化、批量重命名或修改与功能无关的上游文档。Fork 专属设计和维护说明放在 `docs/`；README 里 fork 的内容集中在 “What this fork adds” 一节、顶部的语言切换和两处句子（标签页、mermaid 与查看器），其余段落保持上游原文，减少与上游高频文档区域争用。`README.zh-CN.md` 是 README 的中文版，上游没有这个文件：每次同步后，对照上游对 `README.md` 的改动把它更新一遍，fork 新增功能的说明两份 README 都要有。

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
- 标签页：文档区顶部给标签栏预留 `tabs::HEIGHT`（与侧栏标题行同高）。文档的 y 坐标和视口高度都从条带下面算起（`top_px`、`view_y`、`view_ui_y`），行号框、滚动条、光标和查找/跳转/路径三个浮动条画在条带以下，靠传入缓冲的子切片实现，上游绘制函数的签名都没改。上游以后新增读取鼠标 y 或视口高度的代码时，要同样减去 `top_px`。标签是单文档模型上的导航条：切换就是 `open_file`，未保存的修改照旧先询问。

自动门禁是 `Fork regression checks`（`.github/workflows/fork-ci.yml`），在推送到 `main`、打开 PR 和手动触发时运行。Linux 上运行上游与本地的整个 Rust workspace 测试，包含分发配方。Windows 上运行 workspace 单元测试，以及 Mermaid 全主题矩阵、中文 fixture、布局、PDF、HTML 复制的集成测试；工作区搜索、快捷键和侧栏在库单元测试中覆盖。性能测量用例原本标记为 ignored，不在普通 CI 内；需要时单独运行 release 模式测量。全新检出没有按需生成的 `tests/fixtures/huge.rs`，而上游 1.4.0 起一个单测读取它，所以工作流在跑测试前先生成这两个夹具。

Windows 单元门禁明确排除两个合并前就存在的 Unix 路径断言：`app::tests::theme_dirs_from_adds_the_system_data_dirs_after_the_user_dir` 和 `app::tests::theme_dirs_from_reads_each_xdg_data_dirs_entry_in_order`。它们分别写死 `/usr/share` 默认值和冒号分隔的 XDG 路径，Linux 门禁仍运行它们。保留上游测试源码，不将这类既存平台问题混入功能合并。

本机直接运行全量 Windows 测试还会遇到打包测试的环境限制：没有 `sh`、Linux/glibc 工具链，且部分文本断言要求 LF，而本地 `core.autocrlf=true`。上游 1.3.0、1.4.0 带入的 `app::tests::the_input_log_is_a_build_option_that_is_off_by_default`（读 `Cargo.toml`）和 `ui::help::tests::the_math_page_is_the_reference_with_a_way_back`（读 `MATH.md`）属于这一类。因此不能把本机全量命令称为全部通过；打包门禁安排在 Linux，Windows 验证使用工作流中的相应命令。若之后专门改善跨平台打包测试，应独立提交。

每次升级还需手动检查：打开 `examples/mermaid-theme-showcase.md`，切换主题与编辑/阅读模式，复制到支持 HTML 的应用并导出 PDF；使用 `/` 和 `Ctrl+Shift+F` 搜索中文路径、修改未保存缓冲区、打开命中后前进/后退、测试保存/放弃/取消、切换 `Ctrl+G`、刷新侧栏与打开第二窗口；输入法在 fork 里默认开启，直接看编辑器、find bar（`Ctrl+F`）和侧栏两个搜索框里的候选位置与上屏，上游的 `tests/field/input-method.md` 列了各平台的手工步骤。

上游 `tests/field/cr.htm`、`crcrlf.htm`、`rom.bin` 等刻意包含特殊换行或二进制字节，Markdown fixture 也可能刻意保留行尾空格。不要为消除全局 `git diff --check` 提示改写这些样本，应针对本次手写代码检查空白。

## 版本和发布

上游标签（`v1.2.0` 至 `v1.4.0`）保持指向上游原始提交。Fork 发布使用不同标签，例如 **`v1.4.0-fork.1`**、`v1.4.0-fork.2`，并指向包含本地扩展的提交。

现有 `Release build` 工作流空标签时默认选择 `v<版本>`；导入上游标签后，**发布 fork 必须显式填写 fork 标签并选中正确的本地 ref**，否则可能将 fork 二进制关联到上游提交。不要移动或覆盖上游标签。后续发布流程改造应单独提交，可将显式 fork 标签和标签提交校验设为必填门禁。

上游 1.4.0 的 Windows zip 是便携副本：`oryx.exe` 旁带一个 `data` 目录，设置、主题和缓存都存在里面。fork 的 `Release build` 自行打包，产物仍是 `oryx-<version>-windows-x86_64.zip`，没有 `data` 目录，所以和以前一样使用 `%APPDATA%\oryx`。要让 fork 的 zip 也便携，在打包步骤里建一个空的 `data` 目录即可，这属于独立的发布流程改动。

`packaging/aur/`、`packaging/flathub/` 等上游分发配方中的仓库和校验和属于上游发行物，不能直接用于发布 fork。若需要自己的分发渠道，使用独立的 fork 配方/工作流维护，不要在每次同步时批量改写上游配方。
