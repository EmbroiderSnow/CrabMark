use super::ast::{Block, Document, Inline, ListItem};

pub fn document_text(doc: &Document) -> String {
    doc.blocks
        .iter()
        .map(block_text)
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn block_text(block: &Block) -> String {
    match block {
        Block::Heading { content, .. } | Block::Paragraph { content } => inlines_text(content),
        Block::List { items, .. } => items
            .iter()
            .map(list_item_text)
            .collect::<Vec<_>>()
            .join("\n"),
        Block::BlockQuote { blocks } => {
            blocks.iter().map(block_text).collect::<Vec<_>>().join("\n")
        }
        Block::CodeBlock { code, .. } => code.clone(),
        Block::Table { headers, rows, .. } => {
            let mut parts = Vec::new();
            parts.extend(headers.iter().map(|cell| inlines_text(cell)));
            for row in rows {
                parts.extend(row.iter().map(|cell| inlines_text(cell)));
            }
            parts.join(" ")
        }
        Block::HorizontalRule => String::new(),
        Block::Html(html) => html.clone(),
    }
}

pub fn list_item_text(item: &ListItem) -> String {
    item.blocks
        .iter()
        .map(block_text)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn inlines_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(text) | Inline::Code(text) => out.push_str(text),
            Inline::Emphasis(children)
            | Inline::Strong(children)
            | Inline::Strikethrough(children) => {
                out.push_str(&inlines_text(children));
            }
            Inline::Link { label, url } => {
                out.push_str(&inlines_text(label));
                if !url.is_empty() {
                    out.push_str(" (");
                    out.push_str(url);
                    out.push(')');
                }
            }
            Inline::Image { alt, url } => {
                out.push_str("[image: ");
                out.push_str(alt);
                out.push(']');
                if !url.is_empty() {
                    out.push(' ');
                    out.push_str(url);
                }
            }
            Inline::SoftBreak | Inline::HardBreak => out.push('\n'),
        }
    }
    out
}
