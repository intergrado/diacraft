use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use super::*;
use crate::Session;
use crate::tally::draw as tally;

/// A shape with the text `text`, one of a pair with the shape that `twin` names.
fn paired(id: u32, twin: &str, text: &str) -> ShapeBuilder {
    ShapeBuilder::new(id).row_cell("User", None, RowKey::name("DiaCraftTwin"), "Value", twin).text(text)
}

/// The shapes 1 of the pages 2 and 1, in this order, which are a pair, with these texts.
fn pair(first: ShapeBuilder, second: ShapeBuilder) -> Document {
    DocBuilder::new().page(2, PageBuilder::new().name("Two").shape(first)).page(1, PageBuilder::new().name("One").shape(second)).build()
}

fn text(doc: &Document, page: u32, id: u32) -> String {
    crate::draw::shown_text_view(doc, page, id).unwrap().chars
}

/// What the rule makes of the step from `before` to `now`: the texts of the shapes 1 of the pages 2 and 1, and the words.
fn followed(before: &Document, mut now: Document) -> ([String; 2], Vec<String>) {
    let said = follow(&mut now, before).unwrap();
    ([text(&now, 2, 1), text(&now, 1, 1)], said)
}

#[test]
fn the_other_shape_gets_the_text_whichever_was_edited() {
    let of = |first: &str, second: &str| pair(paired(1, "1/1", first), paired(1, "2/1", second));
    let before = of("a", "a");
    assert_eq!(followed(&before, of("b", "a")), (["b", "b"].map(str::to_owned), Vec::new()));
    assert_eq!(followed(&before, of("a", "b")), (["b", "b"].map(str::to_owned), Vec::new()));
    assert_eq!(followed(&before, of("", "a")), (["", ""].map(str::to_owned), Vec::new()));
}

#[test]
fn where_one_step_changed_both_the_page_that_comes_first_gives_its_text_and_on_one_page_the_lower_id() {
    let of = |first: &str, second: &str| pair(paired(1, "1/1", first), paired(1, "2/1", second));
    assert_eq!(followed(&of("a", "b"), of("c", "d")).0, ["c", "c"], "page 2 is the first tab");
    let on_one_page =
        |high: &str, low: &str| DocBuilder::new().page(1, PageBuilder::new().shape(paired(7, "1/3", high)).shape(paired(3, "1/7", low))).build();
    let mut now = on_one_page("c", "d");
    follow(&mut now, &on_one_page("a", "b")).unwrap();
    assert_eq!((text(&now, 1, 3), text(&now, 1, 7)), ("d".to_owned(), "d".to_owned()));
}

#[test]
fn the_text_takes_the_format_the_other_one_starts_with() {
    let parts = |parts: Vec<TextPart>| in_own_look(&parts, "new");
    let new = || TextPart::Chars("new".into());
    let old = |text: &str| TextPart::Chars(text.into());
    assert_eq!(parts(Vec::new()), [new()]);
    let two_runs = vec![TextPart::Cp(3), TextPart::Pp(1), old("a"), TextPart::Cp(4), old("b")];
    assert_eq!(parts(two_runs), [TextPart::Cp(3), TextPart::Pp(1), new()]);
    let after_an_empty_run = vec![TextPart::Cp(3), old(""), TextPart::Cp(4), old("b")];
    assert_eq!(parts(after_an_empty_run), [TextPart::Cp(4), new()]);
    let field_first = vec![TextPart::Tp(2), TextPart::Fld { ix: 0, text: "7".into() }, TextPart::Cp(4), old("b")];
    assert_eq!(parts(field_first), [TextPart::Tp(2), new()]);
    assert_eq!(in_own_look(&[TextPart::Cp(3), old("a")], ""), [TextPart::Cp(3)]);
}

