use crate::markdown::{ast::Inline, plain};

use super::{
    align_text, width, wrap, LineSource, RenderLine, RenderSpan, StyleKind, TableAlignment,
    TableStrategy,
};

pub fn layout_table(
    alignments: &[TableAlignment],
    headers: &[Vec<Inline>],
    rows: &[Vec<Vec<Inline>>],
    width: usize,
    strategy: TableStrategy,
) -> Vec<RenderLine> {
    let column_count = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));
    if column_count == 0 {
        return Vec::new();
    }
    if width < column_count.saturating_mul(8).saturating_add(1) {
        return compact_table(headers, rows, width);
    }

    let mut col_widths = desired_widths(column_count, headers, rows);
    shrink_widths(&mut col_widths, width);
    if table_width(&col_widths) > width {
        return compact_table(headers, rows, width);
    }

    let mut lines = Vec::new();
    lines.push(border("┌", "┬", "┐", &col_widths));
    lines.extend(row_lines(headers, &col_widths, alignments, strategy, true));
    lines.push(border("├", "┼", "┤", &col_widths));
    for row in rows {
        lines.extend(row_lines(row, &col_widths, alignments, strategy, false));
    }
    lines.push(border("└", "┴", "┘", &col_widths));
    lines
}

fn desired_widths(
    column_count: usize,
    headers: &[Vec<Inline>],
    rows: &[Vec<Vec<Inline>>],
) -> Vec<usize> {
    let mut widths = vec![3; column_count];
    for (idx, cell) in headers.iter().enumerate() {
        widths[idx] = widths[idx].max(width::display_width(&plain::inlines_text(cell)));
    }
    for row in rows {
        for (idx, cell) in row.iter().enumerate() {
            widths[idx] = widths[idx].max(width::display_width(&plain::inlines_text(cell)));
        }
    }
    widths.into_iter().map(|w| w.clamp(3, 30)).collect()
}

fn shrink_widths(widths: &mut [usize], max_width: usize) {
    while table_width(widths) > max_width {
        let Some((index, value)) = widths.iter().enumerate().max_by_key(|(_, width)| *width) else {
            break;
        };
        if *value <= 3 {
            break;
        }
        widths[index] -= 1;
    }
}

fn table_width(widths: &[usize]) -> usize {
    widths.iter().sum::<usize>() + widths.len() * 3 + 1
}

fn border(left: &str, sep: &str, right: &str, widths: &[usize]) -> RenderLine {
    let mut text = String::from(left);
    for (index, width) in widths.iter().enumerate() {
        text.push_str(&"─".repeat(*width + 2));
        text.push_str(if index + 1 == widths.len() {
            right
        } else {
            sep
        });
    }
    RenderLine {
        spans: vec![RenderSpan::new(text, StyleKind::TableBorder)],
        source: LineSource::Table,
    }
}

fn row_lines(
    row: &[Vec<Inline>],
    widths: &[usize],
    alignments: &[TableAlignment],
    strategy: TableStrategy,
    header: bool,
) -> Vec<RenderLine> {
    let mut cells = Vec::<Vec<String>>::new();
    let mut height = 1;
    for (index, col_width) in widths.iter().copied().enumerate() {
        let text = row
            .get(index)
            .map_or_else(String::new, |cell| plain::inlines_text(cell));
        let lines = match strategy {
            TableStrategy::WrapCells => wrap_plain_cell(&text, col_width),
            TableStrategy::TruncateCells => vec![width::truncate_with_ellipsis(&text, col_width)],
        };
        height = height.max(lines.len());
        cells.push(lines);
    }

    (0..height)
        .map(|line_index| {
            let mut spans = vec![RenderSpan::new("│", StyleKind::TableBorder)];
            for (cell_index, col_width) in widths.iter().copied().enumerate() {
                let text = cells[cell_index].get(line_index).map_or("", String::as_str);
                let alignment = alignments
                    .get(cell_index)
                    .copied()
                    .unwrap_or(TableAlignment::Left);
                let style = if header {
                    StyleKind::TableHeader
                } else {
                    StyleKind::Normal
                };
                spans.push(RenderSpan::new(" ", StyleKind::TableBorder));
                spans.push(RenderSpan::new(
                    align_text(text, alignment, col_width),
                    style,
                ));
                spans.push(RenderSpan::new(" │", StyleKind::TableBorder));
            }
            RenderLine {
                spans,
                source: LineSource::Table,
            }
        })
        .collect()
}

fn wrap_plain_cell(text: &str, width: usize) -> Vec<String> {
    wrap::wrap_styled_spans(
        &[RenderSpan::new(text, StyleKind::Normal)],
        width.max(1),
        0,
        0,
        LineSource::Table,
    )
    .into_iter()
    .map(|line| line.plain_text())
    .collect()
}

fn compact_table(
    headers: &[Vec<Inline>],
    rows: &[Vec<Vec<Inline>>],
    width: usize,
) -> Vec<RenderLine> {
    let mut lines = vec![RenderLine {
        spans: vec![RenderSpan::new("Table:", StyleKind::TableHeader)],
        source: LineSource::Table,
    }];
    let labels: Vec<String> = headers
        .iter()
        .map(|cell| plain::inlines_text(cell))
        .collect();
    let row_indent = 2.min(width.saturating_sub(1));
    let detail_indent = 4.min(width.saturating_sub(1));
    for (row_index, row) in rows.iter().enumerate() {
        lines.extend(wrap::wrap_styled_spans(
            &[RenderSpan::new(
                format!("Row {}:", row_index + 1),
                StyleKind::Dim,
            )],
            width.max(1),
            row_indent,
            row_indent,
            LineSource::Table,
        ));
        for (cell_index, cell) in row.iter().enumerate() {
            let label = labels.get(cell_index).map_or("Column", String::as_str);
            lines.extend(wrap::wrap_styled_spans(
                &[RenderSpan::new(
                    format!("{label}: {}", plain::inlines_text(cell)),
                    StyleKind::Normal,
                )],
                width.max(1),
                detail_indent,
                detail_indent,
                LineSource::Table,
            ));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::ast::Inline;

    #[test]
    fn renders_table_and_compact_fallback() {
        let headers = vec![
            vec![Inline::Text("Name".into())],
            vec![Inline::Text("Description".into())],
        ];
        let rows = vec![vec![
            vec![Inline::Text("parser".into())],
            vec![Inline::Text("parse markdown".into())],
        ]];
        let wide = layout_table(&[], &headers, &rows, 60, TableStrategy::WrapCells);
        assert!(wide[0].plain_text().starts_with('┌'));
        let narrow = layout_table(&[], &headers, &rows, 6, TableStrategy::WrapCells);
        assert_eq!(narrow[0].plain_text(), "Table:");
        assert!(narrow
            .iter()
            .all(|line| width::display_width(&line.plain_text()) <= 6));
    }
}
