use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    prelude::Frame,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
};

use crate::render::tui::{search_line, to_tui_line};

use super::state::{AppState, ContentViewport};

pub fn draw(frame: &mut Frame<'_>, app: &mut AppState) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(area);

    let title = format!("CrabMark: {}", app.file_path.display());
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(title),
            Line::from("q quit  / search  t toc  ? help"),
        ])
        .block(Block::default().borders(Borders::BOTTOM)),
        chunks[0],
    );

    let body_chunks = if app.show_toc {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(28), Constraint::Min(1)])
            .split(chunks[1])
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(0), Constraint::Min(1)])
            .split(chunks[1])
    };

    if app.show_toc {
        draw_toc(frame, app, body_chunks[0]);
    }
    let content_width = usize::from(body_chunks[1].width.saturating_sub(2)).max(1);
    if app.relayout_requested || app.options.width != content_width {
        app.relayout_for_width(content_width);
    }
    app.set_content_viewport(content_viewport(body_chunks[1]));
    draw_content(frame, app, body_chunks[1]);
    draw_status(frame, app, chunks[2]);
    if app.show_help {
        draw_help(frame, area);
    }
}

fn draw_toc(frame: &mut Frame<'_>, app: &AppState, area: Rect) {
    let items = app
        .layout
        .toc
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let indent = " ".repeat(usize::from(item.level.saturating_sub(1)) * 2);
            let marker = if index == app.toc_index { "> " } else { "  " };
            let item = ListItem::new(format!("{marker}{indent}{}", item.title));
            if index == app.toc_index {
                item.style(Style::default().add_modifier(Modifier::REVERSED))
            } else {
                item
            }
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        List::new(items).block(Block::default().title("Outline").borders(Borders::ALL)),
        area,
    );
}

fn draw_content(frame: &mut Frame<'_>, app: &mut AppState, area: Rect) {
    let height = usize::from(area.height.saturating_sub(2)).max(1);
    app.viewport_height = height;
    app.scroll = app.scroll.min(app.max_scroll());
    let lines = app
        .layout
        .lines
        .iter()
        .enumerate()
        .skip(app.scroll)
        .take(height)
        .map(|(idx, line)| {
            let ranges = app.search.ranges_for_line(idx);
            let line = search_line(line, &ranges);
            to_tui_line(&line, &app.theme)
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn draw_status(frame: &mut Frame<'_>, app: &AppState, area: Rect) {
    let search = if app.search.active {
        format!("/{}", app.search.query)
    } else if !app.search.query.is_empty() {
        format!(
            "matches: {} query: {}",
            app.search.matches.len(),
            app.search.query
        )
    } else {
        app.status_message.clone().unwrap_or_default()
    };
    frame.render_widget(Paragraph::new(search), area);
}

fn draw_help(frame: &mut Frame<'_>, area: Rect) {
    let popup = centered_rect(62, 12, area);
    frame.render_widget(Clear, popup);
    let lines = vec![
        Line::from(vec![Span::raw(
            "q/Esc exit    j/k scroll    PgUp/PgDn page",
        )]),
        Line::from(vec![Span::raw("g/G top/bottom    / search    n/N matches")]),
        Line::from(vec![Span::raw("t TOC    Tab focus    r reload    ? help")]),
    ];
    frame.render_widget(
        Paragraph::new(lines).block(Block::default().title("Help").borders(Borders::ALL)),
        popup,
    );
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width.min(area.width), height.min(area.height))
}

fn content_viewport(area: Rect) -> ContentViewport {
    ContentViewport {
        x: area.x.saturating_add(1),
        y: area.y.saturating_add(1),
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    }
}
