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
    let text = line.plain_text();
    let mut spans = Vec::new();
    let mut cursor = 0;
    for (start, end) in ranges {
        if *start > cursor {
            spans.push(crate::layout::RenderSpan::new(
                &text[cursor..*start],
                StyleKind::Normal,
            ));
        }
        spans.push(crate::layout::RenderSpan::new(
            &text[*start..*end],
            StyleKind::SearchMatch,
        ));
        cursor = *end;
    }
    if cursor < text.len() {
        spans.push(crate::layout::RenderSpan::new(
            &text[cursor..],
            StyleKind::Normal,
        ));
    }
    RenderLine {
        spans,
        source: line.source.clone(),
    }
}
