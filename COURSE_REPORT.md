# CrabMark：一只在终端里排版 Markdown 的小螃蟹

> Rust 程序设计课程作业报告  
> 项目类型：命令行工具 + TUI 应用  
> 项目名称：`crabmark`

## 1. 一句话介绍

CrabMark 是一个用 Rust 编写的终端 Markdown 渲染器和 TUI 阅读器。它没有把 Markdown 简单转换成 HTML，也没有直接调用现成的终端 Markdown 渲染库，而是自己实现了一条面向终端的渲染流水线：

```text
Markdown 文本
  -> pulldown-cmark 事件流
  -> 自定义 Document IR
  -> 终端宽度感知 LayoutDocument
  -> Plain / ANSI / Ratatui 渲染器
```

换句话说，Markdown 不是被原样打印出来，而是先被拆开、理解、排队，再走进终端。终端不是浏览器，但它也可以有自己的排版礼仪。

## 2. 为什么做这个项目

Markdown 是程序员每天都会接触的文本格式：README、实验报告、博客、课程笔记、项目文档，几乎都可以用它来写。常见的 Markdown 工具通常会把文本渲染到网页、编辑器预览窗口或者 PDF 中。但我想做一个更贴近命令行世界的工具：直接在终端中阅读 Markdown。

这个目标看上去不复杂：读文件，解析 Markdown，然后打印出来。但真正做下去会发现，终端渲染并不是“把 `#` 去掉、把 `**` 去掉”这么简单。它涉及很多具体问题：

- 标题、段落、列表、引用、代码块、表格要用不同方式展示。
- 终端宽度会变化，文本必须自动换行。
- 中文、日文、emoji 等字符在终端里的显示宽度和字节长度不同。
- 代码块需要高亮，表格需要对齐，搜索需要定位到渲染后的内容。
- TUI 模式里还要处理键盘事件、滚动、搜索、目录、帮助弹窗、演示模式。

因此，CrabMark 的重点不是“我会调用一个 Markdown 库”，而是“我能把解析结果组织成自己的中间表示，并设计一个终端专用的 layout/rendering pipeline”。这正好可以展示 Rust 课程中学到的 enum、pattern matching、模块化、错误处理、trait、测试等知识。

## 3. 功能展示

项目提供一个二进制程序 `crabmark`，支持普通阅读、stdout 输出、纯文本输出和演示模式。

常用命令如下：

```bash
cargo run -- examples/demo.md
cargo run -- examples/demo.md --stdout
cargo run -- examples/demo.md --plain --width 80
cargo run -- examples/slides.md --present
cargo test
```

`examples/demo.md` 是主要演示文档，里面包含标题、段落、行内样式、链接、本地猫咪图片、任务列表、有序列表、引用块、Rust 代码块、表格和水平分割线。`examples/assets/cat.jpg` 是一张本地猫图，用来展示图片 fallback 和终端图片协议支持。`examples/slides.md` 则用于演示模式，会按水平分割线拆成一页一页的终端幻灯片。

![CrabMark 默认 TUI 阅读界面](docs/screenshots/01-tui-view.png)

*图 1：默认 TUI 阅读界面，展示标题、段落、链接、本地图片 fallback、列表和代码块。*

在默认 TUI 模式中，用户可以：

- 使用 `j/k` 或方向键滚动。
- 使用 `/` 搜索，`n/N` 跳转到下一个或上一个匹配。
- 使用 `t` 打开或关闭目录面板。
- 使用 `Tab` 在正文和目录之间切换焦点。
- 使用 `r` 重新读取文件。
- 使用 `?` 打开帮助。
- 按住 `Ctrl` 点击链接，用系统浏览器或 opener 打开。

在 stdout ANSI 模式中，如果终端支持 Kitty 或 iTerm2 兼容的 inline image protocol，本地图片可以直接显示在终端里；如果终端不支持，或者图片是远程 URL，则会退回到可读的文本形式：

```text
[image: A tabby cat] assets/cat.jpg
```

![CrabMark ANSI stdout 与终端图片展示](docs/screenshots/02-stdout-image.png)

*图 2：ANSI stdout 渲染，本地图片在支持 Kitty/iTerm2 协议的终端中显示；不支持时会回退为可读文本。*

## 4. 核心架构

CrabMark 的整体结构可以概括为五层：

```text
Markdown source
  -> markdown::parse
  -> markdown::ast::Document
  -> layout::LayoutDocument
  -> render::ansi / render::tui
  -> terminal
```

第一层是 Markdown 源文本。程序从文件中读取原始字符串。

第二层使用 `pulldown-cmark` 产生事件流。项目允许使用成熟 parser，因为课程重点不是重新发明 Markdown 语法解析器，而是 parser 之后的建模、布局和渲染。

第三层是自定义 IR，也就是 `Document`、`Block`、`Inline` 等数据结构。它们把 Markdown 内容变成 Rust enum，可以用 pattern matching 处理。例如 `Block::Heading` 表示标题，`Block::List` 表示列表，`Inline::Strong` 表示粗体，`Inline::Image` 表示图片。

