use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::error::CrabError;

use super::ast::{Block, Document, Inline, ListItem, TableAlignment};

#[derive(Debug)]
enum Context {
    Root {
        blocks: Vec<Block>,
    },
    Paragraph {
        inlines: Vec<Inline>,
    },
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Emphasis {
        inlines: Vec<Inline>,
    },
    Strong {
        inlines: Vec<Inline>,
    },
    Strikethrough {
        inlines: Vec<Inline>,
    },
    Link {
        url: String,
        label: Vec<Inline>,
    },
    Image {
        url: String,
        alt: Vec<Inline>,
    },
    List {
        ordered: bool,
        start: Option<u64>,
        items: Vec<ListItem>,
    },
    ListItem {
        checked: Option<bool>,
        blocks: Vec<Block>,
        inlines: Vec<Inline>,
    },
    BlockQuote {
        blocks: Vec<Block>,
    },
    FootnoteDefinition {
        name: String,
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
    TableHead {
        rows: Vec<Vec<Vec<Inline>>>,
    },
    TableRow {
        cells: Vec<Vec<Inline>>,
    },
    TableCell {
        inlines: Vec<Inline>,
    },
}

pub fn parse_markdown(input: &str) -> Result<Document, CrabError> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(input, options);
    let mut stack = vec![Context::Root { blocks: Vec::new() }];

    for event in parser {
        match event {
            Event::Start(tag) => start_tag(&mut stack, tag),
            Event::End(tag) => end_tag(&mut stack, tag)?,
            Event::Text(text) => push_text(&mut stack, text.into_string()),
            Event::Code(code) => push_inline(&mut stack, Inline::Code(code.into_string())),
            Event::Html(html) | Event::InlineHtml(html) => {
                push_html(&mut stack, html.into_string())
            }
            Event::SoftBreak => push_inline(&mut stack, Inline::SoftBreak),
            Event::HardBreak => push_inline(&mut stack, Inline::HardBreak),
            Event::Rule => attach_block(&mut stack, Block::HorizontalRule),
            Event::TaskListMarker(checked) => set_task_marker(&mut stack, checked),
            Event::FootnoteReference(name) => {
                push_inline(&mut stack, Inline::Text(format!("[^{name}]")))
            }
            Event::InlineMath(math) | Event::DisplayMath(math) => {
                push_inline(&mut stack, Inline::Code(math.into_string()));
            }
        }
    }

    match stack.pop() {
        Some(Context::Root { blocks }) if stack.is_empty() => Ok(Document { blocks }),
        other => Err(CrabError::Parse(format!(
            "unbalanced markdown context: {other:?}"
        ))),
    }
}

fn start_tag(stack: &mut Vec<Context>, tag: Tag<'_>) {
    match tag {
        Tag::Paragraph => stack.push(Context::Paragraph {
            inlines: Vec::new(),
        }),
        Tag::Heading { level, .. } => stack.push(Context::Heading {
            level: heading_level(level),
            inlines: Vec::new(),
        }),
        Tag::BlockQuote(_) => stack.push(Context::BlockQuote { blocks: Vec::new() }),
        Tag::CodeBlock(kind) => stack.push(Context::CodeBlock {
            language: code_language(kind),
            code: String::new(),
        }),
        Tag::List(start) => stack.push(Context::List {
            ordered: start.is_some(),
            start,
            items: Vec::new(),
        }),
        Tag::Item => stack.push(Context::ListItem {
            checked: None,
            blocks: Vec::new(),
            inlines: Vec::new(),
        }),
        Tag::Emphasis => stack.push(Context::Emphasis {
            inlines: Vec::new(),
        }),
        Tag::Strong => stack.push(Context::Strong {
            inlines: Vec::new(),
        }),
        Tag::Strikethrough => stack.push(Context::Strikethrough {
            inlines: Vec::new(),
        }),
        Tag::Link { dest_url, .. } => stack.push(Context::Link {
            url: dest_url.into_string(),
            label: Vec::new(),
        }),
        Tag::Image { dest_url, .. } => stack.push(Context::Image {
            url: dest_url.into_string(),
            alt: Vec::new(),
        }),
        Tag::Table(alignments) => stack.push(Context::Table {
            alignments: alignments.into_iter().map(table_alignment).collect(),
            headers: Vec::new(),
            rows: Vec::new(),
        }),
        Tag::TableHead => stack.push(Context::TableHead { rows: Vec::new() }),
        Tag::TableRow => stack.push(Context::TableRow { cells: Vec::new() }),
        Tag::TableCell => stack.push(Context::TableCell {
            inlines: Vec::new(),
        }),
        Tag::HtmlBlock
        | Tag::DefinitionList
        | Tag::DefinitionListTitle
        | Tag::DefinitionListDefinition
        | Tag::Superscript
        | Tag::Subscript => {}
        Tag::FootnoteDefinition(name) => stack.push(Context::FootnoteDefinition {
            name: name.into_string(),
            blocks: Vec::new(),
        }),
        Tag::MetadataBlock(_) => {}
    }
}

