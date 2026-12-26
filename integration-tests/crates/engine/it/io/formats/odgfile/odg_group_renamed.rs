//! A group of an `.odg` that is opened is given a name, another one, or its old one again by an undo, and the drawing is saved into the file: no save is refused, another program reads the name in the
//! group's element, and DiaCraft finds its data of the group by it.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::native_common::pinned;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, open_drawing, part_of, rect};

const FILL: &str = "#091b3f";

/// A drawing of a group with the attributes `attrs` for each, side by side, of two boxes.
fn groups_of(attrs: &[&str]) -> Drawing {
    let group = |(at, attrs): (usize, &&str)| {
        let x = 1.0 + 5.0 * f64::from(u32::try_from(at).unwrap());
        let member = |y: f64| rect(&format!("Part {at} at {y}"), (x, y, 3.0, 2.0), "");
        format!("<draw:g{attrs}>{}{}</draw:g>", member(2.0), member(6.0))
    };
    Drawing::new().page(&attrs.iter().enumerate().map(group).collect::<String>())
}

/// Each group of the first page at any depth, back to front and a group before its members: its `ID`, its name, and its own fill and lock.
fn groups(s: &Session) -> Vec<(u64, String, String)> {
    let doc = s.document().unwrap();
    let mut stack: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().rev().collect();
    let mut out = Vec::new();
    while let Some(shape) = stack.pop() {
        if !shape.children.is_empty() {
            assert_eq!(shape.name, shape.name_u);
            let cells = ["FillForegnd", "LockWidth"]
                .map(|name| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_lowercase()));
            out.push((u64::from(shape.id), shape.name.as_deref().unwrap_or_default().to_owned(), cells.map(Option::unwrap_or_default).join(" ")));
        }
        stack.extend(shape.children.iter().rev());
    }
    out
}

/// The name in each `draw:g` of the drawing, and in each `group` entry of DiaCraft's document file.
fn in_the_file(bytes: &[u8]) -> [Vec<String>; 2] {
    let named = |part: &str, tag: &str, attribute: &str| -> Vec<String> {
        let tags = part.split(tag).skip(1).filter(|rest| rest.starts_with([' ', '>']));
        let tags = tags.map(|rest| rest.split_once('>').unwrap().0);
        tags.map(|tag| tag.split_once(&format!(" {attribute}=\"")).map_or("", |(_, name)| name.split_once('"').unwrap().0).to_owned()).collect()
    };
    let entries = crate::support::odg_build::part_names(bytes).iter().any(|name| name == "DiaCraft/document.xml");
    let entries = if entries { named(&part_of(bytes, "DiaCraft/document.xml"), "<diacraft:group", "name") } else { Vec::new() };
    [named(&content_of(bytes), "<draw:g", "draw:name"), entries]
}

fn rename(s: &mut Session, id: u64, name: &str) {
    run(s, "shape.rename", json!({ "id": id, "name": name }));
}

fn fill(s: &mut Session, id: u64) {
    run(s, "sheet.set_cell", json!({ "id": id, "cell": "FillForegnd", "formula": "RGB(9,27,63)" }));
}

/// Saves the drawing, which is an edit, and once more, which is none, and opens the file: its groups are the window's. (One whose name was undone, and that has a look or data, is `Group_<ID>` in the
/// file.) → The file.
#[track_caller]
fn saved_once(dir: &Dir, s: &mut Session) -> Vec<u8> {
    let saved: Value = save(s);
    assert_eq!(saved["edited"], true, "{saved}");
    let again = save(s);
    assert_eq!(again["edited"], false, "a save with nothing changed is no edit: {again}");
    let bytes = dir.read("a.odg");
    let back = open_bytes_in(dir, "b.odg", &bytes);
    let of = |s: &Session| {
        groups(s).into_iter().map(|(id, name, data)| (if name == format!("Group_{id}") { String::new() } else { name }, data)).collect::<Vec<_>>()
    };
    assert_eq!(of(&back), of(s), "the groups, opened again");
    bytes
}