第四层是 layout。这里会把文档结构转换成 `LayoutDocument`，其中包含一行一行的 `RenderLine`，每行由多个带样式的 `RenderSpan` 组成。这个阶段会处理终端宽度、换行、列表缩进、代码块边框、表格列宽、TOC 目录等问题。

第五层是渲染后端。Plain renderer 用于稳定测试；ANSI renderer 输出带颜色和样式的字符串；TUI renderer 把 `RenderLine` 转换成 Ratatui 的 `Line` 和 `Span`，交给终端界面绘制。

这条流水线的好处是每层职责清晰。parser 不关心终端宽度，layout 不关心键盘事件，renderer 不需要重新理解 Markdown 语法。每层只做自己的事情，像一队排好班的小螃蟹，把 Markdown 从海边搬到终端里。

## 5. Rust 设计亮点

### 5.1 enum 和 pattern matching

Markdown 天然适合用 enum 建模。一个 block 可能是标题、段落、列表、引用块、代码块、表格、水平线或 HTML fallback；一个 inline 可能是普通文本、强调、粗体、删除线、行内代码、链接、图片或换行。

Rust 的 enum 让这些情况可以被明确表达出来，而不是用一堆字符串标签或松散的 map 拼凑。处理时通过 `match` 分支逐个覆盖，也能让编译器帮忙提醒“还有哪种情况没处理”。

### 5.2 owned String，降低生命周期复杂度

parser 事件中可能带有借用数据，但项目的自定义 IR 使用 owned `String`。这样做会有一些拷贝成本，但对课程项目来说收益更大：数据结构更稳定，测试更容易写，模块之间不需要被复杂生命周期绑在一起。

### 5.3 错误处理

项目使用 `thiserror` 定义结构化错误，例如读取文件失败、主题名无效、宽度非法、终端初始化失败、语法高亮失败等。`main.rs` 层使用 `anyhow` 汇总错误，让二进制入口保持简洁。

### 5.4 trait 抽象渲染器

渲染器使用 trait 表达统一接口：

```rust
pub trait Renderer {
    type Output;

    fn render(&self, document: &LayoutDocument) -> Result<Self::Output, CrabError>;
}
```

Plain/ANSI/TUI 虽然输出方式不同，但它们都消费同一个 `LayoutDocument`。这使项目的核心 pipeline 更像一个可扩展系统，而不是一段只能跑一次的脚本。

### 5.5 模块化组织

项目没有把核心逻辑塞进 `main.rs`。主要模块包括：

- `markdown`：自定义 AST、parser adapter、纯文本提取。
- `layout`：宽度计算、自动换行、代码块、表格。
- `render`：ANSI、TUI、终端图片协议。
- `app`：TUI 状态、事件处理、搜索、演示模式、链接打开。
- `highlight`：基于 `syntect` 的代码高亮。

这样的组织方式让功能边界比较清楚，也方便单独测试。

## 6. 关键实现细节

### 6.1 Markdown 解析

CrabMark 使用 `pulldown-cmark::Parser::new_ext`，并开启表格、脚注、删除线、任务列表等扩展。parser 事件流会被转换成自定义的 `Document`。

对于标题、段落、列表、任务列表、代码块、表格等常见结构，项目会转换成明确的 IR。对于无法完整语义化处理的内容，例如部分 HTML 或脚注定义，则以 fallback block 的方式保留可读文本，避免静默丢失内容。

### 6.2 终端宽度和 Unicode

终端里的“宽度”不是字符串长度。英文字符通常占 1 列，中文字符通常占 2 列，emoji 的显示宽度也不能简单按字节算。CrabMark 使用 `unicode-width` 计算 display width，并在 layout 阶段保证渲染行不超过指定宽度。

自动换行支持：

- 英文按空格优先换行。
- 中文等无空格文本按字符宽度换行。
- 超长单词硬切分。
- span 样式跨行保留。
- 图片、链接等元数据在换行后尽量保留正确归属。

### 6.3 标题、代码块和表格

标题不是原样输出 Markdown 标记。一级标题会显示标题文本和粗下划线，二级标题显示标题文本和细下划线，三级到六级标题使用轻量前缀区分层级。

代码块会被放进终端边框中，并显示语言名。Rust 等语言可以通过 `syntect` 进行语法高亮；未知语言会退回普通代码样式。长代码行默认截断并加省略号，也可以通过 `--wrap-code` 选择换行。

表格会根据终端宽度计算列宽。宽终端下尽量显示完整边框表格；窄终端下进入 compact fallback，避免表格在狭小窗口里变成不可读的线条迷宫。

### 6.4 TUI 交互

默认运行：

```bash
cargo run -- examples/demo.md
```

会进入 Ratatui 阅读模式。TUI 状态由 `AppState` 维护，包括文件路径、原始文本、解析后的文档、layout 结果、滚动位置、搜索状态、TOC 状态、主题和布局选项。

事件处理使用 `crossterm`。键盘事件负责滚动、搜索、退出、reload、打开帮助等；鼠标事件支持 `Ctrl` + 左键点击链接。链接不会靠屏幕文本猜 URL，而是保存在 `RenderSpan` 的 metadata 中，因此即使文本被换行或搜索高亮，也仍然能找到对应链接。

