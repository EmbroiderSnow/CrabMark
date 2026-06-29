use std::{fs, path::PathBuf};

use crate::{
    error::CrabError,
    highlight::Highlighter,
    layout::{layout_document, LayoutDocument, LayoutOptions},
    markdown::{parse::parse_markdown, Document},
    theme::Theme,
};

use super::search::SearchState;

#[derive(Debug)]
pub struct AppState {
    pub file_path: PathBuf,
    pub source: String,
    pub document: Document,
    pub layout: LayoutDocument,
    pub scroll: usize,
    pub viewport_height: usize,
    pub show_toc: bool,
    pub focus: Focus,
    pub search: SearchState,
    pub mode: AppMode,
    pub theme: Theme,
    pub options: LayoutOptions,
    pub highlighter: Highlighter,
    pub show_help: bool,
    pub toc_index: usize,
    pub relayout_requested: bool,
    pub content_viewport: Option<ContentViewport>,
    pub status_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentViewport {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Content,
    Toc,
    Search,
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppMode {
    View,
    Presentation { slide_index: usize },
}

impl AppState {
    pub fn new(
        file_path: PathBuf,
        source: String,
        document: Document,
        options: LayoutOptions,
        theme: Theme,
        highlighter: Highlighter,
        show_toc: bool,
    ) -> Self {
        let layout = layout_document(
            &document,
            &options,
            options.highlight_code.then_some(&highlighter),
        );
        let search = SearchState::default();
        Self {
            file_path,
            source,
            document,
            layout,
            scroll: 0,
            viewport_height: 1,
            show_toc,
            focus: Focus::Content,
            search,
            mode: AppMode::View,
            theme,
            options,
            highlighter,
            show_help: false,
            toc_index: 0,
            relayout_requested: false,
            content_viewport: None,
            status_message: None,
        }
    }

    pub fn max_scroll(&self) -> usize {
        self.layout.lines.len().saturating_sub(self.viewport_height)
    }

    pub fn scroll_by(&mut self, delta: isize) {
        if delta.is_negative() {
            self.scroll = self.scroll.saturating_sub(delta.unsigned_abs());
        } else {
            self.scroll = (self.scroll + delta as usize).min(self.max_scroll());
        }
    }

    pub fn page_down(&mut self) {
        self.scroll_by(self.viewport_height.saturating_sub(1).max(1) as isize);
    }

    pub fn page_up(&mut self) {
        self.scroll_by(-(self.viewport_height.saturating_sub(1).max(1) as isize));
    }

    pub fn relayout_for_width(&mut self, width: usize) {
        if width > 0 {
            self.options.width = width;
            self.layout = layout_document(
                &self.document,
                &self.options,
                self.options.highlight_code.then_some(&self.highlighter),
            );
            self.search.rebuild(&self.layout);
            self.scroll = self.scroll.min(self.max_scroll());
            self.toc_index = self.toc_index.min(self.layout.toc.len().saturating_sub(1));
            self.relayout_requested = false;
        }
    }

    pub fn request_relayout(&mut self) {
        self.relayout_requested = true;
    }

    pub fn set_content_viewport(&mut self, viewport: ContentViewport) {
        self.content_viewport = Some(viewport);
    }

    pub fn link_at(&self, column: u16, row: u16) -> Option<String> {
        let viewport = self.content_viewport?;
        if column < viewport.x
            || row < viewport.y
            || column >= viewport.x.saturating_add(viewport.width)
            || row >= viewport.y.saturating_add(viewport.height)
        {
            return None;
        }
        let line_index = self.scroll + usize::from(row - viewport.y);
        let line = self.layout.lines.get(line_index)?;
        let target_column = usize::from(column - viewport.x);
        let mut cursor = 0usize;
        for span in &line.spans {
            let span_width = crate::layout::width::display_width(&span.text);
            if target_column >= cursor && target_column < cursor + span_width {
                return span.link_url.clone();
            }
            cursor += span_width;
        }
        None
    }

    pub fn reload(&mut self) -> Result<(), CrabError> {
        self.source =
            fs::read_to_string(&self.file_path).map_err(|source| CrabError::ReadFile {
                path: self.file_path.clone(),
                source,
            })?;
        self.document = parse_markdown(&self.source)?;
        self.layout = layout_document(
            &self.document,
            &self.options,
            self.options.highlight_code.then_some(&self.highlighter),
        );
        self.search.rebuild(&self.layout);
        self.scroll = self.scroll.min(self.max_scroll());
        self.toc_index = self.toc_index.min(self.layout.toc.len().saturating_sub(1));
        Ok(())
    }

    pub fn jump_to_current_match(&mut self) {
        if let Some(line) = self.search.current_line() {
            self.scroll = line
                .saturating_sub(self.viewport_height / 2)
                .min(self.max_scroll());
        }
    }

    pub fn jump_to_toc(&mut self) {
        if let Some(item) = self.layout.toc.get(self.toc_index) {
            self.scroll = item.line_index.min(self.max_scroll());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{highlight::Highlighter, markdown::parse::parse_markdown, theme::Theme};

    #[test]
    fn finds_link_at_viewport_coordinate() {
        let document = parse_markdown("[Rust](https://www.rust-lang.org)").unwrap();
        let mut app = AppState::new(
            "/tmp/readme.md".into(),
            String::new(),
            document,
            LayoutOptions::for_test_width(80),
            Theme::named("mono").unwrap(),
            Highlighter::new(),
            false,
        );
        app.set_content_viewport(ContentViewport {
            x: 1,
            y: 1,
            width: 80,
            height: 10,
        });
        assert_eq!(
            app.link_at(1, 1).as_deref(),
            Some("https://www.rust-lang.org")
        );
    }
}
