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
    let mut title = format!("─ {label} ");
    let top_content_width = width.saturating_sub(2);
    if width::display_width(&title) > top_content_width {
        title = width::truncate_with_ellipsis(&title, top_content_width);
    }
    let top_fill = top_content_width.saturating_sub(width::display_width(&title));
    let mut lines = vec![RenderLine {
        spans: vec![RenderSpan::new(
            format!("┌{title}{}┐", "─".repeat(top_fill)),
            StyleKind::CodeBorder,
        )],
        source: LineSource::Code,
    }];

    let raw_lines = if code.is_empty() {
        vec![""]
    } else {
        code.lines().collect::<Vec<_>>()
    };
    let highlighted_lines = highlighter
        .and_then(|h| h.highlight_block(raw_lines.iter().copied(), language).ok())
        .filter(|lines| lines.len() == raw_lines.len())
        .unwrap_or_else(|| {
            raw_lines
                .iter()
                .map(|line| vec![RenderSpan::new(*line, StyleKind::CodeBlock)])
                .collect()
        });

    for highlighted in highlighted_lines {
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
                spans: truncate_spans_with_ellipsis(&highlighted, inner_width),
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

fn truncate_spans_with_ellipsis(spans: &[RenderSpan], max_width: usize) -> Vec<RenderSpan> {
    let total_width = spans
        .iter()
        .map(|span| width::display_width(&span.text))
        .sum::<usize>();
    if total_width <= max_width {
        return spans.to_vec();
    }
    if max_width == 0 {
        return Vec::new();
    }

    let content_width = max_width.saturating_sub(1);
    let mut used = 0;
    let mut out = Vec::new();
    let mut ellipsis_style = spans.last().map_or(StyleKind::CodeBlock, |span| span.style);

    for span in spans {
        if used >= content_width {
            break;
        }
        let remaining = content_width - used;
        let chunk = width::take_width(&span.text, remaining);
        if !chunk.is_empty() {
            used += width::display_width(&chunk);
            ellipsis_style = span.style;
            out.push(RenderSpan::new(chunk, span.style));
        }
    }
    out.push(RenderSpan::new("…", ellipsis_style));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highlight::Highlighter;

    #[test]
    fn highlighted_code_does_not_exceed_width_when_truncated() {
        let lines = layout_code_block(
            Some("rust"),
            "fn main() { println!(\"hello from a very long highlighted line\"); }",
            20,
            false,
            Some(&Highlighter::new()),
        );
        assert!(lines
            .iter()
            .all(|line| width::display_width(&line.plain_text()) <= 20));
    }

    #[test]
    fn long_language_label_does_not_expand_border() {
        let lines = layout_code_block(Some("a-very-long-language-label"), "x", 12, false, None);
        assert!(lines
            .iter()
            .all(|line| width::display_width(&line.plain_text()) <= 12));
    }
}
