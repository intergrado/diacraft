use diacraft_testkit::build::{DocBuilder, PageBuilder};
use serde_json::json;

use super::*;

/// A drawing of the foreground pages 1 and 2 and the background page 5.
fn drawing() -> Document {
    DocBuilder::new().page(1, PageBuilder::new()).page(2, PageBuilder::new()).page(5, PageBuilder::new().background()).build()
}

/// The drawing with `record` in the row of the choices, as a file may hold it.
fn keeping(record: &str) -> Document {
    let mut doc = drawing();
    let addr = CellAddr::in_row("User", None, RowKey::name(ROW), "Value");
    doc.write_cell(&SheetRef::Document, &addr, CellEdit::Cell(Cell::text_constant(record)), WriteOrigin::Drawing).unwrap();
    doc
}

/// Every choice made, each other than its default.
fn every_choice() -> Options {
    Options {
        title: Some("Orders — \"new\"\nones".to_owned()),
        subtitle: Some(String::new()),
        pages: Some(Pages::These(vec![2, 5])),
        kinds: Some(Kinds { activities: true, gateways: false, events: true, data: false }),
        order: Some(Order::Name),
        landscape: Some(false),
        annotations: Some(false),
        black_and_white: Some(true),
        unused_resources: Some(false),
        contents: Some(false),
        shape_data: Some(false),
        paper: Some(Paper::Letter),
    }
}

/// The text of the row that keeps the choices.
fn record(doc: &Document) -> String {
    let section = doc.sheet.section(&SectionKey::new("User", None)).unwrap();
    section.row(&RowKey::name(ROW)).unwrap().cells.get("Value").unwrap().value.as_ref().unwrap().text().to_owned()
}

#[test]
fn what_is_kept_is_read_back_and_keeping_the_same_changes_nothing() {
    let mut doc = drawing();
    assert_eq!(Options::saved(&doc), Options::default(), "a drawing keeps no choice of its own accord");
    assert!(!Options::default().write(&mut doc).unwrap(), "no choice to keep and none kept");
    let all = every_choice();
    assert!(all.write(&mut doc).unwrap());
    assert_eq!(Options::saved(&doc), all);
    assert!(!all.write(&mut doc).unwrap(), "the same again");
    let one = Options { order: Some(Order::Drawing), pages: Some(Pages::All), paper: Some(Paper::A4), ..Options::default() };
    assert!(one.write(&mut doc).unwrap());
    assert_eq!(Options::saved(&doc), one, "the others are taken back");
    assert_eq!(serde_json::from_str::<Value>(&record(&doc)).unwrap(), json!({"v": 1, "order": "drawing", "pages": "all", "paper": "a4"}));
    assert!(Options::default().write(&mut doc).unwrap());
    assert_eq!(Options::saved(&doc), Options::default());
}

#[test]
fn a_record_that_is_too_long_or_no_json_object_counts_as_none() {
    let of_length = |bytes: usize| {
        let head = "{\"v\":1,\"order\":\"name\",\"x\":\"";
        format!("{head}{}\"}}", "a".repeat(bytes - head.len() - 2))
    };
    let kept = Options { order: Some(Order::Name), ..Options::default() };
    assert_eq!(of_length(MAX_RECORD_BYTES).len(), MAX_RECORD_BYTES);
    assert_eq!(Options::saved(&keeping(&of_length(MAX_RECORD_BYTES))), kept, "as long as a record may be");
    for record in
        [of_length(MAX_RECORD_BYTES + 1), of_length(65 * 1024), "order=name".to_owned(), "[\"order\"]".to_owned(), "7".to_owned(), String::new()]
    {
        assert_eq!(Options::saved(&keeping(&record)), Options::default(), "{record:.40}");
    }
    let deep = format!("{{\"order\":\"name\",\"x\":{}{}}}", "[".repeat(10_000), "]".repeat(10_000));
    assert_eq!(Options::saved(&keeping(&deep)), Options::default(), "deeper than the reader of JSON goes");
}

