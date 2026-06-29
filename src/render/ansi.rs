use std::path::PathBuf;

use crate::{
    error::CrabError,
    layout::{LayoutDocument, StyleKind},
    theme::{ColorSpec, StyleSpec, Theme},
};

use super::{image, Renderer};

pub struct AnsiRenderer {
    pub theme: Theme,
    pub plain: bool,
    pub image_base_dir: Option<PathBuf>,
    pub render_images: bool,
}

impl Renderer for AnsiRenderer {
    type Output = String;

    fn render(&self, document: &LayoutDocument) -> Result<Self::Output, CrabError> {
        let mut out = String::new();
        for line in &document.lines {
            for span in &line.spans {
                if self.plain {
                    out.push_str(&span.text);
                } else {
                    if self.render_images {
                        if let Some(render_image) = &span.image {
                            if let Some(sequence) = image::render_image_for_terminal(
                                render_image,
                                self.image_base_dir.as_deref(),
                            ) {
                                out.push_str(&sequence);
                            }
                        }
                    }
                    out.push_str(&ansi_prefix(self.theme.style_for(span.style)));
                    out.push_str(&span.text);
                    out.push_str("\x1b[0m");
                }
            }
            out.push('\n');
        }
        Ok(out)
    }
}

fn ansi_prefix(style: StyleSpec) -> String {
    let mut codes = Vec::new();
    if style.bold {
        codes.push("1".to_string());
    }
    if style.italic {
        codes.push("3".to_string());
    }
    if style.underlined {
        codes.push("4".to_string());
    }
    if style.dim {
        codes.push("2".to_string());
    }
    if style.reversed {
        codes.push("7".to_string());
    }
    if let Some(fg) = style.fg {
        codes.push(color_code(fg, false));
    }
    if let Some(bg) = style.bg {
        codes.push(color_code(bg, true));
    }
    if codes.is_empty() {
        String::new()
    } else {
        format!("\x1b[{}m", codes.join(";"))
    }
}

fn color_code(color: ColorSpec, background: bool) -> String {
    let base = if background { 40 } else { 30 };
    let code = match color {
        ColorSpec::Black => base,
        ColorSpec::Red => base + 1,
        ColorSpec::Green => base + 2,
        ColorSpec::Yellow => base + 3,
        ColorSpec::Blue => base + 4,
        ColorSpec::Magenta => base + 5,
        ColorSpec::Cyan => base + 6,
        ColorSpec::White => base + 7,
        ColorSpec::Gray => {
            if background {
                100
            } else {
                90
            }
        }
        ColorSpec::Rgb(r, g, b) => {
            let prefix = if background { 48 } else { 38 };
            return format!("{prefix};2;{r};{g};{b}");
        }
    };
    code.to_string()
}

#[allow(dead_code)]
fn _style_kind_used(_: StyleKind) {}
