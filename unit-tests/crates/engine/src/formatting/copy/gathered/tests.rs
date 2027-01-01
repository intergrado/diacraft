use diacraft_doc::TextPart;

use super::Gathered;

/// Three paragraphs, each empty but for its line feed, so that no character is in a run of its own: each names a `Character`, a `Paragraph` or a `Tabs`
/// row of its own as `rows` says.
fn parts(rows: fn(u32) -> TextPart) -> Vec<TextPart> {
    (0..3).flat_map(|n| [rows(n), TextPart::Chars("\n".into())]).collect()
}

fn gathered(parts: &[TextPart]) -> Gathered {
    Gathered::of(parts, 0, 3, 3)
}

#[test]
fn the_rows_where_paragraphs_end_count_as_the_rows_read() {
    for rows in [TextPart::Cp as fn(u32) -> TextPart, TextPart::Pp, TextPart::Tp] {
        let found = gathered(&parts(rows));
        assert!(found.too_many_rows(2), "three rows are more than two");
        assert!(!found.too_many_rows(3));
    }
}
