//! `row_refs::find` reads the text of a formula and makes no tree. Here it is held to the parser: what the parser lets stand before a reference hides none.

use diacraft_calc::row_refs::{CONNECTIONS, RowName, RowTarget, find, renumber};
use diacraft_formula::{Index, MAX_SOURCE_BYTES, Qualifier, RefSpan, Segment, reference_spans};
use proptest::prelude::*;

/// More steps than any text of these tests takes.
const STEPS: usize = 10_000_000;

/// A reference to a row: the shape it names by `Sheet.<id>!`, and the bytes that say the cell and the row.
type Place = (Option<u32>, usize, usize);

fn scanned(text: &str) -> Vec<Place> {
    find(text, CONNECTIONS, &mut STEPS.clone()).unwrap().into_iter().map(|r| (r.sheet, r.start, r.end)).collect()
}

/// The shape of the qualifiers before a reference: `Some(None)` for none, `Some(Some(id))` for `Sheet.<id>!` alone, `None` for any other.
fn shape(qualifiers: &[Qualifier]) -> Option<Option<u32>> {
    match qualifiers {
        [] => Some(None),
        [Qualifier::Path(path)] => match path.as_slice() {
            [Segment { name, index: None }, Segment { name: id, index: None }] if &**name == "Sheet" => Some(Some(id.parse().ok()?)),
            _ => None,
        },
        _ => None,
    }
}

/// The place of a reference that the parser read, when it is one to a row of the section.
fn row_of(source: &str, span: &RefSpan) -> Option<Place> {
    let sheet = shape(&span.reference.qualifiers)?;
    let (section, cell) = (span.segments.first()?, span.reference.path.last()?);
    if source.get(section.name.clone())? != "Connections" || !matches!(cell.index, None | Some(Index::Number(_))) {
        return None;
    }
    let is_cell = |name: &str| ["X", "Y", "DirX"].contains(&name);
    let names_a_row = match span.reference.path.len() {
        2 => is_cell(cell.name.trim_end_matches(|c: char| c.is_ascii_digit())),
        3 => is_cell(&cell.name) && cell.index.is_none(),
        _ => false,
    };
    names_a_row.then_some((sheet, span.segments.get(1)?.name.start, span.end))
}

/// The references to a row that the parser reads; `None` for a text that does not parse.
fn parsed(source: &str) -> Option<Vec<Place>> {
    Some(reference_spans(source).ok()?.iter().filter_map(|span| row_of(source, span)).collect())
}

/// Whether the parser reads a name with a blank in it, written bare (`Data 5_GT_Sheet.2!X`). It does so where a formula has no other reading, which a scan
/// of the text cannot tell when an operator stands in the name.
fn names_hold_blanks(source: &str) -> bool {
    let spans = reference_spans(source).unwrap_or_default();
    let mut paths = spans.iter().flat_map(|span| &span.reference.qualifiers).filter_map(|qualifier| match qualifier {
        Qualifier::Path(path) => Some(path),
        _ => None,
    });
    paths.any(|path| path.iter().any(|segment| segment.name.contains(' ')))
}

/// Each reference of `text` as the shape and the words of it, by the scan, which must be what the parser reads.
fn found(text: &str) -> Vec<(Option<u32>, &str)> {
    let places = scanned(text);
    assert_eq!(Some(&places), parsed(text).as_ref(), "{text:?}");
    places.into_iter().map(|(sheet, start, end)| (sheet, text.get(start..end).unwrap())).collect()
}

fn up(row: &RowName) -> Option<RowName> {
    match row {
        RowName::Number(n) => Some(RowName::Number(n + 1)),
        _ => None,
    }
}

#[test]
fn white_space_of_any_script_stands_before_a_reference_and_inside_it_as_a_blank_does() {
    for space in [" ", "\u{a0}", "\u{2003}", "\u{3000}"] {
        assert_eq!(found(&format!("1 +{space}Connections.X1")), [(None, "X1")]);
        assert_eq!(found(&format!("1 +{space}Sheet.5{space}!{space}Connections.X1")), [(Some(5), "X1")]);
        assert_eq!(found(&format!("Width GT{space}Sheet.5!Connections.X1")), [(Some(5), "X1")]);
        let bracket = format!("DirX[{space}7{space}]");
        assert_eq!(found(&format!("Connections.{bracket}")), [(None, bracket.as_str())]);
        // A reference on another page, or on a shape that a call gives, is still not one of this shape.
        assert_eq!(found(&format!("Pages[P]!{space}Connections.X1")), []);
        assert_eq!(found(&format!("LISTSHEETREF()!{space}Connections.X1")), []);
    }
    let text = "1 +\u{a0}Connections.X1*\u{2003}Sheet.5!Connections.DirX[\u{a0}7]";
    let renumbered = renumber(text, CONNECTIONS, RowTarget::own(5), &up, &mut STEPS.clone()).unwrap();
    assert_eq!(renumbered.as_deref(), Some("1 +\u{a0}Connections.X2*\u{2003}Sheet.5!Connections.DirX[8]"));
}

