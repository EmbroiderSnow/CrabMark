use crate::highlight::Highlighter;

use super::{width, wrap, LineSource, RenderLine, RenderSpan, StyleKind};

pub fn layout_code_block(
    language: Option<&str>,
    code: &str,
    width: usize,
    wrap_code: bool,
    highlighter: Option<&Highlighter>,
) -> Vec<RenderLine> {
    let width = width.max(8);
    let inner_width = width.saturating_sub(2).max(1);
    let label = language.unwrap_or("code");
    let title = format!("─ {label} ");
    let top_fill = width.saturating_sub(1 + width::display_width(&title) + 1);
    let mut lines = vec![RenderLine {
        spans: vec![RenderSpan::new(
            format!("┌{title}{}┐", "─".repeat(top_fill)),
            StyleKind::CodeBorder,
        )],
        source: LineSource::Code,
    }];

    for raw in code.lines() {
        let highlighted = highlighter
            .and_then(|h| h.highlight_line(raw, language).ok())
            .filter(|spans| !spans.is_empty())
            .unwrap_or_else(|| vec![RenderSpan::new(raw, StyleKind::CodeBlock)]);
        let content_lines = if wrap_code {
            wrap::wrap_styled_spans(
                &highlighted,
                inner_width,
                0,
                2.min(inner_width),
                LineSource::Code,
            )
        } else {
            vec![RenderLine {
                spans: highlighted
                    .into_iter()
                    .map(|span| {
                        RenderSpan::new(
                            width::truncate_with_ellipsis(&span.text, inner_width),
                            span.style,
                        )
                    })
                    .collect(),
                source: LineSource::Code,
            }]
        };
        for content in content_lines {
            let text_width = width::display_width(&content.plain_text());
            let padding = inner_width.saturating_sub(text_width);
            let mut spans = vec![RenderSpan::new("│", StyleKind::CodeBorder)];
            spans.extend(content.spans);
            spans.push(RenderSpan::new(" ".repeat(padding), StyleKind::CodeBlock));
            spans.push(RenderSpan::new("│", StyleKind::CodeBorder));
            lines.push(RenderLine {
                spans,
                source: LineSource::Code,
            });
        }
    }

    lines.push(RenderLine {
        spans: vec![RenderSpan::new(
            format!("└{}┘", "─".repeat(width.saturating_sub(2))),
            StyleKind::CodeBorder,
        )],
        source: LineSource::Code,
    });
    lines
}
