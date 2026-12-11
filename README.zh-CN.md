<div align="center">

<!-- WORDMARK: the logo and "Oryx" side by side, on a rounded rectangle. wordmark-dark.svg has light text on a dark rectangle (dark mode), wordmark-light.svg has dark text on a light rectangle (light mode). -->
<h1 align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/wordmark-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="images/wordmark-light.svg">
  <img src="images/wordmark-dark.svg" alt="Oryx" width="260">
</picture>
</h1>

**原生代码与文本编辑器，自带最快的 Markdown 渲染器**。<br>
完整规范的 Markdown、LaTeX 数学公式，以及电子书和漫画阅读，都由自研渲染引擎呈现，<br>
支持 Linux、Windows 和 macOS。

<a href="https://github.com/wmahfoudh/oryx/releases"><img alt="Release" src="https://img.shields.io/github/v/release/wmahfoudh/oryx?style=for-the-badge&label=RELEASE&color=purple"></a>
<a href="https://www.rust-lang.org"><img alt="Language" src="https://img.shields.io/badge/LANGUAGE-RUST-orange?style=for-the-badge&logo=rust&logoColor=white"></a>
<a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/LICENSE-GPL--3.0-darkgreen?style=for-the-badge"></a>

[安装](#安装) · [功能](FEATURES.md) · [快捷键](SHORTCUTS.md) · [性能](PERFORMANCE.md) · [更新日志](CHANGELOG.md)

[English](README.md) | [简体中文](README.zh-CN.md) · 功能、快捷键等说明文档只有英文版

<img src="images/oryx.gif" alt="Oryx 演示：Markdown 与数学公式、8 MB 文件、194 MB 文件、PDF 导出、代码、主题、电子书和漫画">

</div>

Oryx 是一款面向日常使用的代码与文本编辑器，为键盘优先的工作流而设计。文件打开即是阅读模式，`Ctrl+E` 在阅读与编辑之间即时切换。没有菜单，也没有工具栏，界面不挡路，你可以专心于代码、写作和阅读。它是真正的原生应用，运行在自己的渲染引擎上（不内嵌浏览器，也不用 Electron），把纯粹的速度和干净的排版结合在一起：显示一个 **8 MB** 的 Markdown 文件只需**几毫秒**（可以用 [examples](examples/) 目录里的 `markdown-challenge.md` 亲自试试）。

## 本 fork 新增的功能

本仓库是 [wmahfoudh/oryx](https://github.com/wmahfoudh/oryx) 的 fork，逐个版本跟随上游，并在上游之上增加了四项功能：

### Mermaid 图表

标记为 `mermaid` 的围栏代码块会直接渲染成图表本身：流程图、时序图、类图、状态图、ER 图、思维导图、饼图、时间线图、甘特图和 Git 提交图。渲染器是原生的 [Merman](https://github.com/Latias94/merman)：不含浏览器引擎，不运行 JavaScript，也不联网。图表跟随当前主题，在界面线程之外渲染，结果有缓存，并且会包含在 PDF 导出里。[examples/sample-mermaid.md](examples/sample-mermaid.md) 里每种图各有一个示例。

### 图片查看器

点击图片或图表，它会单独呈现在页面上方。滚轮以指针所在的位置为基准缩放，最大到原始尺寸的八倍；`0` 回到适合窗口的大小，`1` 回到原始尺寸；方向键和拖拽用来平移；`Ctrl+C` 复制图片。电子书里的图片也可以这样打开。

### 工作区搜索

侧栏的 Files 标签里有两个搜索。`/` 按文件名查找，对整条路径做模糊匹配。`Ctrl+Shift+F` 在该文件夹内的文件中搜索内容，可以用纯文本，也可以用正则表达式，结果按文件分组列出；按 `Enter` 打开文件并定位到匹配处。两者都遵守 `.gitignore`，并且在界面线程之外运行。

### 标签页

打开的文件在页面上方排成一条标签栏。点击标签页，回到那个文件上次离开的位置；`Ctrl+W` 或中键点击标签页即可关闭。

各项功能的细节见 [FEATURES.md](FEATURES.md)：[图表](FEATURES.md#diagrams)、[图片查看器](FEATURES.md#the-image-viewer)、[查找文件](FEATURES.md#find-files)、[在文件中搜索](FEATURES.md#search-in-files)和[标签页](FEATURES.md#tabs)。fork 如何跟随上游，写在 [docs/UPSTREAM_SYNC.md](docs/UPSTREAM_SYNC.md)。

## 安装

<a href="https://apps.microsoft.com/detail/9NQGHNSJF3VB"><picture><source media="(prefers-color-scheme: dark)" srcset="https://get.microsoft.com/images/en-us%20light.svg"><img alt="Get it from Microsoft" src="https://get.microsoft.com/images/en-us%20dark.svg" width="200"></picture></a>

安装包在[发布页](https://github.com/wmahfoudh/oryx/releases)：

- **Windows**：Microsoft Store（上方徽标）、`winget install Steerania.Oryx`、MSI 安装程序，或便携 zip；便携 zip 还能把 Oryx 装进你的用户目录，不需要管理员权限。
- **macOS**：`brew install --cask wmahfoudh/tap/oryx`，或 `.dmg`。应用没有签名，所以 macOS 会要求你批准一次（[方法](INSTALL.md#macos)）。
- **Debian 和 Ubuntu**：`sudo apt install ./oryx-editor_*_amd64.deb`
- **Fedora 和 openSUSE**：`sudo dnf install ./oryx-editor-*.x86_64.rpm`（openSUSE 上用 `zypper` 代替 `dnf`）
- **Arch Linux**：`sudo pacman -U oryx-editor-bin-*.pkg.tar.zst`
- **任何 Linux 发行版**：AppImage，或自带安装脚本的 tar 包。

详细的安装说明和从源码构建的方法见 [INSTALL.md](INSTALL.md)。

## Oryx 能做什么

### 多大的文件都快

Oryx 打开文件时只排版最先看到的几屏，其余部分交给后台，由多个 CPU 核心处理。滚动时内存占用保持平稳，因为只绘制可见区域；窗口空闲时 CPU 占用为零。为了让它在这个规模上不卡顿，我们在工程上下了很多功夫，并在最大 200 MB 的文件上做过测试，所以即使是没有独立显卡的旧笔记本，Oryx 也能流畅运行。上游在每次发布前都会检查 Oryx 的[性能](PERFORMANCE.md)。

### 直接使用文件系统

Oryx 直接在你的磁盘上工作：没有仓库（vault），没有书库，也不需要导入。文件照旧放在普通文件夹里就好。从侧栏打开任何文件，按 `Ctrl+O`，把文件或文件夹拖进窗口，或者在终端里运行 `oryx notes.md`，都可以。侧栏一边显示当前文件夹，一边显示当前文件的大纲。

在侧栏切换到别的文件，稍后回来，滚动位置原样保留。`Alt+Left` 和 `Alt+Right` 在文件历史中后退和前进，或在同一文档的不同位置之间跳转，就像浏览器一样。中键点击侧栏里的任意文件，或按 `Ctrl+Enter`，会在另一个 Oryx 窗口里打开它。打开的文件在页面上方排成标签页，点击标签页就回到对应的文件。

<p align="center"><img src="images/sidebar.png" alt="Oryx 的侧栏：显示一个笔记文件夹，并打开了一篇笔记" width="800"></p>

### 完整的 Markdown 与更多功能

Oryx 支持 CommonMark、GitHub Flavored Markdown 和 Markdown Guide 的扩展，包括表格、脚注、提示块（alert）、定义列表和缩写。它渲染 GitHub 风格的 HTML，例如徽标、居中块和可折叠区块，并把远程图片和徽标缓存到本地，离线时照样可见。

数学公式支持 TeX、LaTeX、AMS、KaTeX 和 MediaWiki 语法，用 STIX Two Math 字体排版，在 PDF 导出中保持一致。标记为 `mermaid` 的围栏代码块会直接渲染成图表，由不含浏览器的原生渲染器绘制；点击图片或图表，可以在查看器里单独放大查看，滚轮以指针为基准缩放，`Ctrl+C` 复制图片。支持的语法见 [SYNTAX.md](SYNTAX.md)，数学语法和命令见 [MATH.md](MATH.md)。按 `F1` 打开速查页，涵盖语法、数学公式和快捷键。

<p align="center"><img src="images/markdown.png" alt="Oryx 渲染提示块、表格和排版后的数学公式" width="800"></p>

### 主题与 PDF 导出

Oryx 内置 34 个主题（其中 12 个是 Oryx 独有的），每个主题定义 51 个颜色变量，让每个 Markdown 元素和语法元素都有各自的样式。按 `Ctrl+T` 浏览主题，用方向键即时预览，`Enter` 应用，`Escape` 取消。另外还有一个主题编辑器，可以在实时预览下修改现有主题，或者创建自己的主题。

`Ctrl+P` 用绘制屏幕的同一套渲染引擎导出当前文档，布局、字体、语法高亮和数学公式原样保留，标题则变成 PDF 书签。Oryx 的分页很干净：文字行、图片和表格行不会被拆到两页，页底也不会留下孤零零的标题。导出所用的主题、字体和页面大小通过 `Ctrl+Shift+P` 单独配置（包括用于黑白输出的 `black-and-white` 主题），所以可以用深色主题阅读，导出成浅色页面，不用来回切换。

<p align="center"><img src="images/themes.png" alt="文档上方打开的 Oryx 主题浏览器" width="800"></p>

<p align="center"><img src="images/pdf.png" alt="Oryx 导出的 PDF" width="800"></p>

### 文本与代码的快速修改

Oryx 能打开任何文本文件，为一百多种文件扩展名提供语法高亮；没有扩展名的文件也认得，比如 `.bashrc`，或者以 `#!` 开头的脚本。

在终端里，`oryx main.rs:412:10` 直接跳到第 412 行第 10 列；`git diff | oryx` 则把带颜色的 diff 直接渲染出来。

按 `Ctrl+E` 进入编辑模式，常用的代码编辑工具都在：移动、复制或删除整行，切换符合语言习惯的注释，纯文本或正则的查找替换，跳到指定行，显示行号。保存时保留文件原有的换行符，CRLF 和 LF 文件都不会被改动。

日常的文本和代码编辑，Oryx 可以取代 Notepad、Notepad++ 这类编辑器。它的启动和渲染比 VS Code、Zed 这样的重量级编辑器[更快](PERFORMANCE.md#oryx-beside-other-editors)，但并不追求它们完整的 IDE 功能：没有内置的 Git 客户端、智能体工作流和插件生态。

<p align="center"><img src="images/code.png" alt="在 Oryx 中编辑代码，显示行号并使用正则查找替换" width="800"></p>

### 电子书与漫画

Oryx 可以打开 EPUB、MOBI、AZW3（Kindle）和 FB2 电子书，用你当前的主题和字体排版，而不是出版社的样式。文字像纸质书一样两端对齐（不喜欢可以按 `Ctrl+J` 关掉），侧栏显示目录，阅读位置自动保存。[examples](examples/) 目录里附带一本《福尔摩斯探案集》（*The Adventures of Sherlock Holmes*），可以直接拿来体验。

对阿拉伯语和希伯来语，Oryx 逐段判断文字方向，所以同一页里混排的英文和从右到左（RTL）段落都能正确排列。内置了 Amiri（阿拉伯语）和 David Libre（希伯来语）两款字体，开箱就能干净地显示。

Oryx 还能读 CBZ 和 CBR 漫画。每一话打开时是一条连续的竖向长条，适合条漫；按 `Ctrl+Minus` 切换到单页视图和双页跨页视图，`Ctrl+D` 反转页序，供日式漫画使用。

<p align="center"><img src="images/book-arabic.png" alt="Oryx 中一本从右向左两端对齐的阿拉伯语电子书" width="800"></p>

<p align="center"><img src="images/comic.jpg" alt="Oryx 中的一本漫画，双页并排" width="800"></p>

## 键盘

Oryx 没有菜单，也没有工具栏。一切都靠键盘和鼠标，用的是标准快捷键，比如 `Ctrl+F` 查找、`Ctrl+S` 保存、`Ctrl+B` 加粗。它没有模式：表现力不如 Vim，但这种无模式的操作方式对大多数人来说更容易。

整个应用有几条一致的规则：`Escape` 关闭当前打开的浮层（没有打开任何东西时则退出 Oryx），格式化快捷键都起开关的作用，方向键在对话框里切换选项和调整数值。按 `F1` 打开可搜索的参考页，包含全部快捷键和支持的 Markdown 语法；完整的快捷键和命令行参数列表见 [SHORTCUTS.md](SHORTCUTS.md)。

<p align="center"><img src="images/editor-tricks.gif" alt="只用键盘书写 Markdown，然后阅读页面：标题、列表和任务、粗体、斜体和高亮、链接、粘贴的图片、对齐的表格列、带分组的查找替换，以及移动和隐藏行"></p>

| 按键 | 作用 |
|---|---|
| `Ctrl+E` | 在阅读和编辑之间切换 |
| `Ctrl+O` | 打开文件 |
| `Ctrl+Shift+B` | 显示或隐藏侧栏 |
| `Ctrl+F` | 在文档中查找 |
| `Ctrl+G` | 跳转到 行:列 |
| `Alt+Left` / `Alt+Right` | 后退和前进 |
| `Ctrl+T` | 选择主题 |
| `Ctrl+,` | 设置：字体、字号、行号、字数统计、自动保存、输入法 |
| `Ctrl+P` | 导出 PDF |
| `Ctrl+Shift+P` | PDF 导出设置 |
| `F1` | 全部快捷键和 Markdown 语法 |

在 macOS 上，把 `Ctrl` 换成 `Cmd`，并用 `Cmd+[` / `Cmd+]` 后退和前进。

## Oryx 适合我吗

Oryx 为这样的人而做：想在单个窗口里用键盘快速读写 Markdown。文件一打开就是排好版、带主题的样子，哪怕文件非常大。代码编辑、电子书阅读和漫画阅读，都由同一套底层文本与排版引擎自然延伸而来。

它也适合用到 LLM 和编程智能体的工作流，它们会输出大量 Markdown。窗口一重新获得焦点，Oryx 就从磁盘重新加载被修改的文件，智能体的计划或报告始终保持排版完好、内容最新；还可以用 `llm "your question" | oryx --as md` 把终端输出直接送进来。

其他需求，别的工具可能更合适：

- 互链笔记、笔记关系图谱、插件或同步：Obsidian。
- 在排版后的文字里直接编辑：Typora 或 MarkText。
- 源码和预览并排：Ghostwriter，或带预览的 VS Code。
- 带扩展、Git 和语言服务器的完整代码编辑器：VS Code 或 Zed。
- 用来整理和转换电子书的书库软件：Calibre。
- 在终端里看 Markdown：Glow 或 Neovim。

## 性能

上游的每个版本都在作者日常使用的那台机器上跑基准测试，那是一台 2019 年的笔记本，没有独立显卡。只有速度不低于上一个版本，或者性能退步有明确而合理的原因，才会发布。无论文件多大，第一屏都在 40 毫秒内显示出来。

上游的目标是让 Oryx 成为可用的最快的 Markdown 编辑器和渲染器之一。具体数字见 [PERFORMANCE.md](PERFORMANCE.md)，其中有与上一个版本、与其他编辑器的对比。

想亲自测试大文件性能，[examples](examples/) 目录里有一个 `markdown-challenge.md`，是一个 8 MB 的真实文本 Markdown 文件。

## 隐私

Oryx 不需要账户，不收集任何遥测数据。它从不上报你打开了什么、怎么使用，甚至不会上报它已被安装。联网只有一个用途：获取 Markdown 文件里链接的远程图片，比如 README 里的徽标。取回的图片缓存在本地，之后再打开依然瞬间完成；`oryx --clear-cache` 清空缓存。完整说明见 [PRIVACY.md](PRIVACY.md)。

## 已知限制

- Oryx 只以 UTF-8 打开文本文件。采用更早的编码（如 Windows-1252 或 Shift JIS）的文件会被拒绝打开，而不是显示成乱码。二进制文件同样会被拒绝。
- 不支持受 DRM 保护的电子书和固定版式的 EPUB。CBR 漫画的页面在 RAR 压缩包里以不压缩的方式存放时才能打开，不过通常都是这样。
- Oryx 渲染 GitHub 允许在 README 里使用的 HTML，外加分页符和对齐块。它不应用 CSS，也不渲染完整的 HTML 页面。
- 中文、日文和韩文输入法在本 fork 里默认开启（上游默认关闭），在设置（`Ctrl+,`）里关掉 `Input method` 即可停用。这些输入法（暂时）没有在 Mac 上测试过。
- 对于几 MB 的文件，其余部分在后台排版和着色，所以你翻到某些行之后，它们的颜色可能过一小会儿才变过来。PDF 导出会等着色完成。
- 在 Linux 上，Oryx 需要 glibc 2.35 和 OpenSSL 3，较新的发行版都已具备（[列表](INSTALL.md#requirements)）。
- Mac 版本在 GitHub 的 Mac 机器上构建，由一些热心的 Mac 用户测试（谢谢你们！）。

## 为什么做 Oryx

上游作者一直在读写 Markdown，也试过大多数免费工具。它们大多打开很慢，遇到大文件就卡顿或崩溃，或者只是把浏览器引擎或 Electron 包在一层壳里，做的事却只是其中一小部分。于是想要的是一个轻量的桌面应用：渲染排版后的 Markdown，在任何硬件上都能立刻打开，不把笔记交给地球另一边的什么人，还能导出干净的 PDF。Obsidian 最接近，只是它的仓库（vault）模式挡在了上游作者的工作流面前。

因此，Oryx 最初是一个渲染器，而不是编辑器。大多数 Markdown 工具默认先显示源码；浏览器不会把网页当作原始 HTML 打开，排好版的文档也不该这样。编辑功能顺理成章地跟了上来；等核心引擎能够胜任，电子书和漫画也加入了。有些想法被有意放弃：加入 PDF 阅读要多占 5 MB，却比不过专门的 PDF 阅读器；Git 或 AI 智能体集成也不太可能加入。未来的每个功能，都必须让 Oryx 保持“快速而美观”（`Fast and Beautiful`）。

## 反馈

欢迎在 [issues](https://github.com/wmahfoudh/oryx/issues) 里报告 bug、提出功能建议。报告 bug 时，请附上 Oryx 的版本号（`F1` 页面里有）、操作系统，可能的话再附上截图，以及能复现问题的文件（或最小片段）。

## 致谢

Oryx 内置五款字体：正文用 DejaVu Sans，代码用 Courier Prime，数学公式用 STIX Two Math，阿拉伯语用 Amiri，希伯来语用 David Libre。DejaVu 使用 DejaVu Fonts License，其余四款使用 SIL Open Font License。如果不喜欢默认字体，可以在设置（`Ctrl+,`）里把正文和代码字体换成系统里安装的任何字体。

[examples](examples/) 目录里的示例电子书是 [Standard Ebooks](https://standardebooks.org) 版的《福尔摩斯探案集》（*The Adventures of Sherlock Holmes*），属于公有领域，制作者以 CC0 协议将其贡献出来。同目录下的 8 MB 文件把采用 CC BY-SA 4.0 协议的维基百科文章和来自古腾堡计划（Project Gutenberg）的公有领域书籍合在一起，篇目列在文件的最后一节。

<details>
<summary><b>改编而来的主题配色</b>（均为 MIT 协议，感谢各位作者）</summary>

- Dracula（[draculatheme.com](https://draculatheme.com)）
- Nord（[nordtheme.com](https://www.nordtheme.com)）
- Gruvbox 深色与浅色（[morhetz/gruvbox](https://github.com/morhetz/gruvbox)）
- Catppuccin Mocha 与 Latte（[catppuccin.com](https://catppuccin.com)）
- Tokyo Night（[enkia/tokyo-night-vscode-theme](https://github.com/enkia/tokyo-night-vscode-theme)）
- Solarized 深色与浅色，作者 Ethan Schoenover（[ethanschoenover.com/solarized](https://ethanschoenover.com/solarized)）
- One Dark（[atom](https://github.com/atom/atom)）
- Everforest 深色与浅色（[sainnhe/everforest](https://github.com/sainnhe/everforest)）
- Rosé Pine 与 Rosé Pine Dawn（[rosepinetheme.com](https://rosepinetheme.com)）。`oryx-hero` 主题还用到了 Rosé Pine 的强调色。
- Kanagawa（[rebelot/kanagawa.nvim](https://github.com/rebelot/kanagawa.nvim)）
- Ayu Mirage 与 Light（[ayu-theme](https://github.com/ayu-theme/ayu-colors)）
- Night Owl，作者 Sarah Drasner（[sdras/night-owl-vscode-theme](https://github.com/sdras/night-owl-vscode-theme)）
- Horizon（[jolaleye/horizon-theme-vscode](https://github.com/jolaleye/horizon-theme-vscode)）
- Flexoki 深色与浅色，作者 Steph Ango（[stephango.com/flexoki](https://stephango.com/flexoki)）
- GitHub Light（[primer/primitives](https://github.com/primer/primitives)）

</details>

<details>
<summary><b>内置的语法文件</b>（syntect 默认集合之外的部分，感谢各位作者）</summary>

- TOML（[sublimehq/Packages](https://github.com/sublimehq/Packages)）
- INI（[jwortmann/ini-syntax](https://github.com/jwortmann/ini-syntax)，MIT）
- Kotlin（[guille/sublime-kotlin](https://github.com/guille/sublime-kotlin)），公有领域
- Swift（[aerobounce/Swift-Next](https://github.com/aerobounce/Swift-Next)），MIT
- TypeScript 与 TSX：微软的语法文件（Apache-2.0），由 [bat](https://github.com/sharkdp/bat) 转换
- Dockerfile（[keith-hall/Containerfile-sublime-syntax](https://github.com/keith-hall/Containerfile-sublime-syntax)），MIT
- Zig（[ziglang/sublime-zig-language](https://github.com/ziglang/sublime-zig-language)），MIT
- Terraform 与 HCL（[alexlouden/Terraform.tmLanguage](https://github.com/alexlouden/Terraform.tmLanguage)），MIT
- GraphQL（[dncrews/GraphQL-SublimeText3](https://github.com/dncrews/GraphQL-SublimeText3)），MIT
- Protocol Buffers（[VcamX/protobuf-syntax-highlighting](https://github.com/VcamX/protobuf-syntax-highlighting)），MIT

每份语法文件的许可证文本都与源码放在一起，位于 `assets/syntaxes/` 下。

</details>

<br>

<div align="center">

Oryx 是自由软件，以 [GNU General Public License v3.0](LICENSE) 许可证发布。

</div>
