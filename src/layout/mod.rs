pub mod code;
pub mod table;
pub mod width;
pub mod wrap;

use crate::{
    highlight::Highlighter,
    markdown::{
        ast::{Block, Document, Inline, ListItem, TableAlignment},
        plain,
    },
};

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

impl RenderLine {
    pub fn plain_text(&self) -> String {
        self.spans.iter().map(|span| span.text.as_str()).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderSpan {
    pub text: String,
    pub style: StyleKind,
    pub link_url: Option<String>,
    pub image: Option<RenderImage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderImage {
    pub alt: String,
    pub url: String,
}

impl RenderSpan {
    pub fn new(text: impl Into<String>, style: StyleKind) -> Self {
        Self {
            text: text.into(),
            style,
            link_url: None,
            image: None,
        }
    }

    pub fn with_text(&self, text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: self.style,
            link_url: self.link_url.clone(),
            image: self.image.clone(),
        }
    }

    pub fn with_style(mut self, style: StyleKind) -> Self {
        self.style = style;
        self
    }

    pub fn with_link_url(mut self, url: impl Into<String>) -> Self {
        self.link_url = Some(url.into());
        self
    }

    pub fn with_image(mut self, image: RenderImage) -> Self {
        self.image = Some(image);
        self
    }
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
    Syntax(u8, u8, u8),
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

#[derive(Debug, Clone)]
pub struct LayoutOptions {
    pub width: usize,
    pub theme_name: String,
    pub highlight_code: bool,
    pub wrap_code: bool,
    pub show_link_urls: bool,
    pub table_strategy: TableStrategy,
}

impl LayoutOptions {
    pub fn for_test_width(width: usize) -> Self {
        Self {
            width,
            theme_name: "mono".to_string(),
            highlight_code: false,
            wrap_code: true,
            show_link_urls: true,
            table_strategy: TableStrategy::WrapCells,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableStrategy {
    WrapCells,
    TruncateCells,
}

pub fn layout_document(
    doc: &Document,
    options: &LayoutOptions,
    highlighter: Option<&Highlighter>,
) -> LayoutDocument {
    let mut builder = LayoutBuilder {
        options,
        highlighter,
        lines: Vec::new(),
        toc: Vec::new(),
    };
    for block in &doc.blocks {
        builder.block(block);
    }
    while matches!(
        builder.lines.last().map(|line| &line.source),
        Some(LineSource::Blank)
    ) {
        builder.lines.pop();
    }
    LayoutDocument {
        lines: builder.lines,
        toc: builder.toc,
    }
}

struct LayoutBuilder<'a> {
    options: &'a LayoutOptions,
    highlighter: Option<&'a Highlighter>,
    lines: Vec<RenderLine>,
    toc: Vec<TocItem>,
}

impl LayoutBuilder<'_> {
    fn block(&mut self, block: &Block) {
        match block {
            Block::Heading { level, content } => self.heading(*level, content),
            Block::Paragraph { content } => {
                self.wrap_inlines(content, 0, 0, LineSource::Block);
                self.blank();
            }
            Block::List {
                ordered,
                start,
                items,
            } => self.list(*ordered, *start, items),
            Block::BlockQuote { blocks } => self.blockquote(blocks),
            Block::CodeBlock { language, code } => self.code(language.as_deref(), code),
            Block::Table {
                alignments,
                headers,
                rows,
            } => {
                self.lines.extend(table::layout_table(
                    alignments,
                    headers,
                    rows,
                    self.options.width,
                    self.options.table_strategy,
                ));
                self.blank();
            }
            Block::HorizontalRule => {
                self.lines.push(RenderLine {
                    spans: vec![RenderSpan::new(
                        width::repeat_to_width("─", self.options.width),
                        StyleKind::HorizontalRule,
                    )],
                    source: LineSource::Separator,
                });
                self.blank();
            }
            Block::Html(html) => {
                self.wrap_text(html, StyleKind::Dim, 0, 0, LineSource::Block);
                self.blank();
            }
        }
    }

    fn heading(&mut self, level: u8, content: &[Inline]) {
        if !self.lines.is_empty()
            && !matches!(
                self.lines.last().map(|line| &line.source),
                Some(LineSource::Blank)
            )
        {
            self.blank();
        }
        let title = plain::inlines_text(content);
        let line_index = self.lines.len();
        self.toc.push(TocItem {
            level,
            title: title.clone(),
            line_index,
        });
        if level == 1 {
            let spans = inline_spans(
                content,
                StyleKind::Heading(level),
                self.options.show_link_urls,
            );
            self.lines.extend(wrap::wrap_styled_spans(
                &spans,
                self.options.width,
                0,
                0,
                LineSource::Heading {
                    level,
                    title: title.clone(),
                },
            ));
            self.lines.push(RenderLine {
                spans: vec![RenderSpan::new(
                    width::repeat_to_width(
                        "━",
                        width::display_width(&title).min(self.options.width),
                    ),
                    StyleKind::Heading(level),
                )],
                source: LineSource::Separator,
            });
        } else if level == 2 {
            let spans = inline_spans(
                content,
                StyleKind::Heading(level),
                self.options.show_link_urls,
            );
            self.lines.extend(wrap::wrap_styled_spans(
                &spans,
                self.options.width,
                0,
                0,
                LineSource::Heading {
                    level,
                    title: title.clone(),
                },
            ));
            self.lines.push(RenderLine {
                spans: vec![RenderSpan::new(
                    width::repeat_to_width(
                        "─",
                        width::display_width(&title).min(self.options.width),
                    ),
                    StyleKind::Heading(level),
                )],
                source: LineSource::Separator,
            });
        } else {
            let prefix = "› ".to_string();
            let indent = width::display_width(&prefix);
            let mut spans = vec![RenderSpan::new(prefix, StyleKind::Heading(level))];
            spans.extend(inline_spans(
                content,
                StyleKind::Heading(level),
                self.options.show_link_urls,
            ));
            self.lines.extend(wrap::wrap_styled_spans(
                &spans,
                self.options.width,
                0,
                indent,
                LineSource::Heading { level, title },
            ));
        }
        self.blank();
    }

    fn list(&mut self, ordered: bool, start: Option<u64>, items: &[ListItem]) {
        for (index, item) in items.iter().enumerate() {
            let marker = match item.checked {
                Some(true) => "[x] ".to_string(),
                Some(false) => "[ ] ".to_string(),
                None if ordered => format!("{}. ", start.unwrap_or(1) + index as u64),
                None => "- ".to_string(),
            };
            let indent = width::display_width(&marker);
            if item.blocks.is_empty() {
                self.lines.push(RenderLine {
                    spans: vec![RenderSpan::new(marker, StyleKind::Normal)],
                    source: LineSource::Block,
                });
                continue;
            }
            for (block_index, block) in item.blocks.iter().enumerate() {
                match block {
                    Block::Paragraph { content } => {
                        let mut spans = if block_index == 0 {
                            vec![RenderSpan::new(marker.clone(), StyleKind::Normal)]
                        } else {
                            vec![RenderSpan::new(" ".repeat(indent), StyleKind::Normal)]
                        };
                        spans.extend(inline_spans(
                            content,
                            StyleKind::Normal,
                            self.options.show_link_urls,
                        ));
                        self.lines.extend(wrap::wrap_styled_spans(
                            &spans,
                            self.options.width,
                            0,
                            indent,
                            LineSource::Block,
                        ));
                    }
                    other => self.block(other),
                }
            }
        }
        self.blank();
    }

    fn blockquote(&mut self, blocks: &[Block]) {
        let nested = layout_document(
            &Document {
                blocks: blocks.to_vec(),
            },
            &LayoutOptions {
                width: self.options.width.saturating_sub(2).max(1),
                ..self.options.clone()
            },
            self.highlighter,
        );
        for line in nested.lines {
            let mut spans = vec![RenderSpan::new("│ ", StyleKind::QuoteMarker)];
            spans.extend(line.spans);
            self.lines.push(RenderLine {
                spans,
                source: LineSource::Block,
            });
        }
        self.blank();
    }

    fn code(&mut self, language: Option<&str>, code: &str) {
        self.lines.extend(code::layout_code_block(
            language,
            code,
            self.options.width,
            self.options.wrap_code,
            self.options
                .highlight_code
                .then_some(())
                .and(self.highlighter),
        ));
        self.blank();
    }

    fn wrap_inlines(
        &mut self,
        content: &[Inline],
        initial_indent: usize,
        subsequent_indent: usize,
        source: LineSource,
    ) {
        let spans = inline_spans(content, StyleKind::Normal, self.options.show_link_urls);
        self.lines.extend(wrap::wrap_styled_spans(
            &spans,
            self.options.width,
            initial_indent,
            subsequent_indent,
            source,
        ));
    }

    fn wrap_text(
        &mut self,
        text: &str,
        style: StyleKind,
        initial_indent: usize,
        subsequent_indent: usize,
        source: LineSource,
    ) {
        self.lines.extend(wrap::wrap_styled_spans(
            &[RenderSpan::new(text, style)],
            self.options.width,
            initial_indent,
            subsequent_indent,
            source,
        ));
    }

    fn blank(&mut self) {
        if !matches!(
            self.lines.last().map(|line| &line.source),
            Some(LineSource::Blank)
        ) {
            self.lines.push(RenderLine {
                spans: Vec::new(),
                source: LineSource::Blank,
            });
        }
    }
}

pub fn inline_spans(
    inlines: &[Inline],
    inherited: StyleKind,
    show_link_urls: bool,
) -> Vec<RenderSpan> {
    let mut spans = Vec::new();
    for inline in inlines {
        match inline {
            Inline::Text(text) => spans.push(RenderSpan::new(text, inherited)),
            Inline::Emphasis(children) => {
                spans.extend(inline_spans(children, StyleKind::Emphasis, show_link_urls))
            }
            Inline::Strong(children) => {
                spans.extend(inline_spans(children, StyleKind::Strong, show_link_urls))
            }
            Inline::Strikethrough(children) => {
                spans.extend(inline_spans(
                    children,
                    StyleKind::Strikethrough,
                    show_link_urls,
                ));
            }
            Inline::Code(code) => {
                spans.push(RenderSpan::new(format!("`{code}`"), StyleKind::InlineCode))
            }
            Inline::Link { label, url } => {
                let mut label_spans = inline_spans(label, StyleKind::Link, show_link_urls);
                for span in &mut label_spans {
                    span.link_url = Some(url.clone());
                }
                spans.extend(label_spans);
                if show_link_urls && !url.is_empty() {
                    spans.push(
                        RenderSpan::new(format!(" ({url})"), StyleKind::Dim).with_link_url(url),
                    );
                }
            }
            Inline::Image { alt, url } => {
                let suffix = if url.is_empty() {
                    String::new()
                } else {
                    format!(" {url}")
                };
                spans.push(
                    RenderSpan::new(format!("[image: {alt}]{suffix}"), StyleKind::Image)
                        .with_image(RenderImage {
                            alt: alt.clone(),
                            url: url.clone(),
                        }),
                );
            }
            Inline::SoftBreak => spans.push(RenderSpan::new(" ", inherited)),
            Inline::HardBreak => spans.push(RenderSpan::new("\n", inherited)),
        }
    }
    spans
}

pub fn align_text(text: &str, alignment: TableAlignment, width: usize) -> String {
    let text_width = width::display_width(text);
    if text_width >= width {
        return text.to_string();
    }
    let pad = width - text_width;
    match alignment {
        TableAlignment::Right => format!("{}{}", " ".repeat(pad), text),
        TableAlignment::Center => {
            let left = pad / 2;
            let right = pad - left;
            format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
        }
        TableAlignment::Left | TableAlignment::None => format!("{}{}", text, " ".repeat(pad)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::parse::parse_markdown;

    #[test]
    fn headings_wrap_to_layout_width() {
        let doc = parse_markdown(
            "## This heading is deliberately long enough to wrap across several terminal rows",
        )
        .unwrap();
        let layout = layout_document(&doc, &LayoutOptions::for_test_width(24), None);
        assert!(layout
            .lines
            .iter()
            .all(|line| width::display_width(&line.plain_text()) <= 24));
        assert!(layout.lines.len() > 1);
    }

    #[test]
    fn second_level_heading_renders_without_markdown_prefix() {
        let doc = parse_markdown("## Items").unwrap();
        let layout = layout_document(&doc, &LayoutOptions::for_test_width(30), None);
        let rendered = layout
            .lines
            .iter()
            .map(RenderLine::plain_text)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(rendered.contains("Items"));
        assert!(!rendered.contains("## Items"));
        assert!(rendered.contains("─────"));
    }

    #[test]
    fn link_spans_carry_click_metadata() {
        let doc = parse_markdown("[Rust](https://www.rust-lang.org)").unwrap();
        let layout = layout_document(&doc, &LayoutOptions::for_test_width(40), None);
        assert!(layout
            .lines
            .iter()
            .flat_map(|line| &line.spans)
            .any(|span| {
                span.text.contains("Rust")
                    && span.link_url.as_deref() == Some("https://www.rust-lang.org")
            }));
    }

    #[test]
    fn image_spans_carry_terminal_image_metadata() {
        let doc = parse_markdown("![Ferris](ferris.png)").unwrap();
        let layout = layout_document(&doc, &LayoutOptions::for_test_width(40), None);
        let image = layout
            .lines
            .iter()
            .flat_map(|line| &line.spans)
            .find_map(|span| span.image.as_ref())
            .unwrap();
        assert_eq!(image.alt, "Ferris");
        assert_eq!(image.url, "ferris.png");
    }

    #[test]
    fn wrapped_image_fallback_keeps_single_image_metadata() {
        let doc = parse_markdown("![A very long alt text](a/very/long/path/image.png)").unwrap();
        let layout = layout_document(&doc, &LayoutOptions::for_test_width(12), None);
        let image_span_count = layout
            .lines
            .iter()
            .flat_map(|line| &line.spans)
            .filter(|span| span.image.is_some())
            .count();
        assert_eq!(image_span_count, 1);
    }
}