#[test]
fn a_locked_shape_keeps_its_text_and_the_words_name_its_page_once() {
    let of = |text: &str| {
        let locked = |id: u32| paired(id, &format!("2/{id}"), "a").cell("LockTextEdit", "1");
        let free = |id: u32| paired(id, &format!("1/{id}"), text);
        DocBuilder::new()
            .page(2, PageBuilder::new().name("Two").shape(free(1)).shape(free(2)))
            .page(1, PageBuilder::new().name("One").shape(locked(1)).shape(locked(2)))
            .build()
    };
    let (texts, said) = followed(&of("a"), of("b"));
    assert_eq!(texts, ["b", "a"]);
    assert_eq!(said, ["The matching reference on One is locked, so its text was not changed."]);
    assert!(is_about_a_lock(&said[0]));
    assert_eq!(followed(&of("b"), of("a")), (["a", "a"].map(str::to_owned), Vec::new()), "a text that is the same already needs no words");
}

#[test]
fn a_guide_and_a_text_no_command_may_write_are_left_alone() {
    let of = |text: &str| pair(paired(1, "1/1", text), paired(1, "2/1", "a"));
    assert_eq!(followed(&of("a"), of("b\u{1}")).0, ["b\u{1}", "a"]);
    let guide = |text: &str| pair(paired(1, "1/1", text), paired(1, "2/1", "a").kind(ShapeType::Guide));
    assert_eq!(followed(&guide("a"), guide("b")).0, ["b", "a"]);
}

/// The shapes 1 to `count` of page 1 and those of page 2, each a pair with the one of its `ID`, or in no pair.
fn many(count: u32, in_pairs: bool) -> Document {
    let page = |other: u32| {
        (1..=count).fold(PageBuilder::new(), |page, id| {
            let shape = if in_pairs { paired(id, &format!("{other}/{id}"), "Go") } else { ShapeBuilder::new(id).text("Go") };
            page.shape(shape)
        })
    };
    DocBuilder::new().page(1, page(2)).page(2, page(1)).build()
}

#[test]
fn five_thousand_pairs_changed_by_one_replacement_are_looked_up_once_for_each_pair() {
    let mut s = Session::with_test_document(many(5_000, true)).unwrap();
    tally::reset();
    let answer = s.execute("edit.replace", &json!({"what": "Go", "with": "Turn", "scope": "all"})).unwrap();
    assert_eq!(answer["replaced"], 10_000, "{answer}");
    assert_eq!((tally::twins_looked_up(), tally::twin_indexes_made()), (5_000, 0));
    assert_eq!((text(s.document().unwrap(), 1, 5_000), text(s.document().unwrap(), 2, 1)), ("Turn".to_owned(), "Turn".to_owned()));
}

#[test]
fn five_thousand_pairs_of_which_one_side_changed_are_looked_up_once_for_each_shape() {
    let before = many(5_000, true);
    let mut now = before.clone();
    for place in 0..5_000 {
        let shape = shape_mut(&mut now, 1, &[place]).unwrap();
        shape.text = Some(Arc::new(diacraft_doc::Text { parts: vec![TextPart::Chars("Turn".into())], ..Default::default() }));
    }
    tally::reset();
    assert_eq!(follow(&mut now, &before).unwrap(), Vec::<String>::new());
    assert_eq!((tally::twins_looked_up(), tally::twin_indexes_made()), (5_000, 0));
    assert!((1..=5_000).all(|id| text(&now, 2, id) == "Turn"));
}

#[test]
fn a_drawing_with_no_pair_is_looked_up_for_nothing() {
    let mut s = Session::with_test_document(many(200, false)).unwrap();
    tally::reset();
    s.execute("edit.replace", &json!({"what": "Go", "with": "Turn", "scope": "all"})).unwrap();
    assert_eq!((tally::twins_looked_up(), tally::twin_indexes_made()), (0, 0));
}

#[test]
fn a_pair_whose_text_did_not_change_is_looked_up_for_nothing() {
    let mut s = Session::with_test_document(many(3, true)).unwrap();
    tally::reset();
    s.execute("text.format", &json!({"page": 1, "ids": [1], "bold": true})).unwrap();
    assert_eq!(tally::twins_looked_up(), 0);
}