#[test]
fn in_a_good_record_what_is_not_known_not_taken_or_gone_is_passed_over() {
    let record = json!({
        "v": 9, "later": {"a": [1]}, "order": "sideways", "paper": "A4", "landscape": "no", "annotations": false, "title": "x".repeat(501), "subtitle": "x".repeat(500),
        "kinds": ["events", "people"], "pages": [99, 2, "2", -1, 2.5, 1, 1, 4_294_967_297_u64],
    });
    let wanted = Options { annotations: Some(false), subtitle: Some("x".repeat(500)), pages: Some(Pages::These(vec![1, 2])), ..Options::default() };
    assert_eq!(Options::saved(&keeping(&record.to_string())), wanted);
    for pages in [json!([99]), json!([]), json!("some"), json!(1), json!(null)] {
        let kept = Options::saved(&keeping(&json!({"pages": pages, "order": "name"}).to_string()));
        assert_eq!(kept, Options { order: Some(Order::Name), ..Options::default() }, "{pages}");
    }
}

#[test]
fn a_choice_is_refused_in_words_and_then_changes_nothing() {
    let doc = drawing();
    let mut options = every_choice();
    for (choice, value, words) in [
        ("order", json!("sideways"), "The choice \"order\" takes \"flow\", \"name\" or \"drawing\"."),
        ("title", json!("x".repeat(501)), "The choice \"title\" takes a text of at most 500 characters."),
        ("pages", json!([1, 99]), "The choice \"pages\" takes \"all\" or a list of the ids of pages of the drawing."),
        ("pages", json!([]), "The choice \"pages\" takes \"all\" or a list of the ids of pages of the drawing."),
        ("kinds", json!("events"), "The choice \"kinds\" takes a list of \"activities\", \"gateways\", \"events\" and \"data\"."),
        ("paper", json!("a5"), "The choice \"paper\" takes \"a4\" or \"letter\"."),
        ("contents", json!(1), "The choice \"contents\" takes true or false."),
        ("logo", json!(true), "A process document has no choice \"logo\"."),
    ] {
        let refused = options.take(&doc, choice, &value).unwrap_err();
        assert!(refused.bad_params);
        assert_eq!(refused.message, words);
    }
    assert!(options.take(&doc, &"k".repeat(1_000), &json!(true)).unwrap_err().message.len() < 200, "a long key is cut");
    assert_eq!(options, every_choice());
}

#[test]
fn every_choice_is_taken_as_it_is_given_out_and_null_takes_it_back() {
    let doc = drawing();
    let (all, mut taken) = (every_choice(), Options::default());
    let given = all.to_json();
    assert_eq!(given.len(), 12);
    for (choice, value) in &given {
        taken.take(&doc, choice, value).unwrap();
    }
    assert_eq!(taken, all);
    for choice in given.keys() {
        taken.take(&doc, choice, &Value::Null).unwrap();
    }
    assert_eq!(taken, Options::default());
    taken.take(&doc, "kinds", &json!([])).unwrap();
    assert_eq!(taken.settled().kinds, Kinds { activities: false, gateways: false, events: false, data: false }, "no kind at all is a choice too");
}

#[test]
fn a_choice_given_comes_before_one_kept_and_that_before_the_default() {
    let mut doc = drawing();
    let given = Options { order: Some(Order::Drawing), ..Options::default() };
    let kept = Options { order: Some(Order::Name), landscape: Some(false), ..Options::default() };
    let laid = given.over(kept).over(Options::defaults(&doc));
    assert_eq!((laid.order, laid.landscape, laid.contents), (Some(Order::Drawing), Some(false), Some(true)));
    assert_eq!(Options::defaults(&doc).settled(), Options::default().settled());
    assert_eq!(laid.paper, Some(Paper::Letter));
    let addr = CellAddr::direct("DrawingScale");
    doc.write_cell(&SheetRef::Page(1), &addr, CellEdit::Cell(Cell::number(1.0).with_unit("MM")), WriteOrigin::Drawing).unwrap();
    assert_eq!(Options::defaults(&doc).paper, Some(Paper::A4), "a drawing in millimetres");
}

#[test]
fn a_record_past_the_limit_is_refused_and_the_one_before_it_stays() {
    let mut doc = drawing();
    let kept = Options { order: Some(Order::Name), ..Options::default() };
    kept.write(&mut doc).unwrap();
    let long = Options { pages: Some(Pages::These((1_000_000..1_010_000).collect())), ..Options::default() };
    let refused = long.write(&mut doc).unwrap_err();
    assert_eq!(refused.message, "The choices take more than 64 KiB, the most a drawing keeps of them.");
    assert_eq!(Options::saved(&doc), kept);
}
