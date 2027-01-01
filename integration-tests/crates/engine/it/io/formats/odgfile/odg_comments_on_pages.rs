//! **The comments of a drawing with more than one page in an `.odg`**: each is written under the prefixes that its own page binds, whichever other pages have comments in the file already.

use diacraft_container::xml::{self, El, Node};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_cross_fontname::with_entry;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{DRAWING, Drawing, content_of};

/// Puts a shape on the page `page` in the way `way` and gives the one to comment on; `None` for a comment on the page itself.
fn put_on(s: &mut Session, way: &str, page: u32) -> Option<u64> {
    let drop = |s: &mut Session, x: f64| {
        run(s, "shape.drop", json!({ "page": page, "stencil": "basic", "master": "rectangle", "x": x, "y": 3.0 }))["id"].as_u64().unwrap()
    };
    match way {
        "dropped" => Some(drop(s, 3.0)),
        "pasted" => {
            run(s, "edit.copy", json!({ "page": 1, "ids": [1, 2] }));
            run(s, "edit.paste", json!({ "page": page }))["ids"][0].as_u64()
        }
        "grouped" => {
            let ids = [drop(s, 3.0), drop(s, 5.0)];
            run(s, "shape.group", json!({ "page": page, "ids": ids }));
            Some(ids[1])
        }
        _ => None,
    }
}

/// The text, the page and the shape of every comment, page by page: a file holds them so, and a session in the order they were made.
fn comments_of(s: &mut Session) -> Vec<Value> {
    let list = run(s, "comment.list", json!({}))["comments"].clone();
    let mut all: Vec<Value> = list.as_array().unwrap().iter().map(|comment| json!([comment["page"], comment["text"], comment["shape"]])).collect();
    all.sort_by_key(Value::to_string);
    all
}

/// **A comment is in the file whatever page it is on and whatever pages have comments there already**: of one line and of two, on the page and on a shape that was dropped, pasted or grouped, in a new file, in a
/// save into one that holds a comment, and in one that was opened.
#[test]
fn a_comment_on_any_page_is_in_the_file_beside_those_on_others() {
    for way in ["the page", "dropped", "pasted", "grouped"] {
        for (page, other) in [(1, 2), (2, 1), (2, 2)] {
            for (at, text) in ["One line", "Two\nlines"].into_iter().enumerate() {
                for route in ["new", "saved into", "opened"] {
                    let what = format!("{way}, page {page} beside page {other}, {text:?}, {route}");
                    let dir = Dir::new();
                    let path = dir.path("a.odg");
                    let mut s = Session::isolated();
                    run(&mut s, "file.new", json!({ "units": "us" }));
                    for x in [2.0, 5.0] {
                        run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": x, "y": 8.0 }));
                    }
                    run(&mut s, "page.add", json!({}));
                    let id = put_on(&mut s, way, page);
                    run(&mut s, "comment.add", json!({ "page": other, "text": "The first" }));
                    if route != "new" {
                        run(&mut s, "file.save_as", json!({ "path": path }));
                    }
                    if route == "opened" {
                        s = opened(&path);
                    }
                    let mut params = json!({ "page": page, "text": text });
                    if let Some(id) = id {
                        params["id"] = json!(id);
                    }
                    run(&mut s, "comment.add", params);
                    let said =
                        if route == "new" { run(&mut s, "file.save_as", json!({ "path": path })) } else { run(&mut s, "file.save", json!({})) };
                    assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
                    let listed = comments_of(&mut s);
                    assert_eq!(listed.len(), 2, "{what}, case {at}");
                    assert_eq!(comments_of(&mut opened(&path)), listed, "{what}");
                }
            }
        }
    }
}

/// The document `text` as 0.2.8 wrote it: the comment of the second page stands under DiaCraft's prefix, which the page does not declare.
fn damaged(text: &str) -> String {
    let declaration = format!(" xmlns:diacraft=\"{}\"", diacraft_doc::DIACRAFT_URN);
    let (first, second) = text.split_at(text.rfind("<draw:page ").unwrap());
    assert!(second.contains(&declaration) && second.contains("<office:annotation"), "{second}");
    format!("{first}{}", second.replace(&declaration, ""))
}

/// A flat drawing of two pages with a rectangle and a comment on each, the prefix declared on the tag of each comment.
fn flat_drawing() -> String {
    let page = |id: u32, text: &str| {
        format!(
            concat!(
                r#"<draw:rect draw:name="box" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#,
                r#"<office:annotation xmlns:diacraft="{urn}" svg:x="5cm" svg:y="2cm" diacraft:version="1" diacraft:id="{id}" diacraft:shape="1">"#,
                r#"<dc:creator>Ada</dc:creator><dc:date>2031-03-07T20:05:09Z</dc:date><meta:creator-initials>A</meta:creator-initials><text:p>{text}</text:p></office:annotation>"#
            ),
            urn = diacraft_doc::DIACRAFT_URN,
            id = id,
            text = text
        )
    };
    let drawing = Drawing::new().page(&page(1, "One")).page(&page(2, "Two"));
    drawing.flat_xml(DRAWING)
}

