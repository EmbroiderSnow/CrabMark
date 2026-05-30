# CrabMark：Rust 终端 Markdown 渲染器项目设计与 Codex 执行计划

版本：0.1  
目标使用者：Rust 程序设计课程期末项目开发者，以及负责实现的 Codex 代码代理  
项目形态：Rust CLI + TUI 应用  
推荐项目名：`crabmark`  
推荐二进制名：`crabmark`

---

## 1. 项目定位

`crabmark` 是一个用 Rust 实现的终端 Markdown 阅读器。它不是简单地把 Markdown 文本做字符串替换，而是实现一条完整的终端渲染管线：

```text
Markdown 文件
  -> Markdown parser event stream
  -> 自定义 Document IR
  -> 终端宽度自适应 layout
  -> 带样式 RenderLine
  -> ANSI stdout / Ratatui TUI / Presentation mode
```

项目需要体现 Rust 的以下能力：

1. 使用 enum 和 pattern matching 建模 Markdown block / inline 结构。
2. 使用 trait 抽象不同渲染后端。
3. 使用错误类型管理文件读取、解析、渲染、终端初始化等失败场景。
4. 使用 `unicode-width` 正确处理中文、日文、emoji 等终端显示宽度。
5. 使用 snapshot tests 验证渲染输出。
6. 使用 TUI 事件循环实现滚动、搜索、目录导航和演示模式。

核心卖点：**“我没有把 Markdown 转 HTML，而是自己做了一个面向终端的 Markdown layout/rendering pipeline。”**

---

## 2. 最终功能范围

### 2.1 必须实现的 MVP 功能

MVP 必须支持以下 Markdown 元素：

1. 标题：`#` 到 `######`
2. 段落
3. 粗体：`**text**`
4. 斜体：`*text*`
5. 删除线：`~~text~~`
6. 行内代码：`` `code` ``
7. 链接：`[label](url)`
8. 图片：`![alt](url)`，终端中渲染为 `[image: alt] url`
9. 无序列表
10. 有序列表
11. 任务列表：`- [x] done` / `- [ ] todo`
12. 引用块：`>`
13. 分割线：`---`
14. fenced code block：

    ````markdown
    ```rust
    fn main() {}
    ```
    ````

15. 表格
16. 终端宽度自适应换行
17. TUI 滚动浏览
18. 搜索
19. 标题目录导航
20. presentation mode：把 Markdown 按水平分割线拆成终端幻灯片

### 2.2 非 MVP，可作为加分功能

1. 配置文件：`~/.config/crabmark/config.toml`
2. 多主题：dark / light / mono
3. OSC 8 hyperlink 支持
4. 文件监听与自动 reload
5. 鼠标滚动
6. 代码块横向滚动
7. 导出 ANSI 文本到文件
8. `--dump-ir` 调试输出
9. 简单 benchmark

### 2.3 明确不做

1. 不实现完整 GitHub Flavored Markdown 的所有边角语义。
2. 不渲染真实图片，不支持 Kitty / Sixel / iTerm2 image protocol。
3. 不做网络请求，不读取远程 URL。
4. 不调用现成的终端 Markdown 渲染库完成核心功能，例如不要直接用 `termimad` 代替自己的 renderer。
5. 不需要自己实现 Markdown parser；允许使用 `pulldown-cmark` 作为 parser，但必须自己实现 IR、layout 和 renderer。

---

## 3. 技术选型

### 3.1 推荐依赖

`Cargo.toml` 建议如下。Codex 可以根据当前 crates.io 可用版本微调 patch version，但不要更换主技术路线。

```toml
[package]
name = "crabmark"
version = "0.1.0"
edition = "2021"
description = "A terminal Markdown renderer and TUI viewer written in Rust."
license = "MIT OR Apache-2.0"

[dependencies]
anyhow = "1"
thiserror = "2"
clap = { version = "4.6", features = ["derive"] }
pulldown-cmark = "0.13"
ratatui = "0.30"
crossterm = "0.29"
syntect = "5.3"
unicode-width = "0.2"
serde = { version = "1", features = ["derive"] }
toml = "0.9"

[dev-dependencies]
insta = { version = "1.47", features = ["yaml"] }
pretty_assertions = "1"
tempfile = "3"
```

依赖用途：

| 依赖 | 用途 |
|---|---|
| `clap` | 命令行参数解析 |
| `pulldown-cmark` | Markdown 事件流解析 |
| `ratatui` | TUI 绘制、布局和 widget |
| `crossterm` | 终端事件、raw mode、跨平台终端控制 |
| `syntect` | 代码块语法高亮 |
| `unicode-width` | 计算终端显示宽度 |
| `serde` / `toml` | 配置文件与主题配置 |
| `thiserror` | 结构化错误类型 |
| `anyhow` | binary 层错误聚合 |
| `insta` | snapshot tests |

