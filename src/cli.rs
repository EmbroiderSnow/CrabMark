use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about = "A terminal Markdown renderer and TUI viewer.")]
pub struct Args {
    #[arg(value_name = "FILE")]
    pub file: PathBuf,

    #[arg(long)]
    pub stdout: bool,

    #[arg(long)]
    pub plain: bool,

    #[arg(long)]
    pub present: bool,

    #[arg(long)]
    pub width: Option<usize>,

    #[arg(long, default_value = "dark", value_parser = ["dark", "light", "mono"])]
    pub theme: String,

    #[arg(long)]
    pub no_highlight: bool,

    #[arg(long)]
    pub wrap_code: bool,

    #[arg(long)]
    pub toc: bool,

    #[arg(long)]
    pub dump_ir: bool,
}