/// A group of another program, with a name and with none, is renamed, and its old name comes back by an undo. The name is in its element each time, and is out of it when the group has none again. One
/// with a look, which stands in its entry by then, has the name that a new group with none is given.
#[test]
fn a_group_of_another_program_is_renamed_and_the_rename_undone() {
    for (attrs, was) in [("", ""), (r#" draw:name="Box""#, "Box"), (r#" draw:style-name="gr1""#, "Group_1")] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &groups_of(&[attrs]));
        let id = groups(&s)[0].0;
        for name in ["Pump", "Valve"] {
            rename(&mut s, id, name);
            assert_eq!(in_the_file(&saved_once(&dir, &mut s))[0], [name]);
        }
        for name in ["Pump", was] {
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(in_the_file(&saved_once(&dir, &mut s))[0], [name], "undone, {attrs:?}");
        }
    }
}

/// **What the refusal of the data of a group with no name says to do works**: once the group is named, the save is made, and the data is in the entry of that name. It goes with the group to the next name.
#[test]
fn the_data_of_a_group_goes_with_it_to_its_new_name() {
    for attrs in ["", r#" draw:style-name="gr1""#] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &groups_of(&[attrs]));
        let id = groups(&s)[0].0;
        fill(&mut s, id);
        let refused = s.execute("file.save", &json!({})).unwrap_err().to_string();
        assert!(refused.contains("group with no name"), "{refused}");
        for name in ["Pump", "Valve"] {
            rename(&mut s, id, name);
            assert_eq!(in_the_file(&saved_once(&dir, &mut s)), [[name], [name]]);
            assert!(groups(&s)[0].2.contains("9,27,63") || groups(&s)[0].2.starts_with(FILL), "{:?}", groups(&s));
        }
    }
}

/// **An undo of the name alone leaves the data of the group in the file**, which no markup says: the lock of a group with no name is under the name that a new group with none is given. Once the lock is
/// undone too, the group is as it was, and every save is made.
#[test]
fn the_data_of_a_group_stays_when_its_name_is_undone() {
    for attrs in ["", r#" draw:style-name="gr1""#] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &groups_of(&["", attrs]));
        let id = groups(&s)[1].0;
        run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "LockWidth", "formula": "1" }));
        rename(&mut s, id, "Pump");
        assert_eq!(in_the_file(&saved_once(&dir, &mut s))[0], ["", "Pump"]);
        run(&mut s, "edit.undo", json!({}));
        assert!(groups(&s)[1].1.is_empty() && groups(&s)[1].2.ends_with('1'), "{:?}", groups(&s));
        let made = format!("Group_{id}");
        assert_eq!(in_the_file(&saved_once(&dir, &mut s)), [vec![String::new(), made.clone()], vec![made.clone()]], "{attrs:?}");
        run(&mut s, "edit.undo", json!({}));
        let names = in_the_file(&saved_once(&dir, &mut s));
        assert_eq!(names[0], [String::new(), if attrs.is_empty() { String::new() } else { made }], "{attrs:?}: {names:?}");
    }
}

/// A group made in DiaCraft, whose entry is found by its name, takes another in the session that made it and in one that opened the file.
#[test]
fn a_group_of_diacrafts_own_takes_a_new_name() {
    let dir = Dir::new();
    let mut s = pinned();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for y in [3.0, 5.0] {
        run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[2.0, y], [3.0, y + 1.0]] }));
    }
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(&mut s, "shape.group", json!({ "page": page, "ids": ids }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    for names in [["Pump", "Valve"], ["Tank", "Pump"]] {
        for name in names {
            let id = groups(&s)[0].0;
            rename(&mut s, id, name);
            assert_eq!(in_the_file(&saved_once(&dir, &mut s)), [[name], [name]]);
        }
        s = open_bytes_in(&dir, "a.odg", &dir.read("a.odg"));
    }
}

/// A group in a group is given the name of another group of the page, where each has data: the first of them keeps the name in the file and the renamed one is drawn as `<name>_<ID>`, as a new group is.
/// The drawing has the name that was given, also when it is opened again, and after the next save.
#[test]
fn a_group_that_is_given_the_name_of_another_is_told_from_it() {
    let dir = Dir::new();
    let of = |attrs: &str, x: f64| format!("<draw:g{attrs}>{}{}</draw:g>", rect("", (x, 2.0, 3.0, 2.0), ""), rect("", (x, 6.0, 3.0, 2.0), ""));
    let nested = format!(r#"<draw:g draw:name="Outer">{}{}</draw:g>"#, of(r#" draw:name="Inner""#, 6.0), rect("", (10.0, 2.0, 2.0, 2.0), ""));
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("{}{nested}", of(r#" draw:name="Box""#, 1.0))));
    let ids: Vec<u64> = groups(&s).iter().map(|(id, _, _)| *id).collect();
    fill(&mut s, ids[0]);
    fill(&mut s, ids[2]);
    saved_once(&dir, &mut s);
    rename(&mut s, ids[2], "Box");
    let drawn = format!("Box_{}", ids[2]);
    assert_eq!(in_the_file(&saved_once(&dir, &mut s))[0], ["Box", "Outer", &drawn]);
    rename(&mut s, ids[0], "Tank");
    assert_eq!(in_the_file(&saved_once(&dir, &mut s))[0], ["Tank", "Outer", &drawn]);
    rename(&mut s, ids[2], "Pump");
    assert_eq!(in_the_file(&saved_once(&dir, &mut s))[0], ["Tank", "Outer", "Pump"]);
}

/// What names a renamed group holds it: a comment, a formula of another shape, and a connector that is glued to it.
#[test]
fn what_names_a_renamed_group_holds_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &groups_of(&[r#" draw:name="Tank""#, r#" draw:name="Box""#]));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let ids: Vec<u64> = groups(&s).iter().map(|(id, _, _)| *id).collect();
    run(&mut s, "connector.add", json!({ "page": page, "from": { "id": ids[0] }, "to": { "id": ids[1] } }));
    run(&mut s, "comment.add", json!({ "page": page, "id": ids[1], "text": "The box" }));
    saved_once(&dir, &mut s);
    for (at, name) in [(0, "Pump"), (1, "Valve")] {
        rename(&mut s, ids[at], name);
        saved_once(&dir, &mut s);
    }
    let mut back = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
    let glued: Vec<u32> = back.document().unwrap().pages.get(0).unwrap().connects.iter().map(|connect| connect.to_sheet).collect();
    let now: Vec<u64> = groups(&back).iter().map(|(id, _, _)| *id).collect();
    assert_eq!(glued.iter().map(|id| u64::from(*id)).collect::<Vec<_>>(), now, "each end is on its group");
    let comments = run(&mut back, "comment.list", json!({}))["comments"].clone();
    assert_eq!(comments[0]["shape"], json!(now[1]), "{comments}");
}