### 6.5 搜索和目录

搜索基于 layout 后的可见文本，而不是原始 Markdown 源码。这样用户看到什么，就搜索什么。搜索结果保存为行号和范围，`n/N` 可以在结果之间移动。TOC 则在 layout 标题时生成，记录标题等级、标题文本和对应行号。

### 6.6 演示模式

演示模式使用：

```bash
cargo run -- examples/slides.md --present
```

文档会按水平分割线拆成多张 slide。用户可以用 `Right`、`Space`、`l` 下一页，用 `Left`、`h` 上一页，用 `q` 退出。这个功能让 CrabMark 不只是阅读器，也可以变成一个“终端答辩小助手”。

![CrabMark 演示模式 slide](docs/screenshots/05-presentation.png)

*图 3：演示模式会按水平分割线拆分 Markdown，并在终端中显示页码。*

### 6.7 终端图片

Markdown 图片在普通终端中默认退回文本显示，例如：

```text
[image: A tabby cat] assets/cat.jpg
```

在支持 Kitty 或 iTerm2 兼容 inline image protocol 的终端中，ANSI stdout 模式可以显示本地图片。实现时会读取本地图片文件，JPEG/PNG 通过 `image` crate 解码；Kitty 路径会重新编码成 PNG 数据并按协议分块输出，iTerm2 路径则使用 inline file escape。

项目不会下载远程图片，也不会尝试支持所有终端图片协议。这个边界是有意保留的：课程项目应该展示核心能力，而不是变成一只试图支持全世界终端协议的超级螃蟹。

## 7. 测试与质量保障

项目包含单元测试、snapshot 测试和 CLI smoke 测试。主要覆盖：

- Markdown parser：标题、行内样式、任务列表、表格、脚注 fallback。
- 宽度计算：ASCII、CJK、emoji、截断。
- 自动换行：英文、中文、长单词、样式保留。
- 布局质量：窄宽度 demo 不超宽，长标题不超宽。
- 表格：宽终端表格、窄终端 fallback。
- 搜索：大小写不敏感匹配、结果跳转。
- 演示模式：按水平线拆 slide，空文档也不 panic。
- 终端图片：base64 编码、Kitty escape、本地图片和远程图片 fallback。
- CLI smoke：plain/stdout/dump-ir 和文件不存在错误。

最终检查命令如下：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Plain renderer 的 snapshot 测试使用固定宽度，避免不同终端环境造成输出不稳定。测试的目标不是证明项目完美，而是把最容易回归的地方钉住：宽度、换行、渲染文本、CLI 基本行为。

## 8. 当前限制

CrabMark 不是完整的 GitHub Flavored Markdown 实现。它支持课程项目中常见且有展示价值的 Markdown 元素，但不追求覆盖所有边角语义。

当前限制包括：

- 不渲染远程图片，不做网络请求。
- 终端图片只支持本地文件和部分终端协议。
- TUI 中图片仍以 fallback 文本为主，终端图片主要在 ANSI stdout 模式展示。
- 表格在极窄终端下会降级为 compact 文本，而不是强行保持边框表格。
- 语法高亮依赖 `syntect` 的默认语法和主题，未知语言会退回普通代码样式。
- 配置文件模块已有基础结构，但不是项目最核心的展示点。

这些限制并不意味着项目失败，反而帮助项目保持边界清晰：CrabMark 的核心是终端 Markdown pipeline，而不是浏览器、图片查看器或完整 Markdown 规范测试器。

## 9. 我认为最有价值的部分

这个项目最有价值的地方，是它把一个看起来简单的任务拆成了真实的软件工程问题。

如果只是把 Markdown 原文读出来，再做几次字符串替换，代码可能很短，但学不到太多。CrabMark 的做法是先把文档变成结构，再把结构变成布局，再把布局交给不同渲染器。这个过程让我更直观地理解了“中间表示”的意义：IR 不是为了让代码显得高级，而是为了让复杂功能有一个可以依靠的中心。

Rust 在这个项目里也很合适。enum 适合表达 Markdown 的多种结构；pattern matching 适合处理不同 block 和 inline；Result 和错误类型让失败路径更明确；模块系统让 parser、layout、render、app 不至于互相缠成一团；测试则保证每次改动之后，小螃蟹没有把自己的腿绊住。

## 10. 总结

CrabMark 是一个 Rust 终端 Markdown 渲染器和 TUI 阅读器。它支持 Markdown 解析、自定义文档 IR、宽度感知布局、Plain/ANSI/TUI 渲染、代码高亮、表格、搜索、TOC、演示模式、链接点击和本地终端图片展示。

从课程作业角度看，它展示了 Rust 的核心语法和工程能力；从使用体验角度看，它也确实可以拿来阅读 Markdown、播放 slides、展示 demo。它还不完美，但它已经有了清楚的架构、稳定的测试和明确的边界。

如果要用一句话结束这份报告，我会这样说：

> CrabMark 做的不是“把 Markdown 打印到终端”，而是“让 Markdown 在终端里认真坐好”。
