# CrabMark：终端 Markdown 渲染器与 TUI 阅读器

> Rust 程序设计课程作业报告  
> 项目类型：命令行工具 + TUI 应用  
> 项目名称：`crabmark`

## 1. 项目简介

CrabMark 是一个用 Rust 编写的终端 Markdown 渲染器和 TUI 阅读器。它不是简单地把 Markdown 转换成 HTML，也不是直接调用现成的终端 Markdown 渲染库，而是实现了一条面向终端显示的渲染流程：

```text
Markdown 文本
  -> pulldown-cmark 事件流
  -> 自定义 Document IR
  -> 终端宽度感知 LayoutDocument
  -> Plain / ANSI / Ratatui 渲染器
```

也就是说，Markdown 文本会先被解析成结构化数据，再根据终端宽度进行布局，最后交给不同的渲染后端输出。这个项目的重点是设计一套适合终端环境的 Markdown 排版与渲染流程。

## 2. 项目背景

Markdown 是程序员日常使用频率很高的文本格式，常见于 README、实验报告、博客、课程笔记和项目文档中。现有工具通常会把 Markdown 渲染到网页、编辑器预览窗口或 PDF 中，而这个项目希望提供一种更贴近命令行使用场景的阅读方式：直接在终端中查看 Markdown 文档。

这个目标表面上看起来只是“读取文件、解析 Markdown、打印结果”，但实际实现时会遇到不少终端环境下特有的问题：

- 标题、段落、列表、引用、代码块、表格需要有不同的显示方式。
- 终端宽度可能变化，文本需要根据宽度自动换行。
- 中文、日文、emoji 等字符的显示宽度不能简单按字节长度计算。
- 代码块需要语法高亮，表格需要对齐，搜索需要定位到渲染后的内容。
- TUI 模式还需要处理键盘事件、滚动、搜索、目录、帮助弹窗和演示模式。

因此，CrabMark 的核心并不只是“使用 Markdown 解析库”，而是在解析之后建立自己的中间表示，并围绕终端显示设计 layout 和 rendering pipeline。这个过程也能够比较集中地体现 Rust 课程中涉及的 enum、pattern matching、模块化、错误处理、trait 和测试等内容。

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

`examples/demo.md` 是主要演示文档，包含标题、段落、行内样式、链接、本地图片、任务列表、有序列表、引用块、Rust 代码块、表格和水平分割线。`examples/assets/cat.jpg` 用于展示图片 fallback 和终端图片协议支持。`examples/slides.md` 用于演示模式，会按水平分割线拆分为多页终端幻灯片。

![CrabMark 默认 TUI 阅读界面](docs/screenshots/01-tui-view.png)

*图 1：默认 TUI 阅读界面，展示标题、段落、链接、本地图片 fallback、列表和代码块。*

在默认 TUI 模式中，用户可以：

- 使用 `j/k` 或方向键滚动。
- 使用 `/` 搜索，`n/N` 跳转到下一个或上一个匹配。
- 使用 `t` 打开或关闭目录面板。
- 使用 `Tab` 在正文和目录之间切换焦点。
- 使用 `r` 重新读取文件。
- 使用 `?` 打开帮助。
- 按住 `Ctrl` 点击链接，通过系统浏览器或 opener 打开。

在 stdout ANSI 模式中，如果终端支持 Kitty 或 iTerm2 兼容的 inline image protocol，本地图片可以直接显示在终端里；如果终端不支持，或者图片是远程 URL，则会回退为可读的文本形式：

```text
[image: A tabby cat] assets/cat.jpg
```

![CrabMark ANSI stdout 与终端图片展示](docs/screenshots/02-stdout-image.png)

*图 2：ANSI stdout 渲染，本地图片在支持 Kitty/iTerm2 协议的终端中显示；不支持时回退为可读文本。*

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

第二层使用 `pulldown-cmark` 产生事件流。项目选择使用成熟的 Markdown parser，把实现重点放在解析之后的数据建模、布局和渲染上。

第三层是自定义 IR，也就是 `Document`、`Block`、`Inline` 等数据结构。它们把 Markdown 内容表示为 Rust enum，便于通过 pattern matching 处理不同类型的文档元素。例如 `Block::Heading` 表示标题，`Block::List` 表示列表，`Inline::Strong` 表示粗体，`Inline::Image` 表示图片。

第四层是 layout。这个阶段会把文档结构转换成 `LayoutDocument`，其中包含一行一行的 `RenderLine`，每行由多个带样式的 `RenderSpan` 组成。layout 阶段负责处理终端宽度、自动换行、列表缩进、代码块边框、表格列宽和目录信息等问题。

第五层是渲染后端。Plain renderer 用于稳定测试；ANSI renderer 输出带颜色和样式的字符串；TUI renderer 把 `RenderLine` 转换成 Ratatui 的 `Line` 和 `Span`，交给终端界面绘制。

