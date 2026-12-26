use diacraft_report::{Block, Cell, Column, Link, Run, Table, TextKind};
use diacraft_svg::DataValue;
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;

fn two_pages() -> diacraft_doc::Document {
    let page =
        |name: &str| PageBuilder::new().name(name).cell("PageWidth", "4").cell("PageHeight", "3").cell("PageScale", "1").cell("DrawingScale", "1");
    DocBuilder::new().page(1, page("One")).page(2, page("Two")).build()
}

#[test]
fn a_web_page_past_its_time_bound_fails_in_words_and_writes_no_bytes() {
    let doc = two_pages();
    let request = Request { pick: Pick::All, title: "plan", details: false, text: TextMode::AsText, max_time: Duration::ZERO };
    match make(&doc, &mut diacraft_render::Renderer::new(), &request) {
        Err(Failure::Failed(why)) => assert!(why.contains("the web page took more than 0 seconds"), "{why}"),
        other => panic!("expected a failure in words, got {other:?}"),
    }
}

#[test]
fn a_web_page_with_the_default_time_bound_exports_every_page() {
    assert_eq!(MAX_EXPORT_TIME, Duration::from_secs(600));
    let doc = two_pages();
    let request = Request { pick: Pick::All, title: "plan", details: false, text: TextMode::AsText, max_time: MAX_EXPORT_TIME };
    let made = make(&doc, &mut diacraft_render::Renderer::new(), &request).expect("exports");
    assert_eq!(made.pages.len(), 2);
    let html = String::from_utf8(made.bytes).expect("UTF-8");
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert_eq!(html.matches("<section ").count(), 2);
}

#[test]
fn a_missing_page_id_is_named_in_the_order_the_caller_gave_the_ids() {
    let doc = two_pages();
    match pick_pages(&doc, Pick::Only(&[90, 80, 70])) {
        Err(Failure::Bad(why)) => assert_eq!(why, "no page has id 90"),
        other => panic!("expected a refusal naming page 90, got {other:?}"),
    }
}

#[test]
fn a_web_page_whose_drawing_met_a_bug_is_a_bug_and_not_a_page_that_could_not_be_written() {
    let bug = export_failure(&ExportError::Bug("a frame that met a bug".to_owned()), str::to_owned);
    assert_eq!(bug, Failure::Bug("drawing the page failed: a frame that met a bug".to_owned()));
    let refused = export_failure(&ExportError::NoPageSize, str::to_owned);
    assert_eq!(refused, Failure::Failed("the page has no size, so there is nothing to export".to_owned()));
}

/// A formatted value counts the letters of its runs and the addresses of its links, in a paragraph and in a table, as a text counts its letters.
#[test]
fn a_formatted_value_counts_its_letters_and_addresses() {
    let link = Run { text: "b".to_owned(), link: Link::address("https://example.org"), ..Run::default() };
    let cell = |text: &str| Cell { runs: vec![Run::plain(text)] };
    let table = Table { columns: vec![Column::default()], header: vec![cell("h")], rows: vec![vec![cell("cc")]], row_heads: false };
    let blocks = vec![Block::Text { kind: TextKind::Paragraph, runs: vec![Run::plain("See "), link] }, Block::Table(table), Block::Rule];
    let mut gathered = Gathered::default();
    let mut rows = Vec::new();
    let row = DataRow { shape: "S".to_owned(), label: "L".to_owned(), value: DataValue::Blocks(blocks) };
    assert!(walk::push_row(&mut gathered, &mut rows, row));
    assert_eq!((gathered.rows, gathered.bytes), (1, "SL".len() + "See b".len() + "https://example.org".len() + "hcc".len()));
}

/// A documentation of little text still takes room: its blocks, cells and runs are counted, and a row past the most the file may hold is left out and counted.
#[test]
fn a_formatted_value_of_empty_cells_takes_room_and_is_left_out_past_it() {
    let table = Table { columns: vec![Column::default(); 8], header: Vec::new(), rows: vec![vec![Cell::default(); 8]; 500], row_heads: false };
    let mut gathered = Gathered::default();
    let mut rows = Vec::new();
    let added = (0..1_000)
        .take_while(|_| {
            let value = DataValue::Blocks(vec![Block::Table(table.clone())]);
            walk::push_row(&mut gathered, &mut rows, DataRow { shape: "S".to_owned(), label: "L".to_owned(), value })
        })
        .count();
    assert!(added < 1_000, "{added} rows of 4,000 empty cells each");
    assert_eq!(gathered.left_out, 1);
}
