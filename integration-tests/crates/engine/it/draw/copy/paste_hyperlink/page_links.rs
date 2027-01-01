//! The links of a page itself (`docs/commands/clipboard.md`, "The links of a page"): `hyperlink.list`, `hyperlink.set` and `hyperlink.follow` with a `page` and no `id`
//! read, change and follow the rows of the `Hyperlink` section of the page's own sheet, as they do a shape's.

use diacraft_doc::{RowKey, SectionKey};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::{blank_session, run, snapshot};

/// The address and the sub-address of each link of page `page` itself.
fn goes(s: &mut Session, page: u32) -> Vec<(String, String)> {
    let listed = run(s, "hyperlink.list", json!({"page": page}));
    assert_eq!((&listed["page"], &listed["id"]), (&json!(page), &Value::Null), "the answer names no shape");
    let text = |link: &Value, key: &str| link[key].as_str().unwrap().to_owned();
    listed["links"].as_array().unwrap().iter().map(|link| (text(link, "address"), text(link, "sub_address"))).collect()
}

fn page_ids(s: &Session) -> Vec<u32> {
    doc(s).pages.iter().map(|page| page.id).collect()
}

fn pair(address: &str, sub_address: &str) -> (String, String) {
    (address.to_owned(), sub_address.to_owned())
}

fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let words = s.execute(command, &params).expect_err("refused").to_string();
    assert_eq!(snapshot(s), before, "{params}: nothing changes");
    words
}

/// A page's list is set as a shape's is: a row it names is kept, one it leaves out goes, and a link with no name is a new row. Each set is one undo step, and an empty list leaves no section.
#[test]
fn a_page_has_a_list_of_links_that_is_set_as_a_shapes_is() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0}));
    let start = snapshot(&s);
    let set = run(
        &mut s,
        "hyperlink.set",
        json!({"page": 1, "links": [{"address": "/home/a/one.txt", "description": "One"}, {"address": "https://example.org/", "default": true}], "label": "Insert Hyperlinks"}),
    );
    assert_eq!((&set["page"], &set["id"], set["links"].as_array().unwrap().len()), (&json!(1), &Value::Null, 2));
    assert_eq!(goes(&mut s, 1), [pair("/home/a/one.txt", ""), pair("https://example.org/", "")]);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Insert Hyperlinks"));
    assert_eq!(s.history().unwrap().undo_len(), start.undo_steps + 1);
    assert!(run(&mut s, "hyperlink.list", json!({"id": 1}))["links"].as_array().unwrap().is_empty(), "the shape has none of them");
    run(&mut s, "hyperlink.set", json!({"page": 1, "links": [{"name": "Row_2", "description": "Start"}, {"address": "/home/a/two.txt"}]}));
    let listed = run(&mut s, "hyperlink.list", json!({"page": 1}))["links"].clone();
    assert_eq!(
        (&listed[0]["name"], &listed[0]["address"], &listed[0]["description"]),
        (&json!("Row_2"), &json!("https://example.org/"), &json!("Start"))
    );
    assert_eq!((&listed[1]["name"], &listed[1]["address"]), (&json!("Row_3"), &json!("/home/a/two.txt")), "a name that no row had before the set");
    assert_eq!((&listed[0]["menu"], &listed[1]["menu_label"]), (&json!(0), &json!("/home/a/two.txt")), "their places and names in the menu");
    run(&mut s, "hyperlink.set", json!({"page": 1, "links": []}));
    assert!(doc(&s).page(1).unwrap().sheet.section(&SectionKey::new("Hyperlink", None)).is_none(), "a list with no link is no section");
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(s.document(), start.document.as_ref(), "each set is taken back");
}