---

## 4. CLI 设计

### 4.1 基本命令

```bash
crabmark README.md
```

默认进入 TUI 阅读模式。

### 4.2 参数

```bash
crabmark <FILE> [OPTIONS]

Arguments:
  <FILE>                         Markdown file to render

Options:
      --stdout                   Render to stdout with ANSI styles, then exit
      --plain                    Render to stdout without ANSI styles, then exit
      --present                  Start presentation mode
      --width <WIDTH>            Force render width; useful for tests and stdout mode
      --theme <THEME>            Theme name: dark, light, mono [default: dark]
      --no-highlight             Disable code syntax highlighting
      --wrap-code                Wrap long code lines instead of truncating
      --toc                      Start TUI with outline panel visible
      --dump-ir                  Print parsed intermediate representation for debugging
  -h, --help                     Print help
  -V, --version                  Print version
```

### 4.3 使用示例

```bash
crabmark README.md
crabmark README.md --stdout
crabmark README.md --plain --width 80
crabmark README.md --present
crabmark README.md --toc
crabmark README.md --theme mono --no-highlight
```

---

## 5. 用户交互设计

### 5.1 TUI 阅读模式

键盘绑定：

| 按键 | 行为 |
|---|---|
| `q` / `Esc` | 退出 |
| `j` / `Down` | 向下滚动一行 |
| `k` / `Up` | 向上滚动一行 |
| `PageDown` / `Space` | 向下翻页 |
| `PageUp` | 向上翻页 |
| `g` / `Home` | 跳到文档开头 |
| `G` / `End` | 跳到文档结尾 |
| `/` | 进入搜索输入 |
| `Enter` | 提交搜索 |
| `n` | 下一个搜索结果 |
| `N` | 上一个搜索结果 |
| `t` | 显示/隐藏目录面板 |
| `Tab` | 在目录和正文之间切换焦点 |
| `r` | 重新读取文件并重排版 |
| `?` | 显示帮助弹窗 |

界面布局：

```text
┌─ CrabMark: README.md ─────────────────────────────────────────────┐
│ q quit  / search  t toc  ? help                                   │
├──────────────────────┬────────────────────────────────────────────┤
│ Outline              │ # Project Title                            │
│ 1. Intro             │                                            │
│ 2. Installation      │ This is a rendered Markdown document.       │
│ 3. Usage             │                                            │
│ 4. Architecture      │ ┌─ rust ────────────────────────────────┐  │
│                      │ │ fn main() {                           │  │
│                      │ │     println!("hello");                │  │
│                      │ │ }                                      │  │
│                      │ └────────────────────────────────────────┘  │
└──────────────────────┴────────────────────────────────────────────┘
```

当 `--toc` 未启用时，正文区域占满全部宽度。

### 5.2 Presentation mode

`--present` 模式中，文档按 `Block::HorizontalRule` 拆成 slides。每个 slide 独立 layout 到当前终端窗口。

按键：

| 按键 | 行为 |
|---|---|
| `q` / `Esc` | 退出 |
| `Right` / `Space` / `l` | 下一页 |
| `Left` / `h` | 上一页 |
| `Home` | 第一页 |
| `End` | 最后一页 |
| `?` | 帮助 |

界面：

```text
┌─ CrabMark Presentation ────────────────────────────── Slide 2/8 ─┐
│                                                                  │
│                         Architecture                             │
│                                                                  │
│     Markdown -> IR -> Layout -> RenderLine -> Terminal           │
│                                                                  │
└──────────────────────────────────────────────────────────────────┘
```

---

## 6. 架构设计

### 6.1 模块结构

```text
src/
  main.rs
  cli.rs
  error.rs
  config.rs
  theme.rs

  markdown/
    mod.rs
    ast.rs
    parse.rs
    plain.rs

  layout/
    mod.rs
    width.rs
    wrap.rs
    table.rs
    code.rs

  render/
    mod.rs
    ansi.rs
    tui.rs

  highlight/
    mod.rs

  app/
    mod.rs
    state.rs
    events.rs
    ui.rs
    search.rs
    presentation.rs

examples/
  demo.md
  slides.md

tests/
  render_snapshots.rs
  cli_smoke.rs
  fixtures/
    basic.md
    inline.md
    list.md
    blockquote.md
    code.md
    table.md
    cjk.md
    slides.md
```

### 6.2 模块职责

