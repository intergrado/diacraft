//! The own sheet of another page or of a master is named in full, `Pages[Plan]!ThePage!PageWidth` and `Pages[Plan]!ThePage!PAGENAME()` (`page_cells_in_full`): what is rewritten, what is
//! not, and that nothing else of the text changes.

use diacraft_formula::{
    MAX_NODES, MAX_SOURCE_BYTES, Qualifier, QualifierChain, Segment, mentions_pages, page_cells_in_full, parse, print, qualifier_chains,
    reference_spans,
};
use proptest::prelude::*;

/// The text in full, `None` when it stands as it is.
fn full(source: &str) -> Option<String> {
    page_cells_in_full(source).map(|formula| formula.source.to_string())
}

#[test]
fn a_cell_of_the_own_sheet_of_a_page_or_a_master_and_a_call_on_it_are_named_through_the_page() {
    for (short, want) in [
        ("Pages[Plan]!PageWidth", "Pages[Plan]!ThePage!PageWidth"),
        ("=Pages[Plan]!PageWidth*2", "=Pages[Plan]!ThePage!PageWidth*2"),
        ("pages[2]!User.Total.Prompt", "pages[2]!ThePage!User.Total.Prompt"),
        ("PAGES['It''s [1]']!Prop.Cost", "PAGES['It''s [1]']!ThePage!Prop.Cost"),
        ("'Pages'[Plan]!PageWidth", "'Pages'[Plan]!ThePage!PageWidth"),
        ("Pages[Plan]!'PageWidth'", "Pages[Plan]!ThePage!'PageWidth'"),
        ("Pages[ Plan ] !\u{a0} PageWidth", "Pages[ Plan ] !\u{a0} ThePage!PageWidth"),
        ("Pages[Plan]!Scratch.X[3]", "Pages[Plan]!ThePage!Scratch.X[3]"),
        // The last page named is the one the cell is of.
        ("Pages[A]!Pages[B]!PageWidth", "Pages[A]!Pages[B]!ThePage!PageWidth"),
        (
            "MAX(Pages[A]!PageWidth,Pages[B]!ThePage!PageWidth,Pages[C]!X)",
            "MAX(Pages[A]!ThePage!PageWidth,Pages[B]!ThePage!PageWidth,Pages[C]!ThePage!X)",
        ),
        // A reference inside the call that finds the sheet of another one, which begins before it and ends after it.
        ("SHEETREF(Pages[A]!X)!Pages[B]!Y", "SHEETREF(Pages[A]!ThePage!X)!Pages[B]!ThePage!Y"),
        ("\"Pages[A]!X\"&Pages[A]!X", "\"Pages[A]!X\"&Pages[A]!ThePage!X"),
        ("Pages[Büro]!Prop.Größe+1", "Pages[Büro]!ThePage!Prop.Größe+1"),
        // One rule for a page and a master, a cell and a call.
        ("Masters[Door]!PageWidth", "Masters[Door]!ThePage!PageWidth"),
        ("masters['Old Meter']!User.Rate*2", "masters['Old Meter']!ThePage!User.Rate*2"),
        ("Pages[Plan]!PAGENAME()", "Pages[Plan]!ThePage!PAGENAME()"),
        ("Pages[Plan] ! PAGENAME ()&\"/Door\"", "Pages[Plan] ! ThePage!PAGENAME ()&\"/Door\""),
        ("Masters[Door]!MASTERNAME(750)", "Masters[Door]!ThePage!MASTERNAME(750)"),
        ("MAX(Pages[A]!F(Pages[B]!X,Masters[C]!G()))", "MAX(Pages[A]!ThePage!F(Pages[B]!ThePage!X,Masters[C]!ThePage!G()))"),
        // A call that finds the sheet of what follows it is read on the page's own sheet, too.
        ("Pages[A]!SHEETREF()!Width", "Pages[A]!ThePage!SHEETREF()!Width"),
        ("Pages[Bob's plan]!PageWidth", "Pages[Bob's plan]!ThePage!PageWidth"),
    ] {
        assert!(parse(short).is_parsed(), "{short}");
        assert_eq!(full(short).as_deref(), Some(want), "{short}");
        assert_eq!(full(want), None, "{want} is in full already");
    }
}

#[test]
fn a_shape_of_a_page_or_a_master_and_a_formula_in_full_stand_as_they_are() {
    for source in [
        "PageWidth",
        "ThePage!PageWidth",
        "Pages[Plan]!ThePage!PageWidth",
        "Pages[Plan]!thepage!PageWidth",
        "Pages[Plan]!Sheet.5!Width",
        "Pages[Plan]!Door!Width",
        "Pages[Plan]!'Left door'!Width",
        "Pages[Plan]!Big disc.8!Width",
        "Pages[Plan]!Sheet.5!NAME()",
        "Pages[Plan]!ThePage!PAGENAME()&\"/Door\"",
        "Masters[Door]!ThePage!PageWidth",
        "Masters[Door]!Sheet.5!Width",
        "ThePage!PAGENAME()",
        "Masters!PageWidth",
        "TheDoc!User.Pages[2]",
        "Pages!PageWidth",
        "Prop.Pages[2]",
        "MyPages[A]!PageWidth",
        "'Pages[A]'!Width",
        "\"Pages[A]!PageWidth\"",
        // No formula, so there is no reference to name in full.
        "Pages[A]!PageWidth+",
        "Pages[A!PageWidth",
        "Pages[]!PageWidth",
        "",
    ] {
        assert_eq!(full(source), None, "{source}");
    }
}

