use crabmark::{
    highlight::Highlighter,
    layout::{layout_document, LayoutOptions},
    markdown::parse::parse_markdown,
    render::{ansi::AnsiRenderer, Renderer},
    theme::Theme,
};

fn render(input: &str, width: usize) -> String {
    let doc = parse_markdown(input).unwrap();
    let options = LayoutOptions::for_test_width(width);
    let layout = layout_document(&doc, &options, Some(&Highlighter::new()));
    let renderer = AnsiRenderer {
        theme: Theme::named("mono").unwrap(),
        plain: true,
        image_base_dir: None,
        render_images: false,
    };
    renderer.render(&layout).unwrap()
}

#[test]
fn renders_basic_markdown_at_width_50() {
    insta::assert_snapshot!(render(include_str!("fixtures/basic.md"), 50));
}

#[test]
fn renders_inline_markdown_at_width_60() {
    insta::assert_snapshot!(render(include_str!("fixtures/inline.md"), 60));
}

#[test]
fn renders_table_at_width_44() {
    insta::assert_snapshot!(render(include_str!("fixtures/table.md"), 44));
}