/// A link of a page is followed as a shape's is: the default one, else the first that is not hidden, or the one named. A web address is answered, a page of the drawing is found, and a file is
/// refused in the words that say where it goes.
#[test]
fn a_link_of_a_page_is_followed_by_the_same_rules() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "Detail"}));
    let detail = page_ids(&s)[1];
    run(
        &mut s,
        "hyperlink.set",
        json!({"page": 1, "links": [{"address": "/home/a/l1.txt"}, {"address": "https://example.org/a", "default": true}, {"sub_address": "Detail"}, {"address": "javascript:alert(1)"}]}),
    );
    let go = run(&mut s, "hyperlink.follow", json!({"page": 1}));
    assert_eq!((&go["kind"], &go["url"], &go["id"], &go["link"]), (&json!("web"), &json!("https://example.org/a"), &Value::Null, &json!("Row_2")));
    let go = run(&mut s, "hyperlink.follow", json!({"page": 1, "link": "Row_3"}));
    assert_eq!((&go["kind"], &go["target_page"]), (&json!("page"), &json!(detail)));
    let words = refused(&mut s, "hyperlink.follow", json!({"page": 1, "link": "Row_1"}));
    assert!(words.contains("/home/a/l1.txt") && words.contains("a click opens no file or program"), "{words}");
    let words = refused(&mut s, "hyperlink.follow", json!({"page": 1, "link": "Row_4"}));
    assert!(words.contains("is not followed"), "{words}");
    let words = refused(&mut s, "hyperlink.follow", json!({"page": 1, "link": "Row_9"}));
    assert!(words.contains("the page has no link named"), "{words}");
    let words = refused(&mut s, "hyperlink.follow", json!({"page": detail}));
    assert!(words.contains("the page has no hyperlink"), "{words}");
}

/// The words of a refusal say "the page" for a page. With neither a shape nor a page there is nothing to ask of.
#[test]
fn a_refusal_names_the_page() {
    let mut s = blank_session();
    for (params, says) in [
        (json!({"page": 1, "links": [{"name": "Row_7", "address": "/a"}]}), "the page has no link named"),
        (json!({"page": 1, "links": (0..257).map(|n| json!({"address": format!("/{n}")})).collect::<Vec<_>>()}), "hyperlinks"),
        (json!({"page": 9, "links": []}), "9"),
        (json!({"links": []}), "missing `id`"),
    ] {
        let words = refused(&mut s, "hyperlink.set", params);
        assert!(words.contains(says), "{words}");
    }
    assert!(refused(&mut s, "hyperlink.list", json!({})).contains("missing `id`"));
}

/// The sub-address of a page's link that names a page is a reference to it, so it follows a rename. A new page takes the setup of the page it is made like and none of its links; a copy of the
/// page has them all.
#[test]
fn a_pages_links_follow_a_rename_and_stay_its_own() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "Detail"}));
    let detail = page_ids(&s)[1];
    run(&mut s, "hyperlink.set", json!({"page": 1, "links": [{"sub_address": "Detail"}, {"address": "/a"}]}));
    run(&mut s, "page.rename", json!({"id": detail, "name": "Plan"}));
    assert_eq!(goes(&mut s, 1), [pair("", "Plan"), pair("/a", "")]);
    let row = doc(&s).page(1).unwrap().sheet.section(&SectionKey::new("Hyperlink", None)).unwrap().row(&RowKey::name("Row_1")).unwrap().clone();
    assert!(row.cells.get("SubAddress").unwrap().owns_formula(), "a reference to the page, and no text");
    let before = page_ids(&s);
    let new_page = |s: &Session, known: &[u32]| page_ids(s).into_iter().find(|id| !known.contains(id)).unwrap();
    run(&mut s, "page.add", json!({"like": 1}));
    let added = new_page(&s, &before);
    assert!(goes(&mut s, added).is_empty(), "a page made like another has its setup, and not its links");
    let before = page_ids(&s);
    run(&mut s, "page.duplicate", json!({"id": 1}));
    let copy = new_page(&s, &before);
    assert_eq!(goes(&mut s, copy), [pair("", "Plan"), pair("/a", "")], "a copy of the page is the page with its links");
}
