//! The comments Compare Drawings names. A comment on a shape that is not on the page, as one is after an ungroup, shows as the page's (`docs/commands/review.md`), so the walk
//! counts it as the page's in both drawings: a comment that did not change is no change, and one that did is told.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run};

/// Two rectangles made one group.
fn grouped() -> (Session, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 4.0, 2.0);
    let group = run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap();
    (s, u32::try_from(group).unwrap())
}

/// A group with a comment on it.
fn commented_group() -> (Session, u32) {
    let (mut s, group) = grouped();
    run(&mut s, "comment.add", json!({"id": group, "text": "Note"}));
    (s, group)
}

/// The comment that a group had, after the group was taken apart.
fn ungrouped_comment() -> Session {
    let (mut s, group) = commented_group();
    run(&mut s, "shape.ungroup", json!({"ids": [group]}));
    s
}

fn save_as(s: &mut Session, path: &str) -> Value {
    run(s, "file.save_as", json!({"path": path}))
}

/// The items of the kind `comments` of an answer of `drawing.compare`: the words of each, and what it was and is.
fn comment_items(answer: &Value) -> Vec<(String, Option<String>, Option<String>)> {
    let text = |item: &Value, key: &str| item[key].as_str().map(str::to_owned);
    answer["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["kind"] == "comments")
        .map(|item| (item["words"].as_str().unwrap().to_owned(), text(item, "was"), text(item, "now")))
        .collect()
}

/// What `comment.list` says of the drawing's comments, but for the shape each names, which a file may hold or leave out: the number, the page, the author and the text.
fn listed(s: &mut Session) -> Vec<(u64, u64, String, String)> {
    run(s, "comment.list", json!({}))["comments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (c["id"].as_u64().unwrap(), c["page"].as_u64().unwrap(), c["author"].as_str().unwrap().to_owned(), c["text"].as_str().unwrap().to_owned())
        })
        .collect()
}

#[test]
fn a_comment_of_an_ungrouped_group_is_no_change_against_the_file_just_saved() {
    let dir = Dir::new();
    for name in ["a.diacraft", "a.vsdx", "a.odg"] {
        let mut s = ungrouped_comment();
        let path = dir.path(name);
        let saved = save_as(&mut s, &path);
        // A `.diacraft` save is the model itself and has no check; the others name nothing.
        let classes = saved["checked"].get("classes").cloned().unwrap_or_else(|| json!([]));
        assert_eq!(classes, json!([]), "{name}: {saved:#}");
        let answer = run(&mut s, "drawing.compare", json!({"other": path}));
        assert_eq!(comment_items(&answer), Vec::new(), "{name}: {answer:#}");
        // The pane shows the same comment on the same page before and after.
        let mut back = opened(&path);
        assert_eq!(listed(&mut back), listed(&mut s), "{name}");
    }
}

#[test]
fn a_comment_that_an_ungroup_left_on_the_page_is_no_change_against_the_drawing_before_the_ungroup() {
    let dir = Dir::new();
    for name in ["grouped.diacraft", "grouped.vsdx", "grouped.odg"] {
        let (mut s, group) = commented_group();
        let path = dir.path(name);
        save_as(&mut s, &path);
        run(&mut s, "shape.ungroup", json!({"ids": [group]}));
        let answer = run(&mut s, "drawing.compare", json!({"other": path}));
        assert_eq!(comment_items(&answer), Vec::new(), "{name}: {answer:#}");
        // The same, with the drawing on view the older of the two.
        let answer = run(&mut s, "drawing.compare", json!({"other": path, "this_is": "older"}));
        assert_eq!(comment_items(&answer), Vec::new(), "{name}, this older: {answer:#}");
    }
}

#[test]
fn a_comment_edited_after_an_ungroup_is_told_with_its_old_and_new_words() {
    let dir = Dir::new();
    let (mut s, group) = commented_group();
    let path = dir.path("grouped.vsdx");
    save_as(&mut s, &path);
    run(&mut s, "shape.ungroup", json!({"ids": [group]}));
    let id = listed(&mut s)[0].0;
    run(&mut s, "comment.edit", json!({"comment": id, "text": "Changed"}));
    let answer = run(&mut s, "drawing.compare", json!({"other": path}));
    let found = comment_items(&answer);
    assert_eq!(found.len(), 1, "{answer:#}");
    assert_eq!((found[0].1.as_deref(), found[0].2.as_deref()), (Some("Note"), Some("Changed")), "{found:?}");
    assert!(found[0].0.starts_with("Page "), "the page's comment: {found:?}");
}

#[test]
fn a_comment_added_to_a_group_that_is_then_ungrouped_is_told_as_the_pages() {
    let dir = Dir::new();
    let (mut s, group) = grouped();
    let path = dir.path("bare.vsdx");
    save_as(&mut s, &path);
    run(&mut s, "comment.add", json!({"id": group, "text": "Note"}));
    run(&mut s, "shape.ungroup", json!({"ids": [group]}));
    let answer = run(&mut s, "drawing.compare", json!({"other": path}));
    let found = comment_items(&answer);
    assert_eq!(found.len(), 1, "{answer:#}");
    assert_eq!((found[0].1.as_deref(), found[0].2.as_deref()), (None, Some("Note")), "{found:?}");
    assert!(found[0].0.starts_with("Page "), "the page's comment: {found:?}");
}

#[test]
fn a_comment_deleted_after_an_ungroup_is_told_as_removed_from_the_page() {
    let dir = Dir::new();
    let mut s = ungrouped_comment();
    let path = dir.path("ungrouped.vsdx");
    save_as(&mut s, &path);
    let id = listed(&mut s)[0].0;
    run(&mut s, "comment.delete", json!({"comment": id}));
    let answer = run(&mut s, "drawing.compare", json!({"other": path}));
    let found = comment_items(&answer);
    assert_eq!(found.len(), 1, "{answer:#}");
    assert_eq!((found[0].1.as_deref(), found[0].2.as_deref()), (Some("Note"), None), "{found:?}");
}