/// The one document of a flat drawing, or the content of a package.
fn text_of(path: &str, bytes: &[u8]) -> String {
    if path.ends_with(".fodg") { String::from_utf8(bytes.to_vec()).unwrap() } else { content_of(bytes) }
}

/// Whether every name of the document `text` stands under a prefix that is declared round it.
fn is_whole(text: &str) -> bool {
    fn whole(el: &El, above: &[&str]) -> bool {
        let mut bound = above.to_vec();
        bound.extend(el.attrs.iter().filter_map(|(name, _)| name.strip_prefix("xmlns:")));
        let is_bound = |name: &str| name.starts_with("xmlns") || name.split_once(':').is_none_or(|(prefix, _)| bound.contains(&prefix));
        let inside = |node: &Node| if let Node::El(child) = node { whole(child, &bound) } else { true };
        is_bound(&el.name) && el.attrs.iter().all(|(name, _)| is_bound(name)) && el.children.iter().all(inside)
    }
    whole(&xml::parse(text.as_bytes()).unwrap(), &["xml"])
}

/// **A file whose second comment stands under DiaCraft's prefix with no declaration of it** (0.2.8 wrote it so) shows both comments, is its own bytes until something is edited, and is whole for every
/// program from the save of an edit on: a package into itself and into another, and a flat drawing into itself, also after a copy of the page. The same steps on the file with nothing amiss are what each
/// is held to.
#[test]
fn a_file_that_lacks_the_declaration_of_our_prefix_has_both_comments_and_is_whole_after_an_edit() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "page.add", json!({}));
    for (page, text) in [(1, "One"), (2, "Two")] {
        let id = put_on(&mut s, "dropped", page);
        run(&mut s, "comment.add", json!({ "page": page, "id": id, "text": text }));
    }
    run(&mut s, "file.save_as", json!({ "path": dir.path("whole.odg") }));
    let package = dir.read("whole.odg");
    let flat = flat_drawing();
    let package = (with_entry(&package, "content.xml", damaged(&content_of(&package)).as_bytes()), package);
    let flat = (damaged(&flat).into_bytes(), flat.into_bytes());
    // An edit of the pages numbered so. (A shape drawn needs no master, which a flat drawing has no place for.)
    type Edit = (&'static str, &'static str, fn(&[u32]) -> Value);
    let edits: [Edit; 4] = [
        ("a shape", "shape.draw", |pages| json!({ "page": pages[0], "tool": "rectangle", "points": [[5.0, 5.0], [7.0, 6.0]] })),
        ("a comment", "comment.add", |pages| json!({ "page": pages[1], "text": "Three" })),
        ("a copy of the page", "page.duplicate", |pages| json!({ "id": pages[1] })),
        ("the name of the page", "page.rename", |pages| json!({ "id": pages[1], "name": "Renamed" })),
    ];
    for (what, command, params) in edits {
        // A flat drawing takes no page more and no other name of one.
        let into_flat = command != "page.duplicate" && command != "page.rename";
        for (from, to, (broken, intact)) in [("a.odg", "a.odg", &package), ("a.odg", "b.odg", &package), ("a.fodg", "a.fodg", &flat)] {
            if from == "a.fodg" && !into_flat {
                continue;
            }
            let what = format!("{what}, {from} to {to}");
            assert!(is_whole(&text_of(from, intact)) && !is_whole(&text_of(from, broken)), "{what}");
            let after = |bytes: &[u8]| {
                let mut s = opened(&dir.write(from, bytes));
                assert_eq!(comments_of(&mut s).len(), 2, "{what}");
                run(&mut s, "file.save", json!({}));
                assert!(dir.read(from) == bytes, "{what}: nothing was edited");
                let pages: Vec<u32> = s.document().unwrap().pages.iter().filter(|page| !page.background).map(|page| page.id).collect();
                run(&mut s, command, params(&pages));
                let path = dir.path(to);
                let said = if to == from { run(&mut s, "file.save", json!({})) } else { run(&mut s, "file.save_as", json!({ "path": path })) };
                assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
                let text = text_of(to, &dir.read(to));
                assert!(is_whole(&text), "{what}: {text}");
                let listed = comments_of(&mut s);
                assert_eq!(comments_of(&mut opened(&path)), listed, "{what}");
                listed
            };
            assert_eq!(after(broken), after(intact), "{what}");
        }
    }
}