这种分层设计让各个模块职责比较清楚。parser 不需要关心终端宽度，layout 不需要处理键盘事件，renderer 也不需要重新理解 Markdown 语法。

## 5. Rust 设计要点

### 5.1 enum 和 pattern matching

Markdown 的结构很适合用 enum 表达。一个 block 可能是标题、段落、列表、引用块、代码块、表格、水平线或 HTML fallback；一个 inline 可能是普通文本、强调、粗体、删除线、行内代码、链接、图片或换行。

Rust 的 enum 能够明确表示这些不同情况。处理时使用 `match` 分支逐个覆盖，也能让编译器帮助检查是否遗漏了某种类型。

### 5.2 使用 owned String 降低生命周期复杂度

`pulldown-cmark` 的事件中可能包含借用数据，但项目的自定义 IR 使用 owned `String`。这样会带来一定拷贝成本，但可以降低生命周期管理的复杂度，使数据结构更稳定，也方便模块之间传递和编写测试。

### 5.3 错误处理

项目使用 `thiserror` 定义结构化错误，例如读取文件失败、主题名无效、宽度非法、终端初始化失败、语法高亮失败等。`main.rs` 层使用 `anyhow` 汇总错误，使二进制入口保持简洁。

### 5.4 使用 trait 抽象渲染器

渲染器使用 trait 表达统一接口：

```rust
pub trait Renderer {
    type Output;

    fn render(&self, document: &LayoutDocument) -> Result<Self::Output, CrabError>;
}
```

Plain、ANSI 和 TUI 渲染器的输出方式不同，但它们都消费同一个 `LayoutDocument`。这样可以让核心 pipeline 更容易扩展，也方便后续增加新的渲染后端。

### 5.5 模块化组织

项目没有把核心逻辑集中在 `main.rs` 中，而是按功能拆分为多个模块：

- `markdown`：自定义 AST、parser adapter、纯文本提取。
- `layout`：宽度计算、自动换行、代码块、表格。
- `render`：ANSI、TUI、终端图片协议。
- `app`：TUI 状态、事件处理、搜索、演示模式、链接打开。
- `highlight`：基于 `syntect` 的代码高亮。

这样的组织方式使功能边界更清楚，也方便单独测试和维护。

## 6. 关键实现细节

### 6.1 Markdown 解析

CrabMark 使用 `pulldown-cmark::Parser::new_ext`，并开启表格、脚注、删除线、任务列表等扩展。parser 事件流会被转换成项目自定义的 `Document`。

对于标题、段落、列表、任务列表、代码块、表格等常见结构，项目会转换成明确的 IR。对于暂未完整语义化处理的内容，例如部分 HTML 或脚注定义，则以 fallback block 的方式保留可读文本，避免内容被直接丢弃。

### 6.2 终端宽度和 Unicode

终端中的显示宽度不等同于字符串长度。英文字符通常占 1 列，中文字符通常占 2 列，emoji 的显示宽度也不能按字节长度计算。CrabMark 使用 `unicode-width` 计算 display width，并在 layout 阶段尽量保证渲染行不超过指定宽度。

自动换行支持以下情况：

- 英文文本优先按空格换行。
- 中文等无空格文本按字符宽度换行。
- 超长单词进行硬切分。
- span 样式在跨行后继续保留。
- 图片、链接等元数据在换行后尽量保持正确归属。

### 6.3 标题、代码块和表格

标题不会原样输出 Markdown 标记。一级标题会显示标题文本和粗下划线，二级标题显示标题文本和细下划线，三级到六级标题使用轻量前缀区分层级。

代码块会被放入终端边框中，并显示语言名。Rust 等语言可以通过 `syntect` 进行语法高亮；未知语言则回退到普通代码样式。长代码行默认截断并加省略号，也可以通过 `--wrap-code` 选择换行。

表格会根据终端宽度计算列宽。在较宽的终端中尽量显示完整边框表格；在较窄的终端中进入 compact fallback，避免表格边框占用过多空间，影响可读性。

### 6.4 TUI 交互

默认运行：

```bash
cargo run -- examples/demo.md
```

程序会进入 Ratatui 阅读模式。TUI 状态由 `AppState` 维护，包括文件路径、原始文本、解析后的文档、layout 结果、滚动位置、搜索状态、目录状态、主题和布局选项。

事件处理使用 `crossterm`。键盘事件负责滚动、搜索、退出、reload、打开帮助等操作；鼠标事件支持 `Ctrl` + 左键点击链接。链接地址保存在 `RenderSpan` 的 metadata 中，因此即使文本被换行或搜索高亮，程序仍然可以定位到对应链接。

### 6.5 搜索和目录

