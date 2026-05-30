use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

use crate::{
    layout::{RenderLine, StyleKind},
    theme::{ColorSpec, StyleSpec, Theme},
};

pub fn to_tui_line(line: &RenderLine, theme: &Theme) -> Line<'static> {
    Line::from(
        line.spans
            .iter()
            .map(|span| Span::styled(span.text.clone(), to_tui_style(theme.style_for(span.style))))
            .collect::<Vec<_>>(),
    )
}

pub fn to_tui_style(style: StyleSpec) -> Style {
    let mut modifiers = Modifier::empty();
    if style.bold {
        modifiers |= Modifier::BOLD;
    }
    if style.italic {
        modifiers |= Modifier::ITALIC;
    }
    if style.underlined {
        modifiers |= Modifier::UNDERLINED;
    }
    if style.dim {
        modifiers |= Modifier::DIM;
    }
    if style.reversed {
        modifiers |= Modifier::REVERSED;
    }
    let mut tui_style = Style::default().add_modifier(modifiers);
    if let Some(fg) = style.fg {
        tui_style = tui_style.fg(to_color(fg));
    }
    if let Some(bg) = style.bg {
        tui_style = tui_style.bg(to_color(bg));
    }
    tui_style
}

fn to_color(color: ColorSpec) -> Color {
    match color {
        ColorSpec::Black => Color::Black,
        ColorSpec::Red => Color::Red,
        ColorSpec::Green => Color::Green,
        ColorSpec::Yellow => Color::Yellow,
        ColorSpec::Blue => Color::Blue,
        ColorSpec::Magenta => Color::Magenta,
        ColorSpec::Cyan => Color::Cyan,
        ColorSpec::White => Color::White,
        ColorSpec::Gray => Color::Gray,
        ColorSpec::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}

pub fn search_line(line: &RenderLine, ranges: &[(usize, usize)]) -> RenderLine {
    if ranges.is_empty() {
        return line.clone();
    }
    let mut spans = Vec::new();
    let mut global_start = 0usize;
    let mut sorted_ranges = ranges.to_vec();
    sorted_ranges.sort_unstable();

    for span in &line.spans {
        let span_end = global_start + span.text.len();
        let mut local_cursor = 0usize;

        for (range_start, range_end) in &sorted_ranges {
            if *range_end <= global_start || *range_start >= span_end {
                continue;
            }
            let local_start = range_start.saturating_sub(global_start);
            let local_end = (*range_end).min(span_end) - global_start;
            if local_start > local_cursor {
                spans.push(crate::layout::RenderSpan::new(
                    &span.text[local_cursor..local_start],
                    span.style,
                ));
            }
            spans.push(crate::layout::RenderSpan::new(
                &span.text[local_start..local_end],
                StyleKind::SearchMatch,
            ));
            local_cursor = local_end;
        }

        if local_cursor < span.text.len() {
            spans.push(crate::layout::RenderSpan::new(
                &span.text[local_cursor..],
                span.style,
            ));
        }
        global_start = span_end;
    }
    RenderLine {
        spans,
        source: line.source.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{LineSource, RenderSpan};

    #[test]
    fn search_overlay_preserves_non_matching_styles() {
        let line = RenderLine {
            spans: vec![
                RenderSpan::new("Hello ", StyleKind::Heading(1)),
                RenderSpan::new("Rust", StyleKind::Link),
            ],
            source: LineSource::Block,
        };
        let highlighted = search_line(&line, &[(6, 10)]);
        assert_eq!(highlighted.spans[0].style, StyleKind::Heading(1));
        assert_eq!(highlighted.spans[1].style, StyleKind::SearchMatch);
    }
}
