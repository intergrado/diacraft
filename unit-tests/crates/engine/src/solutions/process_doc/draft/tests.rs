use diacraft_report::markdown;

use super::*;

/// The headings of the draft: their levels and whether they are listed.
fn headings(draft: &Draft) -> Vec<(u8, bool)> {
    let heading =
        |block: &Block| if let Block::Text { kind: TextKind::Heading { level, listed, .. }, .. } = block { Some((*level, *listed)) } else { None };
    draft.report.blocks().iter().filter_map(heading).collect()
}

/// The numbers of the report are those of its own chapters.
#[test]
fn the_headings_of_a_documentation_stand_below_its_chapter_without_a_number() {
    let mut draft = Draft::default();
    draft.chapter(3, "Enter", Anchor::new("element", &[1, 2])).unwrap();
    draft.documentation(markdown::read("# How\n\nBy hand.\n\n### In detail"), 3).unwrap();
    draft.plain_heading(2, "Notes").unwrap();
    assert_eq!(headings(&draft), [(3, true), (4, false), (6, false), (2, false)]);
    assert_eq!(draft.report.blocks().len(), 5);
}

#[test]
fn a_level_past_the_deepest_is_the_deepest() {
    let mut draft = Draft::default();
    draft.chapter(0, "Page", Anchor::new("page", &[1])).unwrap();
    draft.chapter(12, "Deep", Anchor::new("element", &[1, 2])).unwrap();
    draft.documentation(markdown::read("## Deeper"), usize::MAX).unwrap();
    assert_eq!(headings(&draft), [(1, true), (9, true), (9, false)]);
}

#[test]
fn what_documentations_lose_is_counted_over_all_of_them() {
    let mut draft = Draft::default();
    let with_links = || markdown::read("See [this](javascript:alert) and [that](https://example.org).");
    draft.documentation(with_links(), 2).unwrap();
    draft.documentation(with_links(), 2).unwrap();
    draft.documentation(markdown::plain("As typed."), 2).unwrap();
    assert_eq!((draft.links_dropped, draft.documentation_plain), (2, 1));
}

#[test]
fn a_table_is_added_only_with_a_row_and_its_first_column_names_the_rows_when_no_head_names_the_columns() {
    let mut draft = Draft::default();
    draft.table(table_of(&[1, 2], &["Name", "Kind"], Vec::new())).unwrap();
    assert_eq!(draft.report.blocks(), []);
    let row = || vec![vec![cell("Clerk"), cell("")]];
    let (with_head, without) = (table_of(&[1, 2], &["Name", "Kind"], row()), table_of(&[1, 2], &[], row()));
    assert_eq!((with_head.row_heads, with_head.header.len(), without.row_heads, without.header.len()), (false, 2, true, 0));
    assert_eq!(without.columns.iter().map(|column| column.share).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(cell("").runs, []);
    draft.table(without).unwrap();
    assert_eq!(draft.report.blocks().len(), 1);
}

#[test]
fn names_are_parted_by_commas() {
    let told = |names: &[&str]| listed(names.iter().map(|name| Run::plain(*name)).collect()).runs.into_iter().map(|run| run.text).collect::<String>();
    assert_eq!([told(&[]), told(&["Enter"]), told(&["Enter", "Pay", "End"])], ["", "Enter", "Enter, Pay, End"]);
}

#[test]
fn what_a_report_refuses_is_said_in_words() {
    let refused = Draft::default().picture(Picture { slot: 0, alt: String::new(), caption: Vec::new(), width: 0.0, height: 1.0, wide: true });
    let refused = refused.unwrap_err();
    assert!(refused.message.starts_with("The process document cannot be made: ") && !refused.bad_params, "{}", refused.message);
}
