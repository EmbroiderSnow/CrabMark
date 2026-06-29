use super::{width, LineSource, RenderLine, RenderSpan, StyleKind};

pub fn wrap_styled_spans(
    spans: &[RenderSpan],
    width: usize,
    initial_indent: usize,
    subsequent_indent: usize,
    source: LineSource,
) -> Vec<RenderLine> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut current = Vec::<RenderSpan>::new();
    let mut current_width = 0usize;
    let mut at_line_start = true;
    let mut first_line = true;

    let push_indent =
        |current: &mut Vec<RenderSpan>, current_width: &mut usize, first_line: bool| {
            let indent = if first_line {
                initial_indent
            } else {
                subsequent_indent
            };
            if indent > 0 {
                current.push(RenderSpan::new(" ".repeat(indent), StyleKind::Normal));
                *current_width += indent;
            }
        };

    push_indent(&mut current, &mut current_width, first_line);

    for span in spans {
        let mut image = span.image.clone();
        for token in tokenize(&span.text) {
            match token.as_str() {
                "\n" => {
                    finish_line(&mut lines, &mut current, &mut current_width, &source);
                    first_line = false;
                    at_line_start = true;
                    push_indent(&mut current, &mut current_width, first_line);
                }
                text if text.chars().all(char::is_whitespace) => {
                    if !at_line_start && current_width < width {
                        current.push(span_piece(span, " ", &mut image));
                        current_width += 1;
                    }
                }
                text => {
                    let mut rest = text;
                    while !rest.is_empty() {
                        let available = width.saturating_sub(current_width).max(1);
                        let rest_width = width::display_width(rest);
                        if current_width + rest_width <= width {
                            current.push(span_piece(span, rest, &mut image));
                            current_width += rest_width;
                            at_line_start = false;
                            break;
                        }
                        if current_width
                            > if first_line {
                                initial_indent
                            } else {
                                subsequent_indent
                            }
                        {
                            finish_line(&mut lines, &mut current, &mut current_width, &source);
                            first_line = false;
                            at_line_start = true;
                            push_indent(&mut current, &mut current_width, first_line);
                            continue;
                        }
                        let chunk = take_prefix(rest, available);
                        if chunk.is_empty() {
                            break;
                        }
                        let chunk_width = width::display_width(chunk);
                        current.push(span_piece(span, chunk, &mut image));
                        current_width += chunk_width;
                        let consumed = chunk.len();
                        rest = &rest[consumed..];
                        at_line_start = false;
                        if !rest.is_empty() {
                            finish_line(&mut lines, &mut current, &mut current_width, &source);
                            first_line = false;
                            at_line_start = true;
                            push_indent(&mut current, &mut current_width, first_line);
                        }
                    }
                }
            }
        }
    }

    if !current.is_empty() {
        lines.push(RenderLine {
            spans: current,
            source: source.clone(),
        });
    }
    if lines.is_empty() {
        lines.push(RenderLine {
            spans: Vec::new(),
            source,
        });
    }
    lines
}

fn span_piece(span: &RenderSpan, text: &str, image: &mut Option<super::RenderImage>) -> RenderSpan {
    let mut piece = span.with_text(text);
    piece.image = image.take();
    piece
}

fn finish_line(
    lines: &mut Vec<RenderLine>,
    current: &mut Vec<RenderSpan>,
    current_width: &mut usize,
    source: &LineSource,
) {
    lines.push(RenderLine {
        spans: std::mem::take(current),
        source: source.clone(),
    });
    *current_width = 0;
}

fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut buf = String::new();
    let mut mode: Option<bool> = None;
    for ch in text.chars() {
        if ch == '\n' {
            if !buf.is_empty() {
                tokens.push(std::mem::take(&mut buf));
            }
            tokens.push("\n".to_string());
            mode = None;
            continue;
        }
        let is_space = ch.is_whitespace();
        if mode == Some(is_space) || mode.is_none() {
            buf.push(ch);
            mode = Some(is_space);
        } else {
            tokens.push(std::mem::take(&mut buf));
            buf.push(ch);
            mode = Some(is_space);
        }
    }
    if !buf.is_empty() {
        tokens.push(buf);
    }
    tokens
}

fn take_prefix(text: &str, max_width: usize) -> &str {
    let mut end = 0;
    let mut used = 0;
    for (index, ch) in text.char_indices() {
        let char_width = width::char_width(ch);
        if used + char_width > max_width && end > 0 {
            break;
        }
        if used + char_width > max_width {
            return &text[..ch.len_utf8()];
        }
        used += char_width;
        end = index + ch.len_utf8();
    }
    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_english_and_long_words() {
        let spans = [RenderSpan::new(
            "alpha beta superlongword",
            StyleKind::Normal,
        )];
        let lines = wrap_styled_spans(&spans, 8, 0, 2, LineSource::Block);
        assert!(lines.len() > 2);
        assert!(lines
            .iter()
            .all(|line| width::display_width(&line.plain_text()) <= 8));
    }

    #[test]
    fn wraps_cjk_without_spaces() {
        let spans = [RenderSpan::new("中文中文中文", StyleKind::Normal)];
        let lines = wrap_styled_spans(&spans, 4, 0, 0, LineSource::Block);
        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn preserves_styles() {
        let spans = [RenderSpan::new("abcdef", StyleKind::Strong)];
        let lines = wrap_styled_spans(&spans, 3, 0, 0, LineSource::Block);
        assert_eq!(lines[0].spans[0].style, StyleKind::Strong);
    }
}
