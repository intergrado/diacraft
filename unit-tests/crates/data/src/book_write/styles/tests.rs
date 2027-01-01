use super::*;
use crate::book_write::{Column, Width};

fn sheets(formats: &[ColumnFormat]) -> Vec<Sheet> {
    let columns = formats.iter().map(|&format| Column { heading: String::new(), width: Width::FromTexts, format }).collect();
    vec![Sheet { name: "s".to_owned(), heading_row: true, columns, rows: vec![] }]
}

#[test]
fn a_general_column_takes_no_style_and_equal_formats_share_one() {
    let styles = Styles::of(&sheets(&[ColumnFormat::General, ColumnFormat::Whole, ColumnFormat::Percent { places: 3 }]));
    assert_eq!(styles.index(ColumnFormat::General), None);
    assert_eq!(styles.index(ColumnFormat::Whole), Some(2));
    assert_eq!(styles.index(ColumnFormat::Decimal { places: 0 }), Some(2));
    assert_eq!(styles.index(ColumnFormat::Percent { places: 3 }), Some(3));
}

#[test]
fn a_format_that_a_spreadsheet_has_is_not_written_and_places_are_bounded() {
    let styles = Styles::of(&sheets(&[ColumnFormat::Percent { places: 0 }, ColumnFormat::Percent { places: 2 }, ColumnFormat::Text]));
    let part = styles.part();
    assert!(!part.contains("numFmts"), "{part}");
    for id in ["9", "10", "49"] {
        assert!(part.contains(&format!("<xf numFmtId=\"{id}\"")), "{part}");
    }
    let many = Styles::of(&sheets(&[ColumnFormat::Decimal { places: 255 }])).part();
    assert!(many.contains(&format!("formatCode=\"0.{}\"", "0".repeat(30))), "{many}");
}
