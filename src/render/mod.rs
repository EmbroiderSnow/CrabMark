pub mod ansi;
pub mod image;
pub mod tui;

use crate::{error::CrabError, layout::LayoutDocument};

pub trait Renderer {
    type Output;

    fn render(&self, document: &LayoutDocument) -> Result<Self::Output, CrabError>;
}
