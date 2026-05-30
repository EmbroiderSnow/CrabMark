use syntect::{
    easy::HighlightLines,
    highlighting::{Style, ThemeSet},
    parsing::SyntaxSet,
};

use crate::{
    error::CrabError,
    layout::{RenderSpan, StyleKind},
};

pub struct Highlighter {
    syntaxes: SyntaxSet,
    themes: ThemeSet,
}

impl std::fmt::Debug for Highlighter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Highlighter").finish_non_exhaustive()
    }
}

impl Highlighter {
    pub fn new() -> Self {
        Self {
            syntaxes: SyntaxSet::load_defaults_newlines(),
            themes: ThemeSet::load_defaults(),
        }
    }

    pub fn highlight_line(
        &self,
        line: &str,
        language: Option<&str>,
    ) -> Result<Vec<RenderSpan>, CrabError> {
        let Some(language) = language else {
            return Ok(vec![RenderSpan::new(line, StyleKind::CodeBlock)]);
        };
        let syntax = self
            .syntaxes
            .find_syntax_by_token(language)
            .unwrap_or_else(|| self.syntaxes.find_syntax_plain_text());
        let theme = self
            .themes
            .themes
            .get("base16-ocean.dark")
            .or_else(|| self.themes.themes.values().next())
            .ok_or_else(|| CrabError::Highlight("no syntect theme available".to_string()))?;
        let mut highlighter = HighlightLines::new(syntax, theme);
        let ranges: Vec<(Style, &str)> = highlighter
            .highlight_line(line, &self.syntaxes)
            .map_err(|err| CrabError::Highlight(err.to_string()))?;
        Ok(ranges
            .into_iter()
            .map(|(style, text)| {
                RenderSpan::new(
                    text,
                    StyleKind::Syntax(style.foreground.r, style.foreground.g, style.foreground.b),
                )
            })
            .collect())
    }
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new()
    }
}
