use crate::{error::CrabError, layout::StyleKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSpec {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    Gray,
    Rgb(u8, u8, u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StyleSpec {
    pub fg: Option<ColorSpec>,
    pub bg: Option<ColorSpec>,
    pub bold: bool,
    pub italic: bool,
    pub underlined: bool,
    pub dim: bool,
    pub reversed: bool,
}

impl StyleSpec {
    pub const fn plain() -> Self {
        Self {
            fg: None,
            bg: None,
            bold: false,
            italic: false,
            underlined: false,
            dim: false,
            reversed: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Theme {
    pub syntax_colors: bool,
    pub normal: StyleSpec,
    pub heading: [StyleSpec; 6],
    pub emphasis: StyleSpec,
    pub strong: StyleSpec,
    pub strikethrough: StyleSpec,
    pub inline_code: StyleSpec,
    pub link: StyleSpec,
    pub image: StyleSpec,
    pub quote_marker: StyleSpec,
    pub code_block: StyleSpec,
    pub code_border: StyleSpec,
    pub table_border: StyleSpec,
    pub table_header: StyleSpec,
    pub horizontal_rule: StyleSpec,
    pub search_match: StyleSpec,
    pub dim: StyleSpec,
}

impl Theme {
    pub fn named(name: &str) -> Result<Self, CrabError> {
        match name {
            "dark" => Ok(Self::dark()),
            "light" => Ok(Self::light()),
            "mono" => Ok(Self::mono()),
            other => Err(CrabError::InvalidTheme(other.to_string())),
        }
    }

    pub fn style_for(&self, style: StyleKind) -> StyleSpec {
        match style {
            StyleKind::Normal => self.normal,
            StyleKind::Heading(level) => self.heading[usize::from(level.saturating_sub(1).min(5))],
            StyleKind::Emphasis => self.emphasis,
            StyleKind::Strong => self.strong,
            StyleKind::Strikethrough => self.strikethrough,
            StyleKind::InlineCode => self.inline_code,
            StyleKind::Link => self.link,
            StyleKind::Image => self.image,
            StyleKind::QuoteMarker => self.quote_marker,
            StyleKind::CodeBlock => self.code_block,
            StyleKind::CodeBorder => self.code_border,
            StyleKind::TableBorder => self.table_border,
            StyleKind::TableHeader => self.table_header,
            StyleKind::HorizontalRule => self.horizontal_rule,
            StyleKind::SearchMatch => self.search_match,
            StyleKind::Dim => self.dim,
            StyleKind::Syntax(r, g, b) if self.syntax_colors => StyleSpec {
                fg: Some(ColorSpec::Rgb(r, g, b)),
                ..self.code_block
            },
            StyleKind::Syntax(_, _, _) => self.code_block,
        }
    }

    fn dark() -> Self {
        let normal = StyleSpec::plain();
        Self {
            syntax_colors: true,
            normal,
            heading: [
                StyleSpec {
                    fg: Some(ColorSpec::Cyan),
                    bold: true,
                    ..normal
                },
                StyleSpec {
                    fg: Some(ColorSpec::Green),
                    bold: true,
                    ..normal
                },
                StyleSpec {
                    fg: Some(ColorSpec::Yellow),
                    bold: true,
                    ..normal
                },
                StyleSpec {
                    fg: Some(ColorSpec::Magenta),
                    bold: true,
                    ..normal
                },
                StyleSpec {
                    fg: Some(ColorSpec::Blue),
                    bold: true,
                    ..normal
                },
                StyleSpec {
                    fg: Some(ColorSpec::White),
                    bold: true,
                    ..normal
                },
            ],
            emphasis: StyleSpec {
                italic: true,
                ..normal
            },
            strong: StyleSpec {
                bold: true,
                ..normal
            },
            strikethrough: StyleSpec {
                dim: true,
                ..normal
            },
            inline_code: StyleSpec {
                fg: Some(ColorSpec::Yellow),
                reversed: true,
                ..normal
            },
            link: StyleSpec {
                fg: Some(ColorSpec::Cyan),
                underlined: true,
                ..normal
            },
            image: StyleSpec {
                fg: Some(ColorSpec::Magenta),
                ..normal
            },
            quote_marker: StyleSpec {
                fg: Some(ColorSpec::Gray),
                ..normal
            },
            code_block: StyleSpec {
                fg: Some(ColorSpec::Green),
                ..normal
            },
            code_border: StyleSpec {
                fg: Some(ColorSpec::Gray),
                ..normal
            },
            table_border: StyleSpec {
                fg: Some(ColorSpec::Gray),
                ..normal
            },
            table_header: StyleSpec {
                bold: true,
                ..normal
            },
            horizontal_rule: StyleSpec {
                fg: Some(ColorSpec::Gray),
                ..normal
            },
            search_match: StyleSpec {
                fg: Some(ColorSpec::Black),
                bg: Some(ColorSpec::Yellow),
                bold: true,
                ..normal
            },
            dim: StyleSpec {
                fg: Some(ColorSpec::Gray),
                dim: true,
                ..normal
            },
        }
    }

    fn light() -> Self {
        let mut theme = Self::dark();
        theme.normal = StyleSpec {
            fg: Some(ColorSpec::Black),
            ..StyleSpec::plain()
        };
        theme
    }

    fn mono() -> Self {
        let normal = StyleSpec::plain();
        Self {
            syntax_colors: false,
            normal,
            heading: [StyleSpec {
                bold: true,
                ..normal
            }; 6],
            emphasis: StyleSpec {
                italic: true,
                ..normal
            },
            strong: StyleSpec {
                bold: true,
                ..normal
            },
            strikethrough: StyleSpec {
                dim: true,
                ..normal
            },
            inline_code: StyleSpec {
                reversed: true,
                ..normal
            },
            link: StyleSpec {
                underlined: true,
                ..normal
            },
            image: normal,
            quote_marker: normal,
            code_block: normal,
            code_border: normal,
            table_border: normal,
            table_header: StyleSpec {
                bold: true,
                ..normal
            },
            horizontal_rule: normal,
            search_match: StyleSpec {
                reversed: true,
                bold: true,
                ..normal
            },
            dim: StyleSpec {
                dim: true,
                ..normal
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_theme_suppresses_syntax_colors() {
        let theme = Theme::named("mono").unwrap();
        assert_eq!(theme.style_for(StyleKind::Syntax(1, 2, 3)).fg, None);
    }
}
