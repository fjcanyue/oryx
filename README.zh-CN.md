<div align="center">

<!-- WORDMARK: the logo and "Oryx" side by side, on a rounded rectangle. wordmark-dark.svg has light text on a dark rectangle (dark mode), wordmark-light.svg has dark text on a light rectangle (light mode). -->
<h1 align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/wordmark-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="images/wordmark-light.svg">
  <img src="images/wordmark-dark.svg" alt="Oryx" width="260">
</picture>
</h1>

**写笔记、写文章、写代码的快速日常编辑器，自带最快的 Markdown 渲染器。**<br>
大文件不到一秒即开，Markdown 显示成排好版的页面，还能读电子书和漫画。<br>
支持 Linux、Windows 和 macOS。

<a href="https://github.com/wmahfoudh/oryx/releases"><img alt="Release" src="https://img.shields.io/github/v/release/wmahfoudh/oryx?style=for-the-badge&label=RELEASE&color=purple"></a>
<a href="https://www.rust-lang.org"><img alt="Language" src="https://img.shields.io/badge/LANGUAGE-RUST-orange?style=for-the-badge&logo=rust&logoColor=white"></a>
<a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/LICENSE-GPL--3.0-darkgreen?style=for-the-badge"></a>

[安装](#安装) · [功能](FEATURES.md) · [快捷键](SHORTCUTS.md) · [性能](PERFORMANCE.md) · [更新日志](CHANGELOG.md)

[English](README.md) | [简体中文](README.zh-CN.md) · 功能、快捷键等说明文档只有英文版

<img src="images/oryx.gif" alt="Oryx 演示：Markdown 与数学公式、专注模式和打字机模式、8 MB 文件、PDF 导出、194 MB 文件、代码、主题、电子书和漫画">

</div>

Oryx 是一款可以整天使用的编辑器，凡是文字的东西都能交给它：笔记、文章、脚本、配置文件、日志。日常需要的工具它都有，同时保持简单和快速。

Markdown 文件打开就是排好版的页面，标题、表格、图片和公式都在。按 `Ctrl+E` 编辑，再按一次 `Ctrl+E` 回到页面。没有菜单，也没有工具栏，一切都可以用键盘完成。

如今 Markdown 无处不在。如果你和 AI 助手一起工作，就会读到很多：回答、计划、报告。Oryx 最初是一个 Markdown 阅读器，而且是[最快的一个](PERFORMANCE.md#oryx-beside-other-editors)。想亲眼看看，打开 [examples](examples/) 目录里的 `markdown-challenge.md`：8 MB 的 Markdown，不到一秒就上屏。上游作者试过的其他编辑器要 6 到 40 秒，或者根本显示不出来。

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

Oryx 显示文件的第一页用不了一秒，哪怕文件有 200 MB。它是原生应用，里面没有网页浏览器，在旧笔记本上也运行良好。上游在每次发布前都会测量：具体数字以及与其他编辑器的对比，见 [PERFORMANCE.md](PERFORMANCE.md)。

### 专心写作

按 `F8`，正在写的这一行周围的文字会变暗。按 `F9`，文字滚动时你写的这一行始终停在窗口中间。文字的宽度和行与行之间的间距也都可以选择。

字数和阅读时间显示在窗口底部。想随手记点东西，按 `Ctrl+M` 直接开写。你打字的时候 Oryx 会留一份副本，崩溃或断电之后把笔记还给你。

文章写好后，带着格式复制进邮件或 Word 文档，或者按 `Ctrl+P` 生成 PDF。

<p align="center"><img src="images/focus.png" alt="在 Oryx 中开着专注模式和打字机模式写文章：中间五行是全彩的，其余部分变暗" width="800"></p>

### 代码

Oryx 是一个能应付日常代码的完整编辑器：脚本、配置文件、网页，或者项目里的一处修改。它为一百多种文件扩展名的代码着色，你可以：

- 用一个快捷键移动、复制、删除整行或注释掉整行
- 查找和替换，也支持正则表达式
- 双击一个单词，看它在别处的用法
- 显示行号，并用 `Ctrl+G` 跳到某一行
- 打开 50 MB 的源码文件并在里面打字

在终端里，`oryx main.rs:412` 打开文件并停在第 412 行，`git diff | oryx` 则把改动用颜色显示出来。

Oryx 可以取代 Notepad、Notepad++ 这类编辑器，启动也比 VS Code 或 Zed [更快](PERFORMANCE.md#oryx-beside-other-editors)。它不是 IDE：没有扩展，没有代码补全，也没有 Git 客户端。

<p align="center"><img src="images/code.png" alt="在 Oryx 中编辑代码，显示行号并使用正则查找替换" width="800"></p>

### Markdown

Oryx 认得你在 GitHub 上用的那套 Markdown，还不止这些：表格、任务列表、脚注、提示块（alert）、定义列表、高亮文字和可折叠区块。文件顶部的 front matter（元数据）显示成一张表格。

数学公式也能用，从一个简单的分数到整页的方程。[SYNTAX.md](SYNTAX.md) 说明各种写法，[MATH.md](MATH.md) 从第一个公式开始教。按 `F1` 可以在 Oryx 里打开这两份文档。

标记为 `mermaid` 的围栏代码块会直接渲染成图表，由不含浏览器的原生渲染器绘制；点击图片或图表，可以在查看器里单独放大查看，滚轮以指针为基准缩放，`Ctrl+C` 复制图片。

如果文件是 AI 助手写的，让它一直开在 Oryx 里：每次回到窗口，页面都是最新的。

<p align="center"><img src="images/markdown.png" alt="Oryx 渲染提示块、表格和排版后的数学公式" width="800"></p>

### 文件与文件夹

文件留在原地：没有书库，也不需要导入。侧栏显示文件夹里的文件和文档的大纲。

去了别的文件再回来，还停在原文的同一个位置。`Alt+Left` 和 `Alt+Right` 后退和前进，就像浏览器一样。中键点击侧栏里的文件，或按 `Ctrl+Enter`，会在第二个窗口里打开它。打开的文件在页面上方排成标签页，点击标签页就回到对应的文件。

<p align="center"><img src="images/sidebar.png" alt="Oryx 的侧栏：显示一个笔记文件夹，并打开了一篇笔记" width="800"></p>

### 主题

Oryx 内置 34 个主题，其中 12 个是为 Oryx 做的。按 `Ctrl+T`，用方向键在列表里移动：文档随着每个主题变化。你也可以改一个主题的颜色，或者做一个新主题。

<p align="center"><img src="images/themes.png" alt="文档上方打开的 Oryx 主题浏览器" width="800"></p>

### PDF 导出

`Ctrl+P` 生成一份和屏幕上的页面一模一样的 PDF，字体、颜色和数学公式都相同。PDF 有自己单独的设置，所以可以用深色主题阅读，导出成浅色的。

<p align="center"><img src="images/pdf.png" alt="Oryx 导出的 PDF" width="800"></p>

### 电子书与漫画

Oryx 可以打开 EPUB、MOBI、AZW3（Kindle）和 FB2 电子书，用你的主题和你的字体。一本书会从你上次停下的地方重新打开。想试试的话，《福尔摩斯探案集》（*The Adventures of Sherlock Holmes*）就在 examples 目录里。

阿拉伯语和希伯来语从右向左阅读，Oryx 随包带有专门的字体。同一页里可以把它们和英文混排。

<p align="center"><img src="images/book-arabic.png" alt="Oryx 中一本从右向左两端对齐的阿拉伯语电子书" width="800"></p>

Oryx 还能读 CBZ 和 CBR 漫画。可以滚动着往下看，也可以一次看一页或两页，日式漫画就从右向左排。

<p align="center"><img src="images/comic.jpg" alt="Oryx 中的一本漫画，双页并排" width="800"></p>

## 键盘

在 Oryx 里，一切都可以用键盘完成，用的还是你已经熟悉的快捷键：`Ctrl+F` 查找，`Ctrl+S` 保存，`Ctrl+B` 加粗。和 Vim 不同，不需要先学会一套命令才能打字。

`Escape` 关闭打开的东西；什么都没打开时，就退出 Oryx。按 `F1` 查看全部快捷键，也可以读 [SHORTCUTS.md](SHORTCUTS.md)。

<p align="center"><img src="images/editor-tricks.gif" width="800" alt="Oryx 快捷键，以及每一个在页面上的效果：标题、列表和任务、粗体和斜体、链接、粘贴的图片、表格、查找和替换、移动和隐藏行、大纲，以及帮助页面"></p>

| 按键 | 作用 |
|---|---|
| `Ctrl+E` | 在阅读和编辑之间切换 |
| `Ctrl+O` | 打开文件 |
| `Ctrl+Shift+B` | 显示或隐藏侧栏 |
| `F8` | 专注模式开或关（编辑时） |
| `F9` | 打字机模式开或关（编辑时） |
| `Ctrl+F` | 在文档中查找 |
| `Ctrl+G` | 跳转到 行:列 |
| `Alt+Left` / `Alt+Right` | 后退和前进 |
| `Ctrl+T` | 选择主题 |
| `Ctrl+,` | 设置：字体、字号、行距、自动保存、PDF 等 |
| `Ctrl+P` | 导出 PDF |
| `F1` | 全部快捷键和 Markdown 语法 |

在 macOS 上，把 `Ctrl` 换成 `Cmd`，并用 `Cmd+[` / `Cmd+]` 后退和前进。

## Oryx 适合我吗

Oryx 为每天和文字打交道、想要一个快速编辑器的人而做：

- **你写作**：文章、笔记或一本书，只想看见自己的文字，别的什么都不要。
- **你写代码**，或者正在学：打开一个文件，改完关掉，不想等 IDE 启动。
- **你用 AI 工具**，手头有很多 Markdown 文件要读、要改。
- **你读**电子书和漫画，想用自己喜欢的颜色和字体来读。

其他需求，别的工具可能更合适：

- 互链笔记、笔记关系图谱、插件或同步：Obsidian。
- 在排版后的文字里直接编辑：Typora 或 MarkText。
- 源码和预览并排：Ghostwriter，或带预览的 VS Code。
- 带扩展、Git 和语言服务器的完整代码编辑器：VS Code 或 Zed。
- 用来整理和转换电子书的书库软件：Calibre。
- 在终端里看 Markdown：Glow 或 Neovim。

## 隐私

Oryx 不需要账户，也不收集任何东西：不收集你打开了什么，不收集你怎么用，甚至不收集它已被安装。联网只做一件事：下载 Markdown 文件或电子书链接的网络图片。图片留在你的电脑上，`oryx --clear-cache` 可以清除。更多细节见 [PRIVACY.md](PRIVACY.md)。

## 已知限制

- 文本文件只以 UTF-8 打开。
- 不支持受 DRM 保护的电子书和固定版式的 EPUB。
- Markdown 文件里的 HTML 按 GitHub 的方式工作。带样式的完整网页不会显示。
- Mac 应用没有签名，上游作者也没有 Mac 可以测试。一些热心的 Mac 用户测试过较早的版本（谢谢你们！）。
- 中文、日文和韩文输入法在本 fork 里默认开启（上游默认关闭），在设置（`Ctrl+,`）里关掉 `Input method` 即可停用。这些输入法（暂时）没有在 Mac 上测试过。

## 为什么做 Oryx

上游作者一直在读写 Markdown，也试过大多数免费工具。它们大多打开很慢，遇到大文件就卡顿或崩溃。很多只是把编辑器装在一个网页浏览器里。上游作者需要的是一个轻量的桌面应用：显示排版后的 Markdown，在任何电脑上都能立刻打开，不把笔记交给地球另一边的什么人，还能做出干净的 PDF。Obsidian 最接近，只是它的仓库（vault）模式挡在了上游作者的工作流面前。

所以 Oryx 最初是一个阅读器。大多数 Markdown 工具先给你看源码。浏览器不会把网页当作原始 HTML 打开，排好版的文档也不该这样。编辑功能是接下来才有的，然后是电子书和漫画。有些想法被放弃了：PDF 阅读器要多占 5 MB，还比不过你已有的那些；Oryx 里也不太可能有 Git 或 AI 智能体。每个新功能都必须让 Oryx 保持“快速而美观”（`Fast and Beautiful`）。

## 反馈

欢迎在 [issues](https://github.com/wmahfoudh/oryx/issues) 里报告 bug、提出功能建议。报告 bug 时，请附上 Oryx 的版本号（`F1` 页面里有）、操作系统，可能的话再附上截图，以及能复现问题的文件（或最小片段）。

## 致谢

Oryx 内置五款字体：正文用 DejaVu Sans，代码用 Courier Prime，数学公式用 STIX Two Math，阿拉伯语用 Amiri，希伯来语用 David Libre。DejaVu 使用 DejaVu Fonts License，其余四款使用 SIL Open Font License。如果不喜欢默认字体，可以在设置（`Ctrl+,`）里把正文和代码字体换成系统里安装的任何字体。

[examples](examples/) 目录里的示例电子书是 [Standard Ebooks](https://standardebooks.org) 版的《福尔摩斯探案集》（*The Adventures of Sherlock Holmes*），属于公有领域，制作者以 CC0 协议将其贡献出来。同目录下的 8 MB 文件把采用 CC BY-SA 4.0 协议的维基百科文章和来自古腾堡计划（Project Gutenberg）的公有领域书籍合在一起，篇目列在文件的最后一节。

<details>
<summary><b>改编而来的主题配色</b>（均为 MIT 协议，感谢各位作者）</summary>

- Dracula（[draculatheme.com](https://www.draculatheme.com)）
- Nord（[nordtheme.com](https://www.nordtheme.com)）
- Gruvbox 深色与浅色（[morhetz/gruvbox](https://github.com/morhetz/gruvbox)）
- Catppuccin Mocha 与 Latte（[catppuccin.com](https://www.catppuccin.com)）
- Tokyo Night（[enkia/tokyo-night-vscode-theme](https://github.com/enkia/tokyo-night-vscode-theme)）
- Solarized 深色与浅色，作者 Ethan Schoenover（[ethanschoonover.com/solarized](https://ethanschoonover.com/solarized)）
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