| 模块 | 职责 |
|---|---|
| `cli.rs` | 定义 `Args`、解析 CLI 参数 |
| `error.rs` | 定义 `CrabError` 和错误转换 |
| `config.rs` | 加载配置文件和合并 CLI 参数 |
| `theme.rs` | 定义主题、颜色、样式映射 |
| `markdown::ast` | 定义 `Document`、`Block`、`Inline` 等 IR |
| `markdown::parse` | `pulldown-cmark` event stream -> `Document` |
| `markdown::plain` | 从 inline/block 提取纯文本，用于 TOC、搜索、表格宽度计算 |
| `layout::width` | 终端显示宽度计算和字符串截断 |
| `layout::wrap` | 带样式 span 的自动换行 |
| `layout::table` | 表格列宽计算和表格渲染 |
| `layout::code` | 代码块边框、截断、换行 |
| `render::ansi` | 输出 ANSI styled string 或 plain string |
| `render::tui` | 把 `RenderLine` 转成 `ratatui::text::Line` |
| `highlight` | 用 `syntect` 高亮 fenced code block |
| `app::state` | TUI 状态：滚动、搜索、TOC、模式 |
| `app::events` | 键盘事件处理 |
| `app::ui` | TUI 绘制 |
| `app::search` | 搜索索引和匹配跳转 |
| `app::presentation` | 幻灯片拆分和播放状态 |

---

## 7. 核心数据结构

