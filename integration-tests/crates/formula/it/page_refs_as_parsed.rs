//! `page_index_spans` reads the text of a formula and makes no tree. Here it is held to the parser, which reads every `Pages[...]` of a formula it can parse.

use diacraft_formula::{Index, MAX_SOURCE_BYTES, page_index_spans, qualifier_chains, reference_spans};
use proptest::prelude::*;

/// Where the index of each `Pages[...]` that begins a path starts and what it names, as the parser reads the text; `None` for a text that does not parse.
fn parsed(source: &str) -> Option<Vec<(usize, Index)>> {
    let (chains, references) = (qualifier_chains(source).ok()?, reference_spans(source).ok()?);
    let qualifiers = chains.iter().flatten().flatten().map(|q| (&q.path, &q.segments));
    let targets = references.iter().map(|r| (&r.reference.path, &r.segments));
    let mut all: Vec<(usize, Index)> = qualifiers
        .chain(targets)
        .filter_map(|(path, places)| {
            let (segment, place) = (path.first()?, places.first()?);
            let is_pages = source.get(place.name.clone())?.eq_ignore_ascii_case("pages");
            Some((place.name.end + 1, segment.index.clone().filter(|_| is_pages)?))
        })
        .collect();
    all.sort_by_key(|(at, _)| *at);
    Some(all)
}

fn scanned(source: &str) -> Vec<(usize, Index)> {
    page_index_spans(source).into_iter().map(|s| (s.inside.start, s.index)).collect()
}

/// The names the pages of `source` are given, by the scan, which must be what the parser reads.
fn names(source: &str) -> Vec<String> {
    let found = scanned(source);
    assert_eq!(Some(&found), parsed(source).as_ref(), "{source}");
    found
        .into_iter()
        .map(|(_, index)| match index {
            Index::Name(name) => name.to_string(),
            Index::Number(number) => number.to_string(),
        })
        .collect()
}

#[test]
fn a_qualifier_right_after_an_operator_in_underscores_is_found() {
    for before in ["Width _GT_", "5_GT_", "5 IN_ge_", "1.5_LT_", "2C4_LE_", "12.5USD_le_", "3 IN^2_EQ_", "(Width)_EQ_", "10°_NE_", "10°15'_NE_"] {
        assert_eq!(names(&format!("{before}Pages[A]!Sheet.1!Width")), ["A"], "{before}");
    }
    // Numbers and operators that stand together are read back to the first of them.
    for before in
        ["Width _GT_5_GT_", "5_GT_1.5_LT_", "Width _GT_.5_GT_", "Width _GT_5 IN_GT_", "5 SQ. IN_GT_", "5 HA._GT_", "Connections.DirX[7]_GT_5_GT_"]
    {
        assert_eq!(names(&format!("{before}Pages[A]!Sheet.1!Width")), ["A"], "{before}");
    }
    // A name runs on through the letters of an operator, after a point too.
    for longer in ["Cost_GT_", "A5_GT_", "Sheet.5_GT_", "Door.7.5_GT_", "Prop.Cost_GT_", "é5_GT_", "x_GT", "x_ZZ_"] {
        assert_eq!(names(&format!("{longer}Pages[A]!Width")), [""; 0], "{longer}");
    }
    for longer in ["Cost_GT_5_GT_", "Sheet.5_GT_5_GT_", "Prop._GT_", "Width_GT_.5_GT_", "5 GT Width_GT_"] {
        assert_eq!(names(&format!("{longer}Pages[A]!Width")), [""; 0], "{longer}");
    }
}

#[test]
fn a_quote_in_an_index_written_bare_hides_no_qualifier_after_it() {
    for before in ["Masters[Don't]!Width", "Masters[6\" door]!Width", "Masters['Don''t']!Width", "Masters['6\" door']!Width", "MyPages[it's]!Width"] {
        assert_eq!(names(&format!("{before}+Pages[A]!Width")), ["A"], "{before}");
    }
    assert_eq!(names("Pages[Bob's]!PageWidth+Pages[6\" plan]!PageWidth+Pages[A]!PageWidth"), ["Bob's", "6\" plan", "A"]);
    // What stands in an index is its name, whatever it looks like.
    assert_eq!(names("Masters[+Pages[A]!Width"), [""; 0]);
}

#[test]
fn a_long_text_of_operators_brackets_or_quotes_is_read_in_one_pass() {
    for piece in ["_GT_", "5_GT_", "[", "['", "[''", "_GT_Pages[", "Pages[A]_GT_"] {
        let text = piece.repeat(MAX_SOURCE_BYTES / piece.len());
        assert!(page_index_spans(&text).len() <= text.len() / "Pages[A]".len(), "{piece}");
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
        "2C4",
        "10°15'",
        "10°30\"",
        "\"Pages[Q]!X\"",
        "'Pages[Q]'!Width",
        "Pages[A]!Width",
        "pages['It''s']!Sheet.9!EndY",
        "PAGES[2]!PageWidth",
        "Pages[Bob's]!PageWidth",
        "Masters[6\" door]!Width",
        "Masters[Don't]!Width",
        "ThePage!Pages[B]!Width",
        "MyPages[C]!Width",
        "Prop.Pages[D]",
        "MAX(Pages[E]!Width,1)",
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

    /// Operands joined by any operator, with any white space round it or none: the scan finds the pages the parser reads, all of them and no others.
    #[test]
    fn the_scan_finds_the_pages_the_parser_reads(first in operand(), rest in prop::collection::vec((blank(), operator(), blank(), operand()), 0..6)) {
        let mut source = first.to_owned();
        for (before, operator, after, operand) in rest {
            source.extend([before, operator, after, operand]);
        }
        if let Some(read) = parsed(&source) {
            prop_assert_eq!(scanned(&source), read, "{:?}", source);
        }
    }
}
