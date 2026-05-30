# CrabMark

A terminal Markdown renderer written in Rust.

---

# Architecture

Markdown -> IR -> Layout -> RenderLine -> Terminal

---

# Rust Highlights

- Enums for document structure
- Traits for rendering backends
- Snapshot tests for layout
- TUI event loop

---

# Demo

```bash
crabmark README.md --present
```
