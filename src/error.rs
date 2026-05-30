use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum CrabError {
    #[error("failed to read file {path}: {source}")]
    ReadFile {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("terminal error: {0}")]
    Terminal(#[from] std::io::Error),

    #[error("invalid theme: {0}")]
    InvalidTheme(String),

    #[error("layout width must be greater than zero")]
    InvalidWidth,

    #[error("syntax highlighting failed: {0}")]
    Highlight(String),

    #[error("markdown parse error: {0}")]
    Parse(String),
}
