# CrabMark Demo

CrabMark is a **terminal Markdown renderer** written in Rust.

It supports *inline styles*, ~~strikethrough~~, `inline code`, [links](https://www.rust-lang.org), and local images:

![A tabby cat](assets/cat.jpg)

Image source: [Cat November 2010-1a](https://commons.wikimedia.org/wiki/File:Cat_November_2010-1a.jpg) by Alvesgaspar, CC BY-SA 3.0 / GFDL.

## Lists

- [x] Parse Markdown
- [x] Render in terminal
- [ ] Support every edge case

1. Read file
2. Parse document
3. Layout lines
4. Draw TUI

## Quote

> Markdown is easy to write, but terminal layout is not trivial.

## Code

```rust
fn main() {
    println!("hello from crabmark");
}
```

## Table

| Feature | Status | Note |
|:--|:--:|--:|
| Parser | Done | pulldown-cmark |
| Layout | Done | custom |
| TUI | WIP | ratatui |

---

## Second Section

This part can become another slide in presentation mode. 中文内容会按终端宽度换行。
