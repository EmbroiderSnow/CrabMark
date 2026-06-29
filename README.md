# CrabMark

CrabMark is a Rust terminal Markdown renderer and TUI viewer. It demonstrates a custom rendering pipeline instead of converting Markdown to HTML:

```text
Markdown -> pulldown-cmark events -> custom Document IR -> LayoutDocument -> ANSI/TUI renderer
```

## Features

- Headings, paragraphs, emphasis, strong, strikethrough, inline code, links, images, HTML fallback.
- Unordered, ordered, and task lists.
- Block quotes, fenced code blocks, horizontal rules, and tables.
- Width-aware wrapping with Unicode display width for CJK text.
- Plain deterministic output, ANSI styled output, interactive Ratatui viewer, and presentation mode.
- Search, table of contents, reload, help popup, Ctrl-click links, and slide navigation.
- Local images can be displayed in terminals that support Kitty or iTerm2 inline image protocols when using ANSI stdout mode.

## Usage

```bash
cargo run -- examples/demo.md
cargo run -- examples/demo.md --plain --width 80
cargo run -- examples/demo.md --stdout --width 100
cargo run -- examples/slides.md --present
```

Options:

```text
crabmark <FILE> [--stdout] [--plain] [--present] [--width <WIDTH>]
                 [--theme <dark|light|mono>] [--no-highlight]
                 [--wrap-code] [--toc] [--dump-ir]
```

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `q` / `Esc` | Exit |
| `j` / `k`, arrows | Scroll |
| `PageUp` / `PageDown` | Page scroll |
| `g` / `G` | Top / bottom |
| `/` | Search |
| `n` / `N` | Next / previous search result |
| `t` | Toggle TOC |
| `Tab` | Switch focus |
| `r` | Reload file |
| `?` | Help |
| `Ctrl` + left click on a link | Open the link with the system browser/opener |

Presentation mode uses `Left`, `Right`, `Space`, `Home`, `End`, and `q`.

## Architecture

- `markdown`: custom `Document`, `Block`, and `Inline` IR plus a `pulldown-cmark` parser adapter.
- `layout`: terminal-oriented layout, wrapping, code block boxes, table layout, and TOC generation.
- `render`: plain/ANSI string renderer and Ratatui line conversion.
- `app`: TUI state, event handling, search, UI drawing, and presentation mode.
- `highlight`: `syntect` integration with graceful plain fallback.

## Testing

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Snapshot tests render fixed-width plain output. Unit tests cover parser behavior, Unicode width, wrapping, tables, search, and slide splitting.

## Limitations

CrabMark intentionally does not implement every GitHub Flavored Markdown edge case. Terminal image rendering is limited to local image paths and terminals that advertise Kitty or iTerm2-compatible inline image support; unsupported terminals and remote image URLs fall back to `[image: alt] url` text. The app does not fetch remote resources.

## Course Project Highlights

Unlike simple Markdown-to-HTML tools, CrabMark implements a terminal-oriented rendering pipeline. It parses Markdown into a custom IR, performs width-aware layout using Unicode display width, and renders the result through both ANSI and Ratatui backends. The project demonstrates Rust enums, traits, error handling, snapshot testing, and terminal event handling.
