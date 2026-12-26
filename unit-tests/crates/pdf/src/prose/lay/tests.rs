use diacraft_report::{Cell, TextKind};
use std::cell::Cell as Count;

use super::*;
use crate::prose::Item;
use crate::test_support::{heading, on_paper, paragraph, report, text, texts};

/// `count` paragraphs of two hundred words.
fn long(count: usize) -> Report {
    report((0..count).map(|_| paragraph(&"word ".repeat(200))).collect())
}

fn planned(report: &Report, options: &ProseOptions) -> Result<Plan, ProseError> {
    plan(report, &FontDb::bundled(), options, &|| true)
}

#[test]
fn every_text_that_is_laid_out_counts_against_the_most() {
    let mut whole = report(vec![
        paragraph("12345"),
        Block::Table(diacraft_report::Table {
            columns: vec![diacraft_report::Column::default()],
            header: vec![Cell { runs: vec![Run::plain("123")] }],
            rows: vec![vec![Cell { runs: vec![Run::plain("12")] }]],
            row_heads: false,
        }),
    ]);
    whole.title = "1234".to_owned();
    whole.facts = vec![("1".to_owned(), "12".to_owned())];
    let options = |max_text_bytes: usize| ProseOptions { max_text_bytes, ..ProseOptions::default() };
    assert!(planned(&whole, &options(17)).is_ok());
    assert_eq!(planned(&whole, &options(16)).unwrap_err(), ProseError::TooMuchText { most: 16 });
}

#[test]
fn a_report_of_more_sheets_than_allowed_is_given_up_long_before_its_end() {
    let asked = Count::new(0);
    let go_on = || {
        asked.set(asked.get() + 1);
        true
    };
    let options = ProseOptions { max_sheets: 2, ..ProseOptions::default() };
    let found = plan(&long(2_000), &FontDb::bundled(), &options, &go_on);
    assert_eq!(found.unwrap_err(), ProseError::TooManySheets { most: 2 });
    assert!(asked.get() < 40, "{} paragraphs were laid out", asked.get());
}

#[test]
fn a_plan_of_more_sheets_than_the_second_pass_may_give_gives_none() {
    let report = long(40);
    let plan = planned(&report, &ProseOptions::default()).unwrap();
    let options = ProseOptions { max_sheets: 2, ..ProseOptions::default() };
    let mut given = 0;
    let found = sheets(&report, &FontDb::bundled(), &options, &plan, &|| true, &mut |_| {
        given += 1;
        Ok(())
    });
    assert_eq!((found, given), (Err(ProseError::TooManySheets { most: 2 }), 0));
}

#[test]
fn an_answer_to_stop_ends_each_pass_within_a_sheet() {
    let report = long(100);
    let db = FontDb::bundled();
    let options = ProseOptions::default();
    let plan_of = plan(&report, &db, &options, &|| false);
    assert_eq!(plan_of.unwrap_err(), ProseError::Stopped);
    let plan = planned(&report, &options).unwrap();
    let given = Count::new(0usize);
    let found = sheets(&report, &db, &options, &plan, &|| given.get() < 3, &mut |_| {
        given.set(given.get() + 1);
        Ok(())
    });
    assert_eq!((found, given.get()), (Err(ProseError::Stopped), 3));
}

#[test]
fn a_sink_that_fails_gets_no_further_sheet() {
    let report = long(100);
    let db = FontDb::bundled();
    let options = ProseOptions::default();
    let plan = planned(&report, &options).unwrap();
    let mut given = 0;
    let found = sheets(&report, &db, &options, &plan, &|| true, &mut |_| {
        given += 1;
        Err(ProseError::Stopped)
    });
    assert_eq!((found, given), (Err(ProseError::Stopped), 1));
}

#[test]
fn a_sheet_holds_no_more_of_a_report_of_a_hundred_sheets_than_of_a_short_one() {
    let most = |count: usize| {
        let (plan, sheets) = on_paper(&long(count), &ProseOptions::default());
        let glyphs = |sheet: &Sheet| {
            texts(sheet).iter().flat_map(|text| &text.laid.lines).flat_map(|line| &line.runs).map(|run| run.glyphs.len()).sum::<usize>()
        };
        (plan.sheets, sheets.iter().map(glyphs).max().unwrap())
    };
    let ((few, short), (many, tall)) = (most(12), most(400));
    assert!(few > 1 && many > 60, "{few} and {many} sheets");
    assert!(tall <= short + short / 10, "{tall} glyphs on a sheet against {short}");
}

#[test]
fn a_paragraph_that_goes_on_over_sheets_loses_no_line() {
    let words: Vec<String> = (0..20_000).map(|word| format!("w{word}")).collect();
    let (_, sheets) = on_paper(&report(vec![paragraph(&words.join(" "))]), &ProseOptions::default());
    let shown: Vec<String> = sheets.iter().flat_map(texts).filter(|text| text.tag.block == 0).flat_map(|text| text.lines).collect();
    assert_eq!(shown.join(" "), words.join(" "));
}

#[test]
fn a_name_that_two_headings_have_is_the_place_of_the_first() {
    let own = text(TextKind::Heading { level: 2, anchor: Some(Anchor::new("own", &[])), listed: false }, "Own");
    let (plan, sheets) = on_paper(&report(vec![paragraph("Words."), heading(1, "One", 1), own, heading(1, "Two", 1)]), &ProseOptions::default());
    assert_eq!(plan.places.len(), 2);
    let place = plan.places[&Anchor::new("h", &[1])];
    assert_eq!((place.sheet, place.y), (3, 0.8), "after the contents and the words");
    let own = plan.places[&Anchor::new("own", &[])];
    let arrives = sheets[2].items.iter().find_map(|item| match item {
        Item::Destination { anchor, y } if anchor.as_str() == "own" => Some(*y),
        _ => None,
    });
    assert_eq!((own.sheet, Some(own.y)), (3, arrives), "a heading that is not listed has a place too");
}