fn end_tag(stack: &mut Vec<Context>, tag: TagEnd) -> Result<(), CrabError> {
    match tag {
        TagEnd::Paragraph => {
            let Context::Paragraph { inlines } = pop(stack)? else {
                return mismatch("paragraph");
            };
            attach_block(stack, Block::Paragraph { content: inlines });
        }
        TagEnd::Heading(_) => {
            let Context::Heading { level, inlines } = pop(stack)? else {
                return mismatch("heading");
            };
            attach_block(
                stack,
                Block::Heading {
                    level,
                    content: inlines,
                },
            );
        }
        TagEnd::BlockQuote(_) => {
            let Context::BlockQuote { blocks } = pop(stack)? else {
                return mismatch("blockquote");
            };
            attach_block(stack, Block::BlockQuote { blocks });
        }
        TagEnd::CodeBlock => {
            let Context::CodeBlock { language, code } = pop(stack)? else {
                return mismatch("code block");
            };
            attach_block(stack, Block::CodeBlock { language, code });
        }
        TagEnd::List(_) => {
            let Context::List {
                ordered,
                start,
                items,
            } = pop(stack)?
            else {
                return mismatch("list");
            };
            attach_block(
                stack,
                Block::List {
                    ordered,
                    start,
                    items,
                },
            );
        }
        TagEnd::Item => {
            let Context::ListItem {
                checked,
                mut blocks,
                inlines,
            } = pop(stack)?
            else {
                return mismatch("list item");
            };
            if !inlines.is_empty() {
                blocks.insert(0, Block::Paragraph { content: inlines });
            }
            if let Some(Context::List { items, .. }) = stack.last_mut() {
                items.push(ListItem { checked, blocks });
            }
        }
        TagEnd::Emphasis => {
            let Context::Emphasis { inlines } = pop(stack)? else {
                return mismatch("emphasis");
            };
            push_inline(stack, Inline::Emphasis(inlines));
        }
        TagEnd::Strong => {
            let Context::Strong { inlines } = pop(stack)? else {
                return mismatch("strong");
            };
            push_inline(stack, Inline::Strong(inlines));
        }
        TagEnd::Strikethrough => {
            let Context::Strikethrough { inlines } = pop(stack)? else {
                return mismatch("strikethrough");
            };
            push_inline(stack, Inline::Strikethrough(inlines));
        }
        TagEnd::Link => {
            let Context::Link { url, label } = pop(stack)? else {
                return mismatch("link");
            };
            push_inline(stack, Inline::Link { label, url });
        }
        TagEnd::Image => {
            let Context::Image { url, alt } = pop(stack)? else {
                return mismatch("image");
            };
            push_inline(
                stack,
                Inline::Image {
                    alt: super::plain::inlines_text(&alt),
                    url,
                },
            );
        }
        TagEnd::Table => {
            let Context::Table {
                alignments,
                headers,
                rows,
            } = pop(stack)?
            else {
                return mismatch("table");
            };
            attach_block(
                stack,
                Block::Table {
                    alignments,
                    headers,
                    rows,
                },
            );
        }
        TagEnd::TableHead => {
            let Context::TableHead { mut rows } = pop(stack)? else {
                return mismatch("table head");
            };
            if let Some(Context::Table { headers, .. }) = stack.last_mut() {
                *headers = rows.pop().unwrap_or_default();
            }
        }
        TagEnd::TableRow => {
            let Context::TableRow { cells } = pop(stack)? else {
                return mismatch("table row");
            };
            match stack.last_mut() {
                Some(Context::TableHead { rows }) => rows.push(cells),
                Some(Context::Table { rows, .. }) => rows.push(cells),
                _ => {}
            }
        }
        TagEnd::TableCell => {
            let Context::TableCell { inlines } = pop(stack)? else {
                return mismatch("table cell");
            };
            match stack.last_mut() {
                Some(Context::TableRow { cells }) => cells.push(inlines),
                Some(Context::TableHead { rows }) => {
                    if rows.is_empty() {
                        rows.push(Vec::new());
                    }
                    if let Some(cells) = rows.last_mut() {
                        cells.push(inlines);
                    }
                }
                _ => {}
            }
        }
        TagEnd::FootnoteDefinition => {
            let Context::FootnoteDefinition { name, blocks } = pop(stack)? else {
                return mismatch("footnote definition");
            };
            let text = blocks
                .iter()
                .map(super::plain::block_text)
                .collect::<Vec<_>>()
                .join(" ");
            attach_block(stack, Block::Html(format!("[^{name}]: {text}")));
        }
        TagEnd::HtmlBlock
        | TagEnd::DefinitionList
        | TagEnd::DefinitionListTitle
        | TagEnd::DefinitionListDefinition
        | TagEnd::MetadataBlock(_)
        | TagEnd::Superscript
        | TagEnd::Subscript => {}
    }
    Ok(())
}

