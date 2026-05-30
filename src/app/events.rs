use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

use crate::error::CrabError;

use super::state::{AppState, Focus};

pub fn handle_event(app: &mut AppState, event: Event) -> Result<bool, CrabError> {
    let Event::Key(key) = event else {
        return Ok(false);
    };
    if app.search.active {
        return handle_search_input(app, key);
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
        KeyCode::Down | KeyCode::Char('j') if app.focus == Focus::Toc => {
            if !app.layout.toc.is_empty() {
                app.toc_index = (app.toc_index + 1).min(app.layout.toc.len() - 1);
            }
        }
        KeyCode::Up | KeyCode::Char('k') if app.focus == Focus::Toc => {
            app.toc_index = app.toc_index.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j') => app.scroll_by(1),
        KeyCode::Up | KeyCode::Char('k') => app.scroll_by(-1),
        KeyCode::PageDown | KeyCode::Char(' ') => app.page_down(),
        KeyCode::PageUp => app.page_up(),
        KeyCode::Home | KeyCode::Char('g') => app.scroll = 0,
        KeyCode::End | KeyCode::Char('G') => app.scroll = app.max_scroll(),
        KeyCode::Char('/') => {
            app.search.active = true;
            app.focus = Focus::Search;
        }
        KeyCode::Char('n') => {
            app.search.next();
            app.jump_to_current_match();
        }
        KeyCode::Char('N') => {
            app.search.previous();
            app.jump_to_current_match();
        }
        KeyCode::Char('t') => {
            app.show_toc = !app.show_toc;
            app.request_relayout();
        }
        KeyCode::Tab => {
            app.focus = if app.focus == Focus::Toc {
                Focus::Content
            } else {
                Focus::Toc
            };
            app.show_toc = true;
            app.request_relayout();
        }
        KeyCode::Char('r') => app.reload()?,
        KeyCode::Char('?') => app.show_help = !app.show_help,
        KeyCode::Enter if app.focus == Focus::Toc => app.jump_to_toc(),
        _ => {}
    }
    Ok(false)
}

fn handle_search_input(app: &mut AppState, key: KeyEvent) -> Result<bool, CrabError> {
    match key.code {
        KeyCode::Esc => {
            app.search.active = false;
            app.focus = Focus::Content;
        }
        KeyCode::Enter => {
            app.search.active = false;
            app.focus = Focus::Content;
            app.jump_to_current_match();
        }
        KeyCode::Backspace => {
            app.search.query.pop();
            let query = app.search.query.clone();
            app.search.set_query(query, &app.layout);
        }
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(true),
        KeyCode::Char(ch) => {
            app.search.query.push(ch);
            let query = app.search.query.clone();
            app.search.set_query(query, &app.layout);
        }
        _ => {}
    }
    Ok(false)
}
