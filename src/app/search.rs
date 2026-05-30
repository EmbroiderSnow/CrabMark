use crate::layout::LayoutDocument;

#[derive(Debug, Default)]
pub struct SearchState {
    pub query: String,
    pub matches: Vec<SearchMatch>,
    pub current: Option<usize>,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchMatch {
    pub line_index: usize,
    pub start: usize,
    pub end: usize,
}

impl SearchState {
    pub fn set_query(&mut self, query: String, layout: &LayoutDocument) {
        self.query = query;
        self.rebuild(layout);
    }

    pub fn rebuild(&mut self, layout: &LayoutDocument) {
        self.matches.clear();
        if self.query.is_empty() {
            self.current = None;
            return;
        }
        let needle = self.query.to_lowercase();
        for (line_index, line) in layout.lines.iter().enumerate() {
            let haystack = line.plain_text();
            let haystack_lower = haystack.to_lowercase();
            let mut offset = 0;
            while let Some(found) = haystack_lower[offset..].find(&needle) {
                let start = offset + found;
                let end = start + needle.len();
                if haystack.is_char_boundary(start) && haystack.is_char_boundary(end) {
                    self.matches.push(SearchMatch {
                        line_index,
                        start,
                        end,
                    });
                }
                offset = end;
            }
        }
        self.current = (!self.matches.is_empty()).then_some(0);
    }

    pub fn next(&mut self) {
        if self.matches.is_empty() {
            self.current = None;
        } else {
            self.current = Some(self.current.map_or(0, |idx| (idx + 1) % self.matches.len()));
        }
    }

    pub fn previous(&mut self) {
        if self.matches.is_empty() {
            self.current = None;
        } else {
            self.current = Some(self.current.map_or(0, |idx| {
                if idx == 0 {
                    self.matches.len() - 1
                } else {
                    idx - 1
                }
            }));
        }
    }

    pub fn current_line(&self) -> Option<usize> {
        self.current
            .and_then(|idx| self.matches.get(idx))
            .map(|m| m.line_index)
    }

    pub fn ranges_for_line(&self, line_index: usize) -> Vec<(usize, usize)> {
        self.matches
            .iter()
            .enumerate()
            .filter(|(_, m)| m.line_index == line_index)
            .map(|(_, m)| (m.start, m.end))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{LayoutDocument, LineSource, RenderLine, RenderSpan, StyleKind};

    #[test]
    fn searches_case_insensitively_and_navigates() {
        let layout = LayoutDocument {
            lines: vec![RenderLine {
                spans: vec![RenderSpan::new("Rust rust", StyleKind::Normal)],
                source: LineSource::Block,
            }],
            toc: Vec::new(),
        };
        let mut state = SearchState::default();
        state.set_query("rust".to_string(), &layout);
        assert_eq!(state.matches.len(), 2);
        state.next();
        assert_eq!(state.current, Some(1));
        state.previous();
        assert_eq!(state.current, Some(0));
    }
}