fn push_text(stack: &mut [Context], text: String) {
    if let Some(Context::CodeBlock { code, .. }) = stack.last_mut() {
        code.push_str(&text);
    } else {
        push_inline(stack, Inline::Text(text));
    }
}

fn push_html(stack: &mut [Context], html: String) {
    if accepts_inline(stack.last()) {
        push_inline(stack, Inline::Text(html));
    } else {
        attach_block(stack, Block::Html(html));
    }
}

fn push_inline(stack: &mut [Context], inline: Inline) {
    match stack.last_mut() {
        Some(Context::Paragraph { inlines })
        | Some(Context::Heading { inlines, .. })
        | Some(Context::ListItem { inlines, .. })
        | Some(Context::Emphasis { inlines })
        | Some(Context::Strong { inlines })
        | Some(Context::Strikethrough { inlines })
        | Some(Context::TableCell { inlines }) => inlines.push(inline),
        Some(Context::Link { label, .. }) => label.push(inline),
        Some(Context::Image { alt, .. }) => alt.push(inline),
        _ => {}
    }
}

fn attach_block(stack: &mut [Context], block: Block) {
    match stack.last_mut() {
        Some(Context::Root { blocks })
        | Some(Context::ListItem { blocks, .. })
        | Some(Context::BlockQuote { blocks })
        | Some(Context::FootnoteDefinition { blocks, .. }) => blocks.push(block),
        _ => {}
    }
}

fn set_task_marker(stack: &mut [Context], checked: bool) {
    if let Some(Context::ListItem {
        checked: marker, ..
    }) = stack.last_mut()
    {
        *marker = Some(checked);
    }
}

fn accepts_inline(context: Option<&Context>) -> bool {
    matches!(
        context,
        Some(
            Context::Paragraph { .. }
                | Context::Heading { .. }
                | Context::Emphasis { .. }
                | Context::Strong { .. }
                | Context::Strikethrough { .. }
                | Context::Link { .. }
                | Context::Image { .. }
                | Context::TableCell { .. }
        )
    )
}

fn pop(stack: &mut Vec<Context>) -> Result<Context, CrabError> {
    stack
        .pop()
        .ok_or_else(|| CrabError::Parse("empty parser stack".to_string()))
}

fn mismatch<T>(expected: &str) -> Result<T, CrabError> {
    Err(CrabError::Parse(format!(
        "mismatched markdown end tag for {expected}"
    )))
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn code_language(kind: CodeBlockKind<'_>) -> Option<String> {
    match kind {
        CodeBlockKind::Fenced(info) => info
            .split_whitespace()
            .next()
            .map(str::to_string)
            .filter(|s| !s.is_empty()),
        CodeBlockKind::Indented => None,
    }
}

fn table_alignment(alignment: Alignment) -> TableAlignment {
    match alignment {
        Alignment::None => TableAlignment::None,
        Alignment::Left => TableAlignment::Left,
        Alignment::Center => TableAlignment::Center,
        Alignment::Right => TableAlignment::Right,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::plain::inlines_text;

    #[test]
    fn parses_heading_and_inline_styles() {
        let doc = parse_markdown("# Hello **Rust** and `code`").unwrap();
        assert!(matches!(
            doc.blocks.first(),
            Some(Block::Heading { level: 1, .. })
        ));
        let Block::Heading { content, .. } = &doc.blocks[0] else {
            panic!("expected heading")
        };
        assert_eq!(inlines_text(content), "Hello Rust and code");
    }

    #[test]
    fn parses_task_list() {
        let doc = parse_markdown("- [x] done\n- [ ] todo").unwrap();
        let Block::List { items, .. } = &doc.blocks[0] else {
            panic!("expected list")
        };
        assert_eq!(items[0].checked, Some(true));
        assert_eq!(items[1].checked, Some(false));
    }

    #[test]
    fn parses_table() {
        let doc = parse_markdown("| A | B |\n|:-|--:|\n| one | two |").unwrap();
        let Block::Table {
            alignments,
            headers,
            rows,
        } = &doc.blocks[0]
        else {
            panic!("expected table")
        };
        assert_eq!(alignments, &[TableAlignment::Left, TableAlignment::Right]);
        assert_eq!(headers.len(), 2);
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn parses_footnote_definition_as_fallback_block() {
        let doc = parse_markdown("Body[^a]\n\n[^a]: Footnote text").unwrap();
        assert_eq!(doc.blocks.len(), 2);
        assert!(matches!(doc.blocks[1], Block::Html(_)));
        assert!(super::super::plain::block_text(&doc.blocks[1]).contains("Footnote text"));
    }
}
