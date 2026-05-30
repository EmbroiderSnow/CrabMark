# Codex Prompt：实现 CrabMark Rust 终端 Markdown 渲染器

You are implementing a Rust course project named `crabmark`.

Build a terminal Markdown renderer and TUI viewer in Rust. Do not use an existing terminal Markdown rendering crate to implement the core rendering. You may use `pulldown-cmark` for Markdown parsing, but you must implement the custom document IR, layout engine, and renderers yourself.

## Project requirements

1. Create a Rust binary crate named `crabmark`, edition 2021.
2. Add dependencies:
   - anyhow = "1"
   - thiserror = "2"
   - clap = { version = "4.6", features = ["derive"] }
   - pulldown-cmark = "0.13"
   - ratatui = "0.30"
   - crossterm = "0.29"
   - syntect = "5.3"
   - unicode-width = "0.2"
   - serde = { version = "1", features = ["derive"] }
   - toml = "0.9"
   - dev-dependencies: insta, pretty_assertions, tempfile

3. Implement this module structure:

```text
src/main.rs
src/cli.rs
src/error.rs
src/config.rs
src/theme.rs
src/markdown/{mod.rs,ast.rs,parse.rs,plain.rs}
src/layout/{mod.rs,width.rs,wrap.rs,table.rs,code.rs}
src/render/{mod.rs,ansi.rs,tui.rs}
src/highlight/mod.rs
src/app/{mod.rs,state.rs,events.rs,ui.rs,search.rs,presentation.rs}
examples/demo.md
examples/slides.md
tests/render_snapshots.rs
tests/cli_smoke.rs
tests/fixtures/*.md
```

4. Implement CLI:

```bash
crabmark <FILE> [--stdout] [--plain] [--present] [--width <WIDTH>] [--theme <dark|light|mono>] [--no-highlight] [--wrap-code] [--toc] [--dump-ir]
```

Default behavior: `crabmark README.md` opens interactive TUI view mode.

5. Implement custom Markdown IR:
   - `Document`
   - `Block`
   - `Inline`
   - `ListItem`
   - `TableAlignment`

Support headings, paragraphs, emphasis, strong, strikethrough, inline code, links, images, unordered lists, ordered lists, task lists, blockquotes, fenced code blocks, tables, horizontal rules, and raw HTML fallback.

6. Implement parser with `pulldown-cmark`:
   - Use `Parser::new_ext`.
   - Enable tables, footnotes, strikethrough, and task lists.
   - Convert event stream to the custom IR.
   - Adapt to the current `pulldown-cmark` API, including `Tag` / `TagEnd` differences if necessary.

7. Implement layout:
   - Convert `Document` into `LayoutDocument` containing `Vec<RenderLine>` and `Vec<TocItem>`.
   - Implement width-aware wrapping using `unicode-width`.
   - Preserve inline styles across line breaks.
   - Support CJK text and long word hard wrapping.
   - Implement layout for headings, paragraphs, lists, blockquotes, code blocks, tables, horizontal rules, links and images.

8. Implement renderers:
   - Plain renderer: no ANSI, deterministic output for tests.
   - ANSI renderer: styled terminal output.
   - TUI renderer: convert `RenderLine` into `ratatui` lines/spans.

9. Implement TUI app:
   - q/Esc: exit
   - j/k and arrows: scroll
   - PageUp/PageDown: page scroll
   - g/G: top/bottom
   - /: search
   - n/N: next/previous match
   - t: toggle TOC panel
   - Tab: switch focus
   - r: reload file
   - ?: help popup

10. Implement presentation mode:
    - `crabmark slides.md --present`
    - Split slides by horizontal rules.
    - Navigate with Left/Right/Space/q.
    - Show slide number.

11. Implement code highlighting using `syntect`:
    - Respect `--no-highlight`.
    - Fallback to plain code style if language is unknown.

12. Implement tests:
    - parser unit tests
    - width/wrap tests, including CJK cases
    - table layout tests
    - search tests
    - presentation splitting tests
    - snapshot tests for plain rendering at fixed widths
    - CLI smoke tests

13. Add `examples/demo.md` and `examples/slides.md`.

14. Add a README explaining purpose, usage, keyboard shortcuts, architecture, testing, limitations, and course-project highlights.

15. Keep code modular. Do not put core logic in `main.rs`.

## Required final checks

Run and fix all failures:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Commit rule

After making the necessary code or documentation changes for a user request, run the relevant checks and create a git commit that captures the completed work, unless the user explicitly asks not to commit.

## Implementation order

Implement in phases:

1. Project scaffolding and CLI.
2. Markdown IR and parser.
3. Layout engine and width-aware wrapping.
4. Plain and ANSI renderers.
5. TUI view mode with scrolling.
6. Search and TOC.
7. Syntax highlighting.
8. Table layout.
9. Presentation mode.
10. Tests, examples, README, clippy cleanup.

After each phase, run:

```bash
cargo fmt
cargo test
```

## Important constraints

Do not use an existing terminal Markdown rendering crate as the core renderer. The project must demonstrate a custom terminal-oriented Markdown rendering pipeline:

```text
Markdown -> pulldown-cmark events -> custom Document IR -> LayoutDocument -> ANSI/TUI renderer
```
