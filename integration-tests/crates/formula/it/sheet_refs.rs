//! The shapes that a formula names by `Sheet.<id>!`, and the formula with other shapes named (`sheet_refs`, `rename_sheets`): every other byte stays as it was.

use diacraft_formula::{rename_sheets, sheet_refs};

/// The names a formula holds as text, each `ID` with the digits it is written with.
fn named(source: &str) -> Vec<(String, u32)> {
    sheet_refs(source).into_iter().map(|(start, end, id)| (source.get(start..end).unwrap().to_owned(), id)).collect()
}

fn renamed(source: &str) -> Option<String> {
    rename_sheets(source, |id| match id {
        5 => Some(9),
        6 => Some(10_000),
        _ => None,
    })
}

#[test]
fn the_shapes_a_formula_names_are_found_in_the_order_of_the_text() {
    let found = |list: &[(&str, u32)]| list.iter().map(|(text, id)| ((*text).to_owned(), *id)).collect::<Vec<_>>();
    assert_eq!(named("GUARD(0.2*IF(Sheet.5!Width>0,sheet.06!Height,1))"), found(&[("5", 5), ("06", 6)]));
    assert_eq!(named("Sheet.6!SETF(Sheet.5!Width)"), found(&[("6", 6), ("5", 5)]));
    assert_eq!(named("Pages[Two]!Sheet.5!Width&\"Sheet.6!Width\"&'Sheet.6'!Width"), found(&[]));
    assert_eq!(named("Width*0.5"), found(&[]));
    assert_eq!(named("(Sheet.5!Width"), found(&[]), "a formula that does not parse names none");
}

#[test]
fn a_renamed_shape_is_the_only_change_of_a_formula() {
    let cases = [
        ("Sheet.5!Width*0.5", Some("Sheet.9!Width*0.5")),
        ("GUARD( sheet.05 !Width-0.1*Sheet.6!Height )", Some("GUARD( sheet.9 !Width-0.1*Sheet.10000!Height )")),
        ("Sheet.7!Width+Sheet.5!Width+Sheet.7!Width", Some("Sheet.7!Width+Sheet.9!Width+Sheet.7!Width")),
        ("Sheet.7!Width", None),
        ("\"Sheet.5!Width\"", None),
        ("Width*0.5", None),
        ("", None),
    ];
    for (source, want) in cases {
        assert_eq!(renamed(source).as_deref(), want, "{source}");
    }
}