#[test]
fn a_reference_right_after_an_operator_in_underscores_is_found() {
    for before in ["Width _GT_", "5_GT_", "5 IN_ge_", "1.5_LT_", "12.5USD_le_", "(Width)_EQ_", "10°15'_NE_", "Connections.DirX[7]&5_GT_"] {
        for (sheet, id) in [("", None), ("Sheet.5!", Some(5)), (" Sheet.5!", Some(5))] {
            let text = format!("{before}{sheet}Connections.X1");
            assert_eq!(found(&text).last(), Some(&(id, "X1")), "{text}");
        }
    }
    // Numbers and operators that stand together are read back to the first of them.
    for before in
        ["Width _GT_5_GT_", "5_GT_1.5_LT_", "Width _GT_.5_GT_", "Width _GT_5 IN_GT_", "5 SQ. IN_GT_", "5 HA._GT_", "Connections.DirX[7]_GT_5_GT_"]
    {
        assert_eq!(found(&format!("{before}Sheet.5!Connections.X1")).last(), Some(&(Some(5), "X1")), "{before}");
        assert_eq!(found(&format!("{before}Connections.X1")).last(), Some(&(None, "X1")), "{before}");
    }
    for longer in
        ["Cost_GT_", "A5_GT_", "Sheet.5_GT_", "é5_GT_", "Cost_GT_5_GT_", "Sheet.5_GT_5_GT_", "Prop._GT_", "Width_GT_.5_GT_", "5 GT Width_GT_"]
    {
        assert_eq!(found(&format!("{longer}Connections.X1")), [], "{longer}");
    }
}

#[test]
fn a_quote_in_an_index_written_bare_hides_no_reference_after_it() {
    for before in ["Pages[Bob's plan]!PageWidth", "Masters[6\" door]!Width", "Pages['Bob''s']!PageWidth", "'My Door'!Prop[it's]"] {
        assert_eq!(found(&format!("{before}+Connections.X2")), [(None, "X2")], "{before}");
    }
    // What stands in an index is a name, and a renumbering leaves it.
    assert_eq!(found("Pages[a+Connections.X1]!PageWidth"), []);
}

#[test]
fn a_long_text_of_operators_brackets_or_quotes_is_read_in_one_pass() {
    for piece in ["_GT_", "5_GT_", "[", "['", "\u{a0}", "_GT_Connections["] {
        let text = piece.repeat(MAX_SOURCE_BYTES / piece.len());
        let mut budget = STEPS;
        assert_eq!(find(&text, CONNECTIONS, &mut budget), Ok(Vec::new()), "{piece}");
        assert_eq!(STEPS - budget, text.len(), "{piece}: each byte is passed over once");
    }
}

fn operand() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "Width",
        "5",
        "5 IN",
        "5 SQ. IN",
        "5 HA.",
        "12.5USD",
        "1.5",
        ".5",
        "10°15'",
        "10°15'30\"",
        "\"Connections.X9\"",
        "'Connections.X9'!Width",
        "Connections.X1",
        "Connections.DirX[7]",
        "Connections.Row_3.X",
        "Sheet.5!Connections.Y2",
        "Sheet.6!Connections.X",
        "Pages[Bob's]!PageWidth",
        "Masters[6\" door]!Width",
        "Pages[A]!Connections.X1",
        "Door!Connections.X1",
        "MAX(Connections.X3,1)",
    ])
}

fn blank() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["", "", " ", "\t", "\n", "\u{a0}", "\u{2003}", "\u{3000}"])
}

fn operator() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["+", "&", ">=", "_GT_", "_ne_", " GT "])
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2048, ..ProptestConfig::default() })]

    /// Operands joined by any operator, with any white space round it or none: the scan finds the rows the parser reads, all of them and no others, but where an operator is a part of a
    /// name that holds blanks.
    #[test]
    fn the_scan_finds_the_rows_the_parser_reads(first in operand(), rest in prop::collection::vec((blank(), operator(), blank(), operand()), 0..6)) {
        let mut source = first.to_owned();
        for (before, operator, after, operand) in rest {
            source.extend([before, operator, after, operand]);
        }
        if let Some(read) = parsed(&source).filter(|_| !names_hold_blanks(&source)) {
            prop_assert_eq!(scanned(&source), read, "{:?}", source);
        }
    }
}
