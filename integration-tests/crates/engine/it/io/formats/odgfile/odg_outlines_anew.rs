//! **A shape of a master keeps its outline where a save makes its page anew.** A shape read from an `.odg` leaves its outline to its master, and the element of the file says it. A page that becomes a background page,
//! or is one no more, gets other elements, and so does a background page for each size of the pages that show it: each of them says the outline too, or the shape is unseen in any other program. The drawing read
//! again says nothing of that, so the markup itself is looked at.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::part_of;

/// What ends the path of a shape that shows nothing: no fill and no line.
const UNSEEN: &str = " F S N";

/// A command and what it is given.
type Call = (&'static str, Value);

/// The paths of the custom shapes of a part, by the name of the shape, in the order of the part.
type Paths = BTreeMap<(String, String), Vec<String>>;

fn dropped(page: u32, stencil: &str, master: &str, x: f64) -> Call {
    ("shape.drop", json!({ "page": page, "stencil": stencil, "master": master, "x": x, "y": 5 }))
}

/// Three shapes of masters on the page `page`, one of them with words, and a drawn one.
fn shapes_on(page: u32) -> Vec<Call> {
    vec![
        dropped(page, "flowchart", "Process", 2.0),
        dropped(page, "flowchart", "Decision", 4.5),
        dropped(page, "basic", "Circle", 7.0),
        ("shape.set_text", json!({ "page": page, "id": 2, "text": "Wort" })),
        ("shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1, 1], [2, 2]] })),
    ]
}

/// A group of a master on the page `page`, whose members leave their outlines to those of the master's.
fn group_on(page: u32) -> Vec<Call> {
    vec![dropped(page, "bpmn", "Task", 4.0)]
}

/// Two shapes of masters on the page `page`, put in a group.
fn grouped_on(page: u32) -> Vec<Call> {
    vec![
        dropped(page, "flowchart", "Process", 2.0),
        dropped(page, "flowchart", "Decision", 4.5),
        ("shape.group", json!({ "page": page, "ids": [1, 2] })),
    ]
}

fn added(background: bool) -> Call {
    ("page.add", json!({ "background": background }))
}

fn turned(page: u32) -> Call {
    ("page.orientation", json!({ "page": page, "orientation": "landscape" }))
}

fn of_type(page: u32, kind: &str) -> Call {
    ("page.type", json!({ "page": page, "type": kind }))
}

fn shows(page: u32, back: u32) -> Call {
    ("page.background", json!({ "page": page, "background": back }))
}

fn words(page: u32, id: u32) -> Call {
    ("shape.set_text", json!({ "page": page, "id": id, "text": "neu" }))
}

fn played(s: &mut Session, steps: &[Call]) {
    for (command, params) in steps {
        run(s, command, params.clone());
    }
}

/// The value of the attribute `name` of the start tag at the front of `markup`.
fn attribute(markup: &str, name: &str) -> Option<String> {
    let tag = &markup[..markup.find('>')?];
    let (_, rest) = tag.split_once(&format!(" {name}=\""))?;
    Some(rest[..rest.find('"')?].to_owned())
}

/// The path of every custom shape of the pages and of the master pages of a file.
fn paths_of(bytes: &[u8]) -> Paths {
    let mut out = Paths::new();
    for part in ["content.xml", "styles.xml"] {
        let markup = part_of(bytes, part);
        for shape in markup.split("<draw:custom-shape").skip(1) {
            let name = attribute(shape, "draw:name").unwrap_or_default();
            let geometry = shape.split("<draw:enhanced-geometry").nth(1).unwrap_or_else(|| panic!("{part}: {name} has no geometry"));
            out.entry((part.to_owned(), name)).or_default().push(attribute(geometry, "draw:enhanced-path").unwrap());
        }
    }
    out.values_mut().for_each(|paths| paths.sort());
    out
}

/// The outlines of the shapes of the drawing as they are drawn, by page and shape.
fn drawn(s: &mut Session, dir: &Dir) -> Vec<(String, String)> {
    let pages: Vec<(u32, String)> = s.document().unwrap().pages.iter().map(|page| (page.id, page.name.to_string())).collect();
    let mut out: Vec<(String, String)> = Vec::new();
    for (id, name) in pages {
        let path = dir.path(&format!("seen-{id}.svg"));
        run(s, "file.export", json!({ "path": path, "page": id }));
        out.push((name, std::fs::read_to_string(&path).unwrap()));
    }
    out.sort();
    out
}

/// Plays `steps` on the drawing of `start` saved as an `.odg` and opened, saves it three times with an edit of page 1 between, and looks at each file: its paths are those of a file made of the same drawing with none to
/// start from, the check of the save names nothing, and the drawing opened again is drawn as the one saved.
fn has_the_outlines_of_a_new_file(name: &str, start: &[Call], steps: &[Call]) {
    let dir = Dir::new();
    let (mut first, mut made) = (Session::isolated(), Session::isolated());
    played(&mut first, start);
    run(&mut first, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let mut s = opened(&dir.path("a.odg"));
    played(&mut s, steps);
    played(&mut made, start);
    played(&mut made, steps);
    run(&mut made, "file.save_as", json!({ "path": dir.path("new.odg") }));
    let wanted = paths_of(&std::fs::read(dir.path("new.odg")).unwrap());
    for turn in ["Eins", "Zwei", "Drei"] {
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{name}, before {turn}");
        assert_eq!(paths_of(&std::fs::read(dir.path("a.odg")).unwrap()), wanted, "{name}, before {turn}");
        let mut again = opened(&dir.path("a.odg"));
        assert_eq!(drawn(&mut again, &dir), drawn(&mut s, &dir), "{name}, before {turn}");
        run(&mut s, "shape.set_text", json!({ "page": 1, "id": 1, "text": turn }));
    }
}

/// A new drawing with a drawn shape on page 1, and then `more`.
fn drawing(more: &[&[Call]]) -> Vec<Call> {
    let first = [("file.new", json!({ "units": "metric" })), ("shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]] }))];
    first.into_iter().chain(more.iter().flat_map(|calls| calls.iter().cloned())).collect()
}

/// A page with shapes of masters becomes a background page, and a background page an ordinary one. No path ends as that of a shape that shows nothing.
#[test]
fn a_page_of_another_kind_has_the_outlines_of_its_shapes() {
    for (kind, background) in [("background", false), ("foreground", true)] {
        let start = drawing(&[&[added(background)], &shapes_on(2)]);
        has_the_outlines_of_a_new_file(&format!("to {kind}"), &start, &[of_type(2, kind)]);
        has_the_outlines_of_a_new_file(&format!("words, then to {kind}"), &start, &[words(2, 1), of_type(2, kind)]);
        has_the_outlines_of_a_new_file(&format!("to {kind}, then words"), &start, &[of_type(2, kind), words(2, 1)]);
        let (dir, mut s) = (Dir::new(), Session::isolated());
        played(&mut s, &start);
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        let mut s = opened(&dir.path("a.odg"));
        played(&mut s, &[of_type(2, kind)]);
        run(&mut s, "file.save", json!({}));
        let paths = paths_of(&std::fs::read(dir.path("a.odg")).unwrap());
        assert!(
            paths.values().map(Vec::len).sum::<usize>() >= 3 && !paths.values().flatten().any(|path| path.ends_with(UNSEEN)),
            "to {kind}: {paths:?}"
        );
    }
}

/// A background page of the file under pages of two sizes: one of its shapes is edited, one of the pages is turned, and a page comes to a third size.
#[test]
fn the_copy_of_a_background_page_for_another_size_has_the_outlines_of_its_shapes() {
    let (add, back) = ([added(false)], [added(true)]);
    let shown = [shows(1, 3), shows(2, 3)];
    for (kind, shapes) in [("shapes", shapes_on(3)), ("a group", group_on(3)), ("shapes in a group", grouped_on(3))] {
        let one_size = drawing(&[&add, &back, &shapes, &shown]);
        let two_sizes = drawing(&[&add, &[turned(2)], &back, &shapes, &shown]);
        has_the_outlines_of_a_new_file(&format!("{kind}: a second size"), &one_size, &[turned(2)]);
        has_the_outlines_of_a_new_file(&format!("{kind}: a shape edited"), &two_sizes, &[words(3, 1)]);
        let third = ("page.size", json!({ "page": 2, "width": 12, "height": 20 }));
        has_the_outlines_of_a_new_file(&format!("{kind}: a third size"), &two_sizes, &[third]);
    }
}

/// The members of a group: shapes of masters that a person put in one, and those of a group of a master, which leave their outlines to the members of the master.
#[test]
fn a_group_on_a_page_of_another_kind_has_the_outlines_of_its_members() {
    for (kind, background) in [("background", false), ("foreground", true)] {
        for (name, members) in [("shapes in a group", grouped_on(2)), ("a group", group_on(2))] {
            has_the_outlines_of_a_new_file(&format!("{name} to {kind}"), &drawing(&[&[added(background)], &members]), &[of_type(2, kind)]);
        }
    }
}

/// A page whose shapes are of no master, and one that keeps its kind beside one that does not: nothing of them is written otherwise than before.
#[test]
fn a_page_beside_one_of_another_kind_is_as_it_was() {
    let start = drawing(&[&shapes_on(1)[..3], &[added(false)], &shapes_on(2)]);
    let (dir, mut s) = (Dir::new(), Session::isolated());
    played(&mut s, &start);
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let page_1 = |bytes: &[u8]| {
        let content = part_of(bytes, "content.xml");
        content.split("<draw:page ").nth(1).unwrap().split("</draw:page>").next().unwrap().to_owned()
    };
    let was = page_1(&std::fs::read(dir.path("a.odg")).unwrap());
    let mut s = opened(&dir.path("a.odg"));
    played(&mut s, &[of_type(2, "background")]);
    run(&mut s, "file.save", json!({}));
    assert_eq!(page_1(&std::fs::read(dir.path("a.odg")).unwrap()), was);
}
