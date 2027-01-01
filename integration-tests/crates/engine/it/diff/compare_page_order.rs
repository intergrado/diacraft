//! Compare Drawings reads the order of the pages as the page tabs show them: the foreground pages, then the background pages, and not the order in which the
//! document keeps them.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The items of the kind `page_order` of an answer of `drawing.compare`.
fn moved_pages(answer: &Value) -> Vec<&Value> {
    answer["items"].as_array().unwrap().iter().filter(|item| item["kind"] == "page_order").collect()
}

/// A drawing whose background page was added before its second foreground page, so that the document keeps it between the two.
fn background_between() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"background": true}));
    run(&mut s, "page.add", json!({}));
    s
}

#[test]
fn a_background_page_added_before_a_foreground_page_has_not_changed_its_place() {
    let dir = Dir::new();
    for name in ["a.vsdx", "a.odg", "a.diacraft"] {
        let mut s = background_between();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let answer = run(&mut s, "drawing.compare", json!({"other": path}));
        assert_eq!(moved_pages(&answer), Vec::<&Value>::new(), "{name}: {answer:#}");
    }
}

#[test]
fn a_page_moved_before_another_is_told_with_the_places_the_tabs_show() {
    let dir = Dir::new();
    let mut s = background_between();
    let path = dir.path("a.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    // The second foreground page comes first: the tabs show it, then the first one, then the background page.
    let second = s.document().unwrap().numbered_pages().nth(1).map(|page| page.id).unwrap();
    run(&mut s, "page.move", json!({"id": second, "to": 0}));
    let answer = run(&mut s, "drawing.compare", json!({"other": path}));
    let moved = moved_pages(&answer);
    assert_eq!(moved.len(), 1, "{answer:#}");
    let places = (moved[0]["was"].as_str().unwrap(), moved[0]["now"].as_str().unwrap());
    assert!(places == ("1", "2") || places == ("2", "1"), "{answer:#}");
}
