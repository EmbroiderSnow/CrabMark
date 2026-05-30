use std::path::PathBuf;

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    prelude::Terminal,
    text::Line,
    widgets::{Block as TuiBlock, Borders, Paragraph},
};

use crate::{
    error::CrabError,
    highlight::Highlighter,
    layout::{layout_document, LayoutOptions},
    markdown::{ast::Block, Document},
    render::tui::to_tui_line,
    theme::Theme,
};

pub fn split_slides(document: &Document) -> Vec<Document> {
    let mut slides = Vec::new();
    let mut current = Vec::new();
    for block in &document.blocks {
        if matches!(block, Block::HorizontalRule) {
            slides.push(Document {
                blocks: std::mem::take(&mut current),
            });
        } else {
            current.push(block.clone());
        }
    }
    slides.push(Document { blocks: current });
    slides
}

pub fn run_presentation(
    _file_path: PathBuf,
    _source: String,
    document: Document,
    mut options: LayoutOptions,
    theme: Theme,
    highlighter: Highlighter,
) -> Result<(), CrabError> {
    enable_raw_mode()?;
    execute!(std::io::stdout(), EnterAlternateScreen)?;
    let result = run_presentation_inner(document, &mut options, theme, highlighter);
    let _ = disable_raw_mode();
    let _ = execute!(std::io::stdout(), LeaveAlternateScreen);
    result
}

fn run_presentation_inner(
    document: Document,
    options: &mut LayoutOptions,
    theme: Theme,
    highlighter: Highlighter,
) -> Result<(), CrabError> {
    let backend = CrosstermBackend::new(std::io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let slides = split_slides(&document);
    let mut index = 0usize;
    loop {
        terminal.draw(|frame| {
            let area = frame.area();
            options.width = usize::from(area.width.saturating_sub(4)).max(1);
            let layout = layout_document(
                &slides[index],
                options,
                options.highlight_code.then_some(&highlighter),
            );
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(1), Constraint::Length(1)])
                .split(area);
            let lines = layout
                .lines
                .iter()
                .map(|line| to_tui_line(line, &theme))
                .collect::<Vec<_>>();
            frame.render_widget(
                Paragraph::new(lines).block(
                    TuiBlock::default()
                        .title("CrabMark Presentation")
                        .title(format!("Slide {}/{}", index + 1, slides.len()))
                        .borders(Borders::ALL),
                ),
                chunks[0],
            );
            frame.render_widget(
                Paragraph::new(Line::from("Left/Right/Space navigate  q quit  ? help")),
                chunks[1],
            );
        })?;
        if event::poll(std::time::Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Right | KeyCode::Char(' ') | KeyCode::Char('l') => {
                        index = (index + 1).min(slides.len().saturating_sub(1));
                    }
                    KeyCode::Left | KeyCode::Char('h') => index = index.saturating_sub(1),
                    KeyCode::Home => index = 0,
                    KeyCode::End => index = slides.len().saturating_sub(1),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::parse::parse_markdown;

    #[test]
    fn splits_on_horizontal_rules() {
        let doc = parse_markdown("# A\n\n---\n\n# B").unwrap();
        let slides = split_slides(&doc);
        assert_eq!(slides.len(), 2);
    }

    #[test]
    fn empty_document_still_has_one_slide() {
        let slides = split_slides(&Document { blocks: Vec::new() });
        assert_eq!(slides.len(), 1);
        assert!(slides[0].blocks.is_empty());
    }
}
