pub mod events;
pub mod link;
pub mod presentation;
pub mod search;
pub mod state;
pub mod ui;

use std::path::PathBuf;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::{
    error::CrabError, highlight::Highlighter, layout::LayoutOptions, markdown::Document,
    theme::Theme,
};

use state::AppState;

pub fn run_viewer(
    file_path: PathBuf,
    source: String,
    document: Document,
    options: LayoutOptions,
    theme: Theme,
    highlighter: Highlighter,
    show_toc: bool,
) -> Result<(), CrabError> {
    let _guard = TerminalGuard::enter()?;
    let backend = CrosstermBackend::new(std::io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let mut app = AppState::new(
        file_path,
        source,
        document,
        options,
        theme,
        highlighter,
        show_toc,
    );

    loop {
        terminal.draw(|frame| ui::draw(frame, &mut app))?;
        if event::poll(std::time::Duration::from_millis(200))? {
            let ev = event::read()?;
            if matches!(ev, Event::Resize(_, _)) {
                app.request_relayout();
            }
            if events::handle_event(&mut app, ev)? {
                break;
            }
        }
    }
    Ok(())
}

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> Result<Self, CrabError> {
        enable_raw_mode()?;
        execute!(std::io::stdout(), EnterAlternateScreen, EnableMouseCapture)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(std::io::stdout(), DisableMouseCapture, LeaveAlternateScreen);
    }
}
