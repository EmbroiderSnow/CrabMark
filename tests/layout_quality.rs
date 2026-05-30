use crabmark::{
    highlight::Highlighter,
    layout::{layout_document, width, LayoutOptions},
    markdown::parse::parse_markdown,
};

fn assert_layout_within_width(input: &str, width_limit: usize, options: LayoutOptions) {
    let doc = parse_markdown(input).unwrap();
    let highlighter = Highlighter::new();
    let layout = layout_document(
        &doc,
        &options,
        options.highlight_code.then_some(&highlighter),
    );
    for (idx, line) in layout.lines.iter().enumerate() {
        let actual = width::display_width(&line.plain_text());
        assert!(
            actual <= width_limit,
            "line {idx} exceeded width {width_limit}: {actual} cols: {:?}",
            line.plain_text()
        );
    }
}

#[test]
fn demo_layout_stays_within_narrow_width() {
    let mut options = LayoutOptions::for_test_width(20);
    options.highlight_code = true;
    options.wrap_code = false;
    assert_layout_within_width(include_str!("../examples/demo.md"), 20, options);
}

#[test]
fn long_heading_stays_within_width() {
    let options = LayoutOptions::for_test_width(18);
    assert_layout_within_width(
        "# This is a very long heading with 中文中文 text",
        18,
        options,
    );
}