搜索基于 layout 后的可见文本，而不是原始 Markdown 源码。这样可以保证用户搜索的是自己在界面中实际看到的内容。搜索结果保存为行号和范围，`n/N` 可以在结果之间切换。

目录信息在 layout 标题时生成，记录标题等级、标题文本和对应行号，供 TUI 模式中的目录面板使用。

### 6.6 演示模式

演示模式使用：

```bash
cargo run -- examples/slides.md --present
```

文档会按水平分割线拆分为多张 slide。用户可以用 `Right`、`Space`、`l` 切换到下一页，用 `Left`、`h` 返回上一页，用 `q` 退出。这个功能使 CrabMark 除了作为阅读器使用，也可以用于简单的终端演示场景。

![CrabMark 演示模式 slide](docs/screenshots/05-presentation.png)

*图 3：演示模式会按水平分割线拆分 Markdown，并在终端中显示页码。*

### 6.7 终端图片

Markdown 图片在普通终端中默认回退为文本显示，例如：

```text
[image: A tabby cat] assets/cat.jpg
```

在支持 Kitty 或 iTerm2 兼容 inline image protocol 的终端中，ANSI stdout 模式可以显示本地图片。实现时会读取本地图片文件，JPEG/PNG 通过 `image` crate 解码；Kitty 路径会重新编码成 PNG 数据并按协议分块输出，iTerm2 路径则使用 inline file escape。

项目不会下载远程图片，也不尝试支持所有终端图片协议。这个边界是有意保留的：课程项目的重点是终端 Markdown 渲染流程，而不是实现完整的图片查看器。

## 7. 测试与质量保障

项目包含单元测试、snapshot 测试和 CLI smoke 测试。主要覆盖以下内容：

- Markdown parser：标题、行内样式、任务列表、表格、脚注 fallback。
- 宽度计算：ASCII、CJK、emoji、截断。
- 自动换行：英文、中文、长单词、样式保留。
- 布局质量：窄宽度 demo 不超宽，长标题不超宽。
- 表格：宽终端表格、窄终端 fallback。
- 搜索：大小写不敏感匹配、结果跳转。
- 演示模式：按水平线拆分 slide，空文档不 panic。
- 终端图片：base64 编码、Kitty escape、本地图片和远程图片 fallback。
- CLI smoke：plain/stdout/dump-ir 和文件不存在错误。

最终检查命令如下：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Plain renderer 的 snapshot 测试使用固定宽度，避免不同终端环境造成输出不稳定。测试的重点是覆盖容易发生回归的部分，包括宽度计算、自动换行、渲染文本和 CLI 基本行为。

## 8. 当前限制

CrabMark 不是完整的 GitHub Flavored Markdown 实现。它支持课程项目中常见且有展示价值的 Markdown 元素，但不追求覆盖所有边角语义。

当前限制包括：

- 不渲染远程图片，不做网络请求。
- 终端图片只支持本地文件和部分终端协议。
- TUI 中图片仍以 fallback 文本为主，终端图片主要在 ANSI stdout 模式展示。
- 表格在极窄终端下会降级为 compact 文本，而不是强行保持边框表格。
- 语法高亮依赖 `syntect` 的默认语法和主题，未知语言会回退到普通代码样式。
- 配置文件模块已有基础结构，但不是项目最核心的展示点。

这些限制主要是为了让项目范围保持清晰。CrabMark 的核心目标是展示终端 Markdown pipeline，而不是实现浏览器、图片查看器或完整 Markdown 规范测试器。

## 9. 项目收获

这个项目的主要价值在于把一个看似简单的功能拆解成了较完整的软件工程问题。

如果只是读取 Markdown 原文并做少量字符串替换，代码会更短，但难以处理宽度、样式、搜索、表格和不同输出后端等问题。CrabMark 选择先把文档变成结构化数据，再把结构转换为布局，最后交给不同渲染器输出。通过这个过程，可以更直观地理解中间表示在复杂程序中的作用：它为后续功能提供了一个稳定的基础。

Rust 也比较适合这个项目。enum 适合表达 Markdown 的多种结构；pattern matching 适合处理不同 block 和 inline；`Result` 和错误类型让失败路径更明确；模块系统则帮助 parser、layout、render 和 app 保持相对清晰的边界。

## 10. 总结

CrabMark 是一个 Rust 终端 Markdown 渲染器和 TUI 阅读器。它支持 Markdown 解析、自定义文档 IR、宽度感知布局、Plain/ANSI/TUI 渲染、代码高亮、表格、搜索、目录、演示模式、链接点击和本地终端图片展示。

通过这个项目，我实现了一条从 Markdown 源文本到终端显示结果的完整流程，也在实践中使用了 Rust 的类型系统、错误处理、模块化和测试工具。项目仍有继续扩展的空间，但已经能够较完整地展示一个面向终端的 Markdown 阅读工具的基本设计和实现。
