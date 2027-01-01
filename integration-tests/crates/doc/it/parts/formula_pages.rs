//! The pages of a drawing by the names a formula gives them (`FormulaPages`): what a person types, by the name of a tab, is kept with a universal name, and what is kept is shown with the name of the
//! tab. The drawings here are ones a file can hold and no command makes.

use std::sync::Arc;

use diacraft_doc::{Document, FormulaPages, Page};

/// A drawing whose pages have these names: the tab's, and the universal one where there is one.
fn drawing(pages: &[(&str, Option<&str>)]) -> Document {
    let mut doc = Document::empty();
    for (n, (tab, universal)) in pages.iter().enumerate() {
        let mut page = Page::new(u32::try_from(n).unwrap() + 1, tab);
        page.name_u = universal.map(Arc::from);
        doc.pages.push(Arc::new(page));
    }
    doc
}

/// What is kept of `typed`, and what is shown of that.
fn there_and_back(doc: &Document, typed: &str) -> (String, String) {
    let pages = FormulaPages::new(doc);
    let kept = pages.kept(typed).map_or_else(|| typed.to_owned(), |formula| formula.source.to_string());
    let shown = pages.shown(&kept).unwrap_or_else(|| kept.clone());
    (kept, shown)
}

#[test]
fn a_page_is_kept_by_its_universal_name_and_shown_by_its_tab() {
    let doc = drawing(&[("Intro", Some("Page-1")), ("Page-1", Some("Page-2")), ("2024", Some("Page-3")), ("Site", Some("7"))]);
    for (typed, kept, shown) in [
        ("Pages[Page-1]!X", "Pages[Page-2]!X", "Pages[Page-1]!X"),
        ("Pages[Intro]!X+Pages[Page-1]!X", "Pages[Page-1]!X+Pages[Page-2]!X", "Pages[Intro]!X+Pages[Page-1]!X"),
        ("Pages[Page-2]!X", "Pages[Page-2]!X", "Pages[Page-1]!X"),
        ("Pages[2024]!X", "Pages[Page-3]!X", "Pages[2024]!X"),
        ("Pages[7]!X", "Pages[7]!X", "Pages[Site]!X"),
        ("Pages[Nowhere]!X", "Pages[Nowhere]!X", "Pages[Nowhere]!X"),
        ("Masters[Intro]!X&\"Pages[Intro]\"", "Masters[Intro]!X&\"Pages[Intro]\"", "Masters[Intro]!X&\"Pages[Intro]\""),
    ] {
        assert_eq!(there_and_back(&doc, typed), (kept.to_owned(), shown.to_owned()), "{typed}");
    }
    // A text with a fault stays as it was typed, and so does one a file holds by the name its page has.
    let pages = FormulaPages::new(&doc);
    assert!(pages.kept("Pages[Page-1]!X+").is_none());
    assert_eq!(pages.shown("Pages['Nowhere']!X"), None);
    assert_eq!(FormulaPages::new(&drawing(&[("Plan", Some("Plan"))])).shown("Pages['Plan']!X"), None);
}

#[test]
fn a_page_with_no_universal_name_is_kept_by_the_name_of_its_tab() {
    let doc = drawing(&[("Plan", None), ("2024", None), ("X", None), ("Other", Some("X"))]);
    assert_eq!(there_and_back(&doc, "Pages[Plan]!X"), ("Pages[Plan]!X".to_owned(), "Pages[Plan]!X".to_owned()));
    // A number finds a page by its universal name alone, so the name of digits is in quotes.
    assert_eq!(there_and_back(&doc, "Pages[2024]!X"), ("Pages['2024']!X".to_owned(), "Pages['2024']!X".to_owned()));
    // No name reads the third page, for X is the universal name of the fourth: the formula reads that page, and says so.
    assert_eq!(there_and_back(&doc, "Pages[X]!X"), ("Pages[X]!X".to_owned(), "Pages[Other]!X".to_owned()));
}

#[test]
fn of_two_pages_with_one_name_the_first_is_typed_by_it_and_the_second_shown_by_its_universal_name() {
    let doc = drawing(&[("Plan", Some("A")), ("Plan", Some("B")), ("plan", Some("C"))]);
    for (typed, kept, shown) in [
        ("Pages[Plan]!X", "Pages[A]!X", "Pages[Plan]!X"),
        ("Pages[B]!X", "Pages[B]!X", "Pages[B]!X"),
        ("Pages[plan]!X", "Pages[C]!X", "Pages[plan]!X"),
    ] {
        assert_eq!(there_and_back(&doc, typed), (kept.to_owned(), shown.to_owned()), "{typed}");
    }
    // Two pages with one universal name: the second is read by its tab.
    let twins = drawing(&[("One", Some("U")), ("Two", Some("U"))]);
    assert_eq!(there_and_back(&twins, "Pages[Two]!X"), ("Pages[Two]!X".to_owned(), "Pages[Two]!X".to_owned()));
}

/// Counted: the pages are listed when the first formula names one, and once.
#[test]
fn five_thousand_formulas_list_the_pages_once() {
    let names: Vec<(String, String)> = (0..1_000).map(|n| (format!("Tab {n}"), format!("Page-{n}"))).collect();
    let doc = drawing(&names.iter().map(|(tab, universal)| (tab.as_str(), Some(universal.as_str()))).collect::<Vec<_>>());
    let pages = FormulaPages::new(&doc);
    diacraft_doc::work::reset();
    assert!(pages.kept("Sheet.5!Width").is_none() && pages.shown("Width*2").is_none());
    assert_eq!(diacraft_doc::work::list_reads(), 0, "a formula that names no page lists none");
    for n in 0..5_000 {
        let (typed, kept) = (format!("Pages[Tab {}]!X", n % 1_000), format!("Pages[Page-{}]!X", n % 1_000));
        assert_eq!(pages.kept(&typed).unwrap().source.to_string(), kept);
        assert_eq!(pages.shown(&kept).unwrap(), typed);
    }
    assert_eq!(diacraft_doc::work::list_reads(), 1_000);
}