### 7.1 Markdown IR

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        content: Vec<Inline>,
    },
    Paragraph {
        content: Vec<Inline>,
    },
    List {
        ordered: bool,
        start: Option<u64>,
        items: Vec<ListItem>,
    },
    BlockQuote {
        blocks: Vec<Block>,
    },
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    Table {
        alignments: Vec<TableAlignment>,
        headers: Vec<Vec<Inline>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    HorizontalRule,
    Html(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub checked: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableAlignment {
    Left,
    Center,
    Right,
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Emphasis(Vec<Inline>),
    Strong(Vec<Inline>),
    Strikethrough(Vec<Inline>),
    Code(String),
    Link {
        label: Vec<Inline>,
        url: String,
    },
    Image {
        alt: String,
        url: String,
    },
    SoftBreak,
    HardBreak,
}
```

说明：

1. `Document` 持有 owned `String`，避免生命周期复杂度把项目拖入 parser 借用细节。
2. `Block` 和 `Inline` 使用 enum，便于 pattern matching 和单元测试。
3. `Html` 只作为文本/弱化样式显示，不尝试解析 HTML。
4. 如果 `pulldown-cmark` 的 `Tag` / `TagEnd` API 与此设计不完全一致，Codex 应适配当前 API，但保持 IR 不变。

### 7.2 渲染 IR

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutDocument {
    pub lines: Vec<RenderLine>,
    pub toc: Vec<TocItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderLine {
    pub spans: Vec<RenderSpan>,
    pub source: LineSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderSpan {
    pub text: String,
    pub style: StyleKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleKind {
    Normal,
    Heading(u8),
    Emphasis,
    Strong,
    Strikethrough,
    InlineCode,
    Link,
    Image,
    QuoteMarker,
    CodeBlock,
    CodeBorder,
    TableBorder,
    TableHeader,
    HorizontalRule,
    SearchMatch,
    Dim,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineSource {
    Block,
    Heading { level: u8, title: String },
    Code,
    Table,
    Separator,
    Blank,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TocItem {
    pub level: u8,
    pub title: String,
    pub line_index: usize,
}
```

### 7.3 Layout 选项

```rust
#[derive(Debug, Clone)]
pub struct LayoutOptions {
    pub width: usize,
    pub theme_name: String,
    pub highlight_code: bool,
    pub wrap_code: bool,
    pub show_link_urls: bool,
    pub table_strategy: TableStrategy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableStrategy {
    WrapCells,
    TruncateCells,
}
```

---

## 8. Parser 设计

### 8.1 解析输入

入口函数：

```rust
pub fn parse_markdown(input: &str) -> Result<Document, CrabError>;
```

要求：

1. 使用 `pulldown_cmark::Parser::new_ext`。
2. 开启表格、脚注、删除线、任务列表等扩展选项。
3. 将 event stream 转换为自定义 `Document`。
4. 连续 text events 可以直接累积，也可以使用 `TextMergeStream` 简化。

建议选项：

```rust
let mut options = pulldown_cmark::Options::empty();
options.insert(pulldown_cmark::Options::ENABLE_TABLES);
options.insert(pulldown_cmark::Options::ENABLE_FOOTNOTES);
options.insert(pulldown_cmark::Options::ENABLE_STRIKETHROUGH);
options.insert(pulldown_cmark::Options::ENABLE_TASKLISTS);
let parser = pulldown_cmark::Parser::new_ext(input, options);
```

### 8.2 解析策略

Codex 可以选择两种实现策略之一：

#### 策略 A：上下文栈

维护一个 `Vec<ParseContext>`。

```rust
#[derive(Debug)]
enum ParseContext {
    Root { blocks: Vec<Block> },
    Paragraph { inlines: Vec<Inline> },
    Heading { level: u8, inlines: Vec<Inline> },
    Emphasis { inlines: Vec<Inline> },
    Strong { inlines: Vec<Inline> },
    Strikethrough { inlines: Vec<Inline> },
    Link { url: String, label: Vec<Inline> },
    List { ordered: bool, start: Option<u64>, items: Vec<ListItem> },
    ListItem { blocks: Vec<Block>, checked: Option<bool> },
    BlockQuote { blocks: Vec<Block> },
    CodeBlock { language: Option<String>, code: String },
    Table { /* state for head/body rows */ },
}
```

遇到 `Start(tag)` 时 push context；遇到 `End(tag)` 时 pop context，并 attach 到父 context。

#### 策略 B：直接消费 event 生成 block

对于课程项目，策略 A 更清晰，也更容易写测试。

### 8.3 解析注意点

1. `pulldown-cmark` 版本 0.13 的 `End` 事件可能使用 `TagEnd`，不要假设 `End(Tag)`。
2. fenced code block 的 language 需要从 tag 中提取，例如 `rust`、`python`。
3. task list 的 checked 状态通常来自 task list marker event，需要 attach 到当前 list item。
4. 表格解析可以先支持基本表格，复杂嵌套 inline 按 plain text 处理也可接受。
5. 图片不要真实渲染，只转换为 `Inline::Image`。

---

## 9. Layout 设计

### 9.1 入口函数

```rust
pub fn layout_document(
    doc: &Document,
    options: &LayoutOptions,
    highlighter: Option<&Highlighter>,
) -> LayoutDocument;
```

### 9.2 Block 渲染规则

#### Heading

```text
# Heading 1
```

渲染为：

```text
Heading 1
━━━━━━━━━
```

或者保留 `#`：

```text
# Heading 1
```

建议：

1. H1 使用双行：标题 + 分割线。
2. H2-H6 使用带 `#` 前缀的一行。
3. 标题上下各留一行空白，但文档开头不留前置空白。
4. 每个 heading 生成一个 `TocItem`。

#### Paragraph

1. 将 inline 转成 styled spans。
2. 按终端宽度自动换行。
3. 段落后追加空行。

#### Inline code

渲染为带背景/反色风格的 span；plain mode 用反引号包裹：

```text
`code`
```

#### Link

默认渲染为：

```text
label (url)
```

TUI 中 label 可以下划线；plain mode 保持文本可读。

#### Image

渲染为：

```text
[image: alt] url
```

#### List

无序列表：

```text
• item one
• long item wraps to the next line
  with proper indentation
```

有序列表：

```text
1. item one
2. item two
```

任务列表：

```text
☑ done
☐ todo
```

如果终端字体不支持 `☑` / `☐`，可退化为 `[x]` / `[ ]`。

#### Block quote

```text
│ quoted text
│ second line
```

#### Code block

默认渲染：

```text
┌─ rust ───────────────────────────────┐
│ fn main() {                           │
│     println!("hello");                │
│ }                                      │
└───────────────────────────────────────┘
```

规则：

1. 有 language 时显示 language；无 language 时显示 `code`。
2. `--no-highlight` 时禁用 syntect。
3. 默认截断超长代码行并加 `…`。
4. `--wrap-code` 时允许代码行换行，但换行后用 continuation indentation。

#### Table

宽终端：

```text
┌────────┬─────────────┬──────┐
│ Name   │ Description │ Done │
├────────┼─────────────┼──────┤
│ parser │ parse md    │ yes  │
└────────┴─────────────┴──────┘
```

窄终端策略：

1. 计算每列 desired width：该列所有 cell plain text display width 的最大值。
2. 计算 table total width。
3. 如果 total width <= terminal width，完整显示。
4. 如果超宽，逐步压缩最宽列，直到每列不小于 `min_col_width = 3`。
5. cell 内容按列宽 wrap 或 truncate，取决于 `TableStrategy`。
6. 如果仍然无法放下，降级成 compact rendering：

```text
Table:
  Row 1:
    Name: parser
    Description: parse md
    Done: yes
```

#### Horizontal rule

渲染为当前宽度的横线：

```text
────────────────────────────────────────
```

在 presentation mode 中，horizontal rule 不显示，只作为 slide 分隔符。

### 9.3 带样式自动换行

输入：

```rust
Vec<RenderSpan>
```

输出：

```rust
Vec<RenderLine>
```

函数签名建议：

```rust
pub fn wrap_styled_spans(
    spans: &[RenderSpan],
    width: usize,
    initial_indent: usize,
    subsequent_indent: usize,
) -> Vec<RenderLine>;
```

要求：

1. 每行显示宽度不能超过 `width`。
2. 不能因为换行丢失 style。
3. 使用 `unicode_width::UnicodeWidthStr` / `UnicodeWidthChar` 计算显示宽度。
4. 优先在空白字符处换行。
5. 对超长 token 进行硬切分。
6. 支持 CJK 文本无空格换行。
7. 缩进只影响显示宽度，不应该污染原始 span 内容；可以生成一个 indent span。

建议算法：

1. 将 spans 拆成 `StyledToken`，token 类型包括 word、space、hard_break。
2. 当前行剩余宽度不足时换行。
3. space 不作为新行开头。
4. 对超宽 word 按 char/grapheme 逐步切分。
5. 对 CJK 文本可以逐字符切分；emoji 宽度使用 `unicode-width` 估算。

---

## 10. Render 设计

### 10.1 Renderer trait

```rust
pub trait Renderer {
    type Output;

    fn render(&self, document: &LayoutDocument) -> Result<Self::Output, CrabError>;
}
```

### 10.2 ANSI renderer

```rust
pub struct AnsiRenderer {
    pub theme: Theme,
    pub plain: bool,
}
```

职责：

1. 将 `RenderLine` 拼接成字符串。
2. plain mode 不输出 ANSI escape code。
3. ANSI mode 输出颜色、粗体、斜体、下划线等样式。
4. 每行以 `\n` 结尾。

### 10.3 TUI renderer

职责：

1. 将 `RenderLine` 转换成 `ratatui::text::Line`。
2. 将 `RenderSpan` 转换成 `ratatui::text::Span`。
3. 将 `StyleKind` 映射到 `ratatui::style::Style`。
4. UI 层负责 viewport 截取和滚动。

---

## 11. TUI App 状态设计

```rust
#[derive(Debug)]
pub struct AppState {
    pub file_path: PathBuf,
    pub source: String,
    pub document: Document,
    pub layout: LayoutDocument,
    pub scroll: usize,
    pub viewport_height: usize,
    pub show_toc: bool,
    pub focus: Focus,
    pub search: SearchState,
    pub mode: AppMode,
    pub theme: Theme,
    pub options: LayoutOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Content,
    Toc,
    Search,
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppMode {
    View,
    Presentation { slide_index: usize },
}

#[derive(Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub matches: Vec<SearchMatch>,
    pub current: Option<usize>,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub line_index: usize,
    pub start: usize,
    pub end: usize,
}
```

事件处理：

```rust
pub fn handle_event(app: &mut AppState, event: crossterm::event::Event) -> Result<bool, CrabError>;
```

返回值：`true` 表示退出。

---

## 12. 搜索设计

搜索使用 layout 后的 plain lines，而不是原始 Markdown 源码。

算法：

1. 将每个 `RenderLine` 的 span text 拼接成 plain string。
2. 对 query 做大小写不敏感匹配。
3. 保存 `SearchMatch { line_index, start, end }`。
4. `n` / `N` 在 matches 中移动。
5. 跳转时设置 `scroll`，使目标行位于 viewport 中间。
6. 可选：将匹配结果重新标记为 `StyleKind::SearchMatch`。MVP 可以只跳转，不高亮；但建议实现高亮。

注意：如果处理中文/emoji，`start`/`end` 是 byte index、char index 还是 display column 需要一致。MVP 可以保存 byte range 并只在 ASCII 查询下高亮；更稳妥做法是搜索时按 `char_indices` 维护边界。

---

## 13. 主题设计

```rust
#[derive(Debug, Clone)]
pub struct Theme {
    pub normal: StyleSpec,
    pub heading: [StyleSpec; 6],
    pub emphasis: StyleSpec,
    pub strong: StyleSpec,
    pub strikethrough: StyleSpec,
    pub inline_code: StyleSpec,
    pub link: StyleSpec,
    pub quote_marker: StyleSpec,
    pub code_block: StyleSpec,
    pub code_border: StyleSpec,
    pub table_border: StyleSpec,
    pub table_header: StyleSpec,
    pub horizontal_rule: StyleSpec,
    pub search_match: StyleSpec,
    pub dim: StyleSpec,
}

#[derive(Debug, Clone)]
pub struct StyleSpec {
    pub fg: Option<ColorSpec>,
    pub bg: Option<ColorSpec>,
    pub bold: bool,
    pub italic: bool,
    pub underlined: bool,
    pub dim: bool,
    pub reversed: bool,
}
```

MVP 可先内置三套主题：

1. `dark`
2. `light`
3. `mono`

配置文件是加分项，不是第一阶段必需。

---

## 14. 错误处理

```rust
#[derive(Debug, thiserror::Error)]
pub enum CrabError {
    #[error("failed to read file {path}: {source}")]
    ReadFile {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("failed to initialize terminal: {0}")]
    Terminal(#[from] std::io::Error),

    #[error("invalid theme: {0}")]
    InvalidTheme(String),

    #[error("layout width must be greater than zero")]
    InvalidWidth,

    #[error("syntax highlighting failed: {0}")]
    Highlight(String),
}
```

`main.rs` 可以使用 `anyhow::Result<()>`，模块内部使用 `CrabError`。

---

## 15. 测试计划

### 15.1 单元测试

必须覆盖：

1. `markdown::parse`
   - heading
   - paragraph
   - inline strong/emphasis/code/link
   - list
   - task list
   - block quote
   - code block language
   - table

2. `layout::width`
   - ASCII width
   - CJK width
   - emoji width
   - truncate with ellipsis

3. `layout::wrap`
   - 普通英文段落换行
   - 中文无空格换行
   - 混合 style span 换行
   - long word hard split
   - initial/subsequent indent

4. `layout::table`
   - 宽终端完整表格
   - 窄终端压缩表格
   - 极窄终端 compact rendering

5. `app::search`
   - 大小写不敏感搜索
   - 多结果跳转
   - 无结果状态

6. `app::presentation`
   - 按 horizontal rule 拆 slides
   - 第一页/最后一页边界

### 15.2 Snapshot tests

使用 `insta` 对 plain renderer 做 snapshot。

示例：

```rust
#[test]
fn renders_basic_markdown_at_width_60() {
    let input = include_str!("fixtures/basic.md");
    let doc = parse_markdown(input).unwrap();
    let layout = layout_document(&doc, &LayoutOptions::for_test_width(60), None);
    let output = PlainRenderer.render(&layout).unwrap();
    insta::assert_snapshot!(output);
}
```

Snapshot 测试要固定：

1. width
2. theme 或 plain mode
3. 是否开启 syntax highlight
4. line ending：统一 `\n`

### 15.3 CLI smoke tests

用 `tempfile` 创建临时 Markdown 文件，运行 binary 或直接调用入口函数，验证：

1. `--plain --width 80` 能正常输出。
2. `--stdout --width 80` 能正常输出。
3. `--dump-ir` 不 panic。
4. 不存在的文件给出可读错误。

### 15.4 手动验收

手动运行：

```bash
cargo run -- examples/demo.md
cargo run -- examples/demo.md --plain --width 80
cargo run -- examples/demo.md --stdout --width 100
cargo run -- examples/slides.md --present
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

---

## 16. 实现阶段计划

### Phase 0：项目初始化

目标：建立可编译项目和基本 CLI。

任务：

1. `cargo new crabmark --bin`
2. 添加依赖。
3. 建立模块目录。
4. 实现 `cli.rs`。
5. 实现 `error.rs`。
6. `main.rs` 能读取文件并根据参数分派模式。

验收：

```bash
cargo run -- --help
cargo fmt --check
cargo test
```

### Phase 1：Markdown IR 与 Parser

目标：把 Markdown 转换成 `Document`。

任务：

1. 实现 `markdown::ast`。
2. 实现 `markdown::plain`。
3. 实现 `markdown::parse`。
4. 添加 parser unit tests。
5. 添加 `--dump-ir`。

验收：

```bash
cargo run -- examples/demo.md --dump-ir
cargo test markdown
```

### Phase 2：Layout 基础

目标：把 `Document` 转换成 `LayoutDocument`。

任务：

1. 实现 `RenderLine` / `RenderSpan` / `StyleKind`。
2. 实现 heading、paragraph、inline styles。
3. 实现 `unicode-width` 宽度计算。
4. 实现 `wrap_styled_spans`。
5. 实现 blockquote、list、horizontal rule。
6. 添加 snapshot tests。

验收：

```bash
cargo test layout
cargo test render_snapshots
```

### Phase 3：Plain / ANSI stdout renderer

目标：支持非交互输出。

任务：

1. 实现 `PlainRenderer`。
2. 实现 `AnsiRenderer`。
3. 实现 theme 到 ANSI style 的映射。
4. 接通 `--plain` 和 `--stdout`。

验收：

```bash
cargo run -- examples/demo.md --plain --width 80
cargo run -- examples/demo.md --stdout --width 80
```

### Phase 4：TUI 阅读器

目标：默认运行时进入 TUI。

任务：

1. 实现 terminal init/restore。
2. 实现 app state。
3. 实现 viewport 截取。
4. 实现滚动按键。
5. 实现帮助弹窗。
6. 实现 resize 后重新 layout。

验收：

```bash
cargo run -- examples/demo.md
```

可以滚动、退出，终端退出后状态正常恢复。

### Phase 5：TOC 与搜索

目标：增加“打动人”的交互功能。

任务：

1. layout 时生成 TOC。
2. TUI 中显示/隐藏 TOC panel。
3. TOC 选择并跳转 heading。
4. 搜索输入框。
5. `n` / `N` 跳转搜索结果。
6. 搜索结果高亮。

验收：

```bash
cargo run -- examples/demo.md --toc
```

可以打开目录、跳转标题、搜索内容。

### Phase 6：代码高亮与代码块渲染

目标：代码块看起来像真正的文档阅读器。

任务：

1. 实现 `highlight::Highlighter`。
2. 用 `syntect` 根据 language 高亮。
3. 将 syntect color 转换为 `StyleKind` 或直接转换为 `RenderSpan` 的扩展样式。
4. 实现代码块边框。
5. 支持 `--no-highlight`。
6. 支持 `--wrap-code`。

验收：

```bash
cargo run -- examples/demo.md
cargo run -- examples/demo.md --no-highlight
```

### Phase 7：表格与 presentation mode

目标：完成项目最有展示价值的部分。

任务：

1. 实现 table layout。
2. 支持窄终端压缩列宽。
3. 实现 compact fallback。
4. 实现 `--present`。
5. 按 `HorizontalRule` 拆分 slides。
6. 实现幻灯片左右切换和页码。

验收：

```bash
cargo run -- examples/demo.md --plain --width 50
cargo run -- examples/slides.md --present
```

### Phase 8：质量收尾

任务：

1. 完成 README。
2. 完成 examples。
3. 增加项目架构图。
4. 添加演示脚本。
5. `cargo fmt --check`。
6. `cargo clippy --all-targets --all-features -- -D warnings`。
7. `cargo test`。

---

## 17. 示例文档

### 17.1 `examples/demo.md`

````markdown
# CrabMark Demo

CrabMark is a **terminal Markdown renderer** written in Rust.

It supports *inline styles*, `inline code`, [links](https://www.rust-lang.org), and images:

![Ferris](ferris.png)

## Lists

- [x] Parse Markdown
- [x] Render in terminal
- [ ] Support every edge case

1. Read file
2. Parse document
3. Layout lines
4. Draw TUI

## Quote

> Markdown is easy to write, but terminal layout is not trivial.

## Code

```rust
fn main() {
    println!("hello from crabmark");
}
```

## Table

| Feature | Status | Note |
|:--|:--:|--:|
| Parser | Done | pulldown-cmark |
| Layout | Done | custom |
| TUI | WIP | ratatui |

---

## Second Section

This part can become another slide in presentation mode.
````

### 17.2 `examples/slides.md`

````markdown
# CrabMark

A terminal Markdown renderer written in Rust.

---

# Architecture

Markdown -> IR -> Layout -> RenderLine -> Terminal

---

# Rust Highlights

- Enums for document structure
- Traits for rendering backends
- Snapshot tests for layout
- TUI event loop

---

# Demo

```bash
crabmark README.md --present
```
````

---

## 18. README 要求

README 必须包含：

1. 项目简介。
2. 功能列表。
3. 截图或终端 ASCII 示例。
4. 安装方式。
5. 使用方式。
6. 键盘快捷键。
7. 架构说明。
8. 测试方式。
9. 当前限制。
10. 课程项目亮点。

README 的“课程项目亮点”可以写：

```text
Unlike simple Markdown-to-HTML tools, CrabMark implements a terminal-oriented
rendering pipeline. It parses Markdown into a custom IR, performs width-aware
layout using Unicode display width, and renders the result through both ANSI
and Ratatui backends. The project demonstrates Rust enums, traits, error
handling, snapshot testing, and terminal event handling.
```

---

## 19. 评分展示重点

答辩时建议展示这几个点：

1. `crabmark examples/demo.md`：进入 TUI。
2. 按 `t`：显示目录。
3. 按 `/` 搜索 `Rust`。
4. 展示代码高亮。
5. 展示表格在宽/窄终端下的变化。
6. `crabmark examples/slides.md --present`：用自己的工具播放项目介绍。
7. 打开代码结构，展示 `Document -> LayoutDocument -> Renderer` 的分层。
8. 展示 snapshot tests。

---

## 20. Codex 实现约束

Codex 在实现时必须遵守：

1. 不要直接调用现成终端 Markdown 渲染库来代替核心 renderer。
2. 可以使用 `pulldown-cmark` 作为 parser。
3. 必须保留自定义 `Document` IR 和 `LayoutDocument` IR。
4. 每个 phase 完成后运行：

```bash
cargo fmt
cargo test
```

5. 最终必须运行：

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

6. 如果某个高级功能无法一次完成，优先保证：

```text
parser -> layout -> plain/ANSI renderer -> TUI scroll -> search -> TOC -> presentation mode
```

7. 代码必须模块化，避免把主要逻辑写在 `main.rs`。
8. 对用户可见错误必须清晰，例如文件不存在、宽度非法、主题名非法。
9. 测试应使用固定 width，避免终端环境导致 snapshot 不稳定。
10. README 必须可作为课程项目报告的基础。

---

## 21. 可直接交给 Codex 的总任务

将下面这段复制给 Codex：

```text
You are implementing a Rust course project named `crabmark`.

Build a terminal Markdown renderer and TUI viewer in Rust. Do not use an existing terminal Markdown rendering crate to implement the core rendering. You may use `pulldown-cmark` for Markdown parsing, but you must implement the custom document IR, layout engine, and renderers yourself.

Project requirements:

1. Create a Rust binary crate named `crabmark`, edition 2021.
2. Add dependencies:
   - anyhow = "1"
   - thiserror = "2"
   - clap = { version = "4.6", features = ["derive"] }
   - pulldown-cmark = "0.13"
   - ratatui = "0.30"
   - crossterm = "0.29"
   - syntect = "5.3"
   - unicode-width = "0.2"
   - serde = { version = "1", features = ["derive"] }
   - toml = "0.9"
   - dev-dependencies: insta, pretty_assertions, tempfile

3. Implement this module structure:
   src/main.rs
   src/cli.rs
   src/error.rs
   src/config.rs
   src/theme.rs
   src/markdown/{mod.rs,ast.rs,parse.rs,plain.rs}
   src/layout/{mod.rs,width.rs,wrap.rs,table.rs,code.rs}
   src/render/{mod.rs,ansi.rs,tui.rs}
   src/highlight/mod.rs
   src/app/{mod.rs,state.rs,events.rs,ui.rs,search.rs,presentation.rs}

4. Implement CLI:
   crabmark <FILE> [--stdout] [--plain] [--present] [--width <WIDTH>] [--theme <dark|light|mono>] [--no-highlight] [--wrap-code] [--toc] [--dump-ir]

5. Implement custom Markdown IR:
   Document, Block, Inline, ListItem, TableAlignment.
   Support headings, paragraphs, emphasis, strong, strikethrough, inline code, links, images, unordered/ordered/task lists, blockquotes, code blocks, tables, horizontal rules, raw HTML fallback.

6. Implement parser with pulldown-cmark:
   use Parser::new_ext and enable tables, footnotes, strikethrough, and task lists. Convert event stream to the custom IR. Adapt to the current pulldown-cmark API, including Tag/TagEnd differences if necessary.

7. Implement layout:
   Convert Document into LayoutDocument containing Vec<RenderLine> and Vec<TocItem>. Implement width-aware wrapping using unicode-width. Preserve inline styles across line breaks. Support CJK text and long word hard wrapping. Implement layout for headings, paragraphs, lists, blockquotes, code blocks, tables, horizontal rules, links and images.

8. Implement renderers:
   - Plain renderer: no ANSI, deterministic output for tests.
   - ANSI renderer: styled terminal output.
   - TUI renderer: convert RenderLine into ratatui lines/spans.

9. Implement TUI app:
   Default command `crabmark README.md` opens interactive TUI. Support q/Esc exit, j/k and arrow scrolling, PageUp/PageDown, g/G, / search, n/N next/previous match, t toggle TOC panel, Tab focus switch, r reload file, ? help popup.

10. Implement presentation mode:
    `crabmark slides.md --present` splits slides by horizontal rules and lets the user navigate with Left/Right/Space/q. Show slide number.

11. Implement code highlighting using syntect. Respect `--no-highlight`. Fallback to plain code style if language is unknown.

12. Implement tests:
    - parser unit tests
    - width/wrap tests, including CJK cases
    - table layout tests
    - search tests
    - presentation splitting tests
    - snapshot tests for plain rendering at fixed widths
    - CLI smoke tests

13. Add examples/demo.md and examples/slides.md.

14. Add a README explaining purpose, usage, keyboard shortcuts, architecture, testing, limitations, and course-project highlights.

15. Keep code modular. Do not put core logic in main.rs. Run and fix:
    cargo fmt --check
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test

Implement in phases. Start with compiling scaffolding, then parser, layout, plain/ANSI renderer, TUI, search/TOC, syntax highlighting, tables, presentation mode, tests, and README. After each phase, run cargo fmt and cargo test.
```

---

## 22. 最低可交付标准

如果时间不足，最低必须交付：

1. `crabmark README.md --plain --width 80` 可以稳定输出。
2. 默认 TUI 可以滚动阅读。
3. 支持标题、段落、粗体、斜体、行内代码、代码块、列表、引用块、分割线。
4. 支持搜索。
5. 支持目录跳转。
6. 有至少 10 个测试。
7. 有 README 和 demo.md。

## 23. 理想完成标准

理想情况下，最终交付：

1. 全部 MVP 功能完成。
2. 表格在窄终端下仍可读。
3. Rust 代码块有语法高亮。
4. Presentation mode 可用于答辩。
5. `cargo fmt --check`、`cargo clippy`、`cargo test` 全部通过。
6. README 可以直接作为课程项目说明。

