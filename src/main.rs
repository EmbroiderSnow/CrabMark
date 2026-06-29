use std::{fs, io::Write};

use anyhow::Context;
use clap::Parser;
use crabmark::{
    app,
    cli::Args,
    error::CrabError,
    highlight::Highlighter,
    layout::{layout_document, LayoutOptions},
    markdown::parse::parse_markdown,
    render::{ansi::AnsiRenderer, Renderer},
    theme::Theme,
};

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    run(args)
}

fn run(args: Args) -> anyhow::Result<()> {
    let source = fs::read_to_string(&args.file).map_err(|source| CrabError::ReadFile {
        path: args.file.clone(),
        source,
    })?;
    let document = parse_markdown(&source)?;

    if args.dump_ir {
        println!("{document:#?}");
        return Ok(());
    }

    let theme = Theme::named(args.theme.as_str())?;
    let width = match args.width {
        Some(0) => return Err(CrabError::InvalidWidth.into()),
        Some(width) => width,
        None => crossterm::terminal::size()
            .map(|(width, _)| usize::from(width).max(20))
            .unwrap_or(80),
    };
    let options = LayoutOptions {
        width,
        theme_name: args.theme.clone(),
        highlight_code: !args.no_highlight,
        wrap_code: args.wrap_code,
        show_link_urls: true,
        table_strategy: crabmark::layout::TableStrategy::WrapCells,
    };
    let highlighter = Highlighter::new();

    if args.plain || args.stdout {
        let layout = layout_document(
            &document,
            &options,
            (!args.no_highlight).then_some(&highlighter),
        );
        let renderer = AnsiRenderer {
            theme,
            plain: args.plain,
            image_base_dir: args.file.parent().map(std::path::Path::to_path_buf),
            render_images: args.stdout && !args.plain,
        };
        let output = renderer.render(&layout)?;
        std::io::stdout()
            .write_all(output.as_bytes())
            .context("failed to write rendered output")?;
        return Ok(());
    }

    if args.present {
        return app::presentation::run_presentation(
            args.file,
            source,
            document,
            options,
            theme,
            highlighter,
        )
        .map_err(Into::into);
    }

    app::run_viewer(
        args.file,
        source,
        document,
        options,
        theme,
        highlighter,
        args.toc,
    )
    .map_err(Into::into)
}