#[test]
fn a_text_past_a_limit_in_full_stands_as_it_is() {
    // Sixteen qualifiers are the most a cell takes, and the full form has one more.
    let deep = |pages: usize| format!("{}PageWidth", "Pages[A]!".repeat(pages));
    assert_eq!(full(&deep(15)), Some(format!("{}ThePage!PageWidth", "Pages[A]!".repeat(15))));
    assert!(parse(&deep(16)).is_parsed());
    assert_eq!(full(&deep(16)), None);
    // A text as long as one may be, and one of as many parts.
    let long = format!("Pages[A]!X&\"{}\"", "a".repeat(MAX_SOURCE_BYTES - 13));
    assert!(long.len() == MAX_SOURCE_BYTES && parse(&long).is_parsed());
    assert_eq!(full(&long), None);
    let list = |cells: usize| format!("SUM({})", vec!["Pages[A]!X"; cells].join(","));
    let each = parse(&list(2)).node_count() - parse(&list(1)).node_count();
    let most = (MAX_NODES - 2) / each;
    assert!(parse(&list(most)).is_parsed());
    assert_eq!(full(&list(most)), None);
    assert_eq!(full(&list(1_000)), Some(list(1_000).replace("!X", "!ThePage!X")));
}

#[test]
fn a_formula_that_names_no_page_is_not_read() {
    for source in ["Pages[A]!X", "pAgEs[2]", "'Pages'[A]!X", "é+PAGES['A']!X"] {
        assert!(mentions_pages(source), "{source}");
    }
    for source in ["", "Pages", "Pages ", "Pages!X", "ThePage!PageWidth", "Page[A]", "Sheet.5!Width"] {
        assert!(!mentions_pages(source), "{source}");
    }
}

/// A piece of a formula: a reference with some page before it or none, and what joins it to the next.
fn piece() -> impl Strategy<Value = String> {
    let page = prop::sample::select(vec![
        "",
        "Pages[A]!",
        "Pages[ B ]! ",
        "pages['It''s']!",
        "Pages[2]!ThePage!",
        "Pages[A]!Sheet.5!",
        "Pages[A]!Pages[B]!",
        "Masters[M]!",
        "TheDoc!",
    ]);
    let cell = prop::sample::select(vec!["PageWidth", "User.Row", "Prop.X[2]", "'Left door'", "PAGENAME()", "F(Pages[A]!X)", "F(1)!Width", "Größe"]);
    (page, cell).prop_map(|(page, cell)| format!("{page}{cell}"))
}

fn is_a_page(path: &[Segment]) -> bool {
    matches!(path, [word] if word.index.is_some() && ["Pages", "Masters"].iter().any(|list| word.name.eq_ignore_ascii_case(list)))
}

/// How many pages and masters of `chain` have a cell or a call right after them, which is read on their own sheet.
fn short_places(chain: &QualifierChain) -> usize {
    let after = |at: usize| chain.get(at + 1);
    chain
        .iter()
        .enumerate()
        .filter(|(at, one)| matches!(after(*at), None | Some(None)) && one.as_ref().is_some_and(|one| is_a_page(&one.path)))
        .count()
}

/// The qualifiers that are paths. One that is a call holds references of its own, which are among the spans: only its place is kept.
fn paths(qualifiers: &[Qualifier]) -> Vec<Option<Vec<Segment>>> {
    let path = |qualifier: &Qualifier| if let Qualifier::Path(path) = qualifier { Some(path.clone()) } else { None };
    qualifiers.iter().map(path).collect()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2_048, ..ProptestConfig::default() })]

    /// The full form names the same cells, each through its page's own sheet, and is the text as it was with `ThePage!` put in.
    #[test]
    fn the_full_form_reads_as_the_same_references_through_the_page(
        pieces in prop::collection::vec(piece(), 1..6),
        joined in prop::sample::select(vec!["+", " & ", " GT ", "*"]),
    ) {
        let source = pieces.join(joined);
        let Ok(before) = reference_spans(&source) else { return Ok(()) };
        let page = |q: &Qualifier| matches!(q, Qualifier::Path(p) if is_a_page(p));
        let short: usize = qualifier_chains(&source).unwrap().iter().map(short_places).sum();
        let Some(formula) = page_cells_in_full(&source) else {
            prop_assert_eq!(short, 0, "{}", source);
            return Ok(());
        };
        prop_assert_eq!(formula.source.len(), source.len() + short * "ThePage!".len());
        let after = reference_spans(&formula.source).unwrap();
        prop_assert_eq!(before.len(), after.len());
        for (was, is) in before.iter().zip(&after) {
            let mut want = Vec::new();
            for (at, one) in was.reference.qualifiers.iter().enumerate() {
                want.push(one.clone());
                if page(one) && !matches!(was.reference.qualifiers.get(at + 1), Some(Qualifier::Path(_))) {
                    want.push(Qualifier::Path(vec![Segment::new("ThePage")]));
                }
            }
            prop_assert_eq!(&was.reference.path, &is.reference.path);
            prop_assert_eq!(paths(&want), paths(&is.reference.qualifiers));
        }
        prop_assert!(page_cells_in_full(&formula.source).is_none(), "once is enough: {}", formula.source);
        prop_assert!(parse(&print(formula.ast.as_ref().unwrap())).is_parsed());
    }
}
