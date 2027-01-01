//! A group of an `.odg` whose last member is deleted: the group stays in the drawing with nothing in it, so the file keeps its `draw:g`, empty, and DiaCraft's data the frame that no
//! member says any more. A flat file has no place for the frame and leaves the group out. The drawings are written by hand from the standard (`odg_build.rs`), and every edit is a command.

use diacraft_doc::{CellAddr, Owner, Resolver, Shape, ShapeType, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save, save_loose};
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, part_of, read_back, rect, without_ours};
use crate::{blank_session, run};

/// The cells of a group's frame.
const FRAME: [&str; 6] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"];

// ---- groups that lose all their members, side by side --------------------------------------------------------------------------------

/// Which of the groups of [`side_by_side`] has words, and which is the first of the cubes.
const WORDS: usize = 0;
const CUBE: usize = 2;

/// Two rectangles, `a` and `b`, whose box is 2 by 1 in, its corner 1 in from the left and 1 in from the top.
fn two() -> String {
    [rect("a", (2.54, 2.54, 2.54, 1.27), ""), rect("b", (5.08, 3.81, 2.54, 1.27), "")].concat()
}

/// A rectangle beside them.
fn beside() -> String {
    rect("c", (12.0, 20.0, 2.0, 1.0), "")
}

fn group(name: &str, inside: &str) -> String {
    let name = if name.is_empty() { String::new() } else { format!(" draw:name=\"{name}\"") };
    format!("<draw:g{name}>{inside}</draw:g>")
}

/// A drawing with a page of `shapes`, opened from the file `name` of `dir`, a flat one for a `.fodg`.
fn opened(dir: &Dir, name: &str, shapes: &str) -> Session {
    let drawing = Drawing::new().page(shapes);
    open_bytes_in(dir, name, &if name.ends_with(".fodg") { drawing.flat_bytes() } else { drawing.bytes() })
}

fn reopened(dir: &Dir, name: &str) -> Session {
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path(name) }));
    again
}

/// The shapes of the first page at every depth, each before its members.
fn all(s: &Session) -> Vec<&Shape> {
    let mut out: Vec<&Shape> = Vec::new();
    let mut stack: Vec<&Shape> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().rev().map(|shape| &**shape).collect();
    while let Some(shape) = stack.pop() {
        out.push(shape);
        stack.extend(shape.children.iter().rev().map(|member| &**member));
    }
    out
}

fn find<'s>(s: &'s Session, name: &str) -> Option<&'s Shape> {
    all(s).into_iter().find(|shape| shape.name_u.as_deref().unwrap_or("") == name)
}

/// The shape called `name` (the group with no name for an empty one).
#[track_caller]
fn shape<'s>(s: &'s Session, name: &str) -> &'s Shape {
    find(s, name).unwrap_or_else(|| panic!("no shape {name:?}"))
}

fn id(s: &Session, name: &str) -> u32 {
    shape(s, name).id
}

fn delete(s: &mut Session, names: &[&str]) {
    let ids: Vec<u32> = names.iter().map(|name| id(s, name)).collect();
    run(s, "shape.delete", json!({ "page": 0, "ids": ids }));
}

fn number(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cell(cell).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0)
}

fn frame(shape: &Shape) -> [f64; 6] {
    FRAME.map(|cell| number(shape, cell))
}

#[track_caller]
fn assert_near(now: [f64; 6], was: [f64; 6], what: &str) {
    assert!(now.iter().zip(was).all(|(now, was)| (now - was).abs() < 1e-9), "{what}: {now:?} and not {was:?}");
}

/// The group called `name` is a group with nothing in it, in the frame `was`.
#[track_caller]
fn assert_empty_in(s: &Session, name: &str, was: [f64; 6]) {
    let group = shape(s, name);
    assert_eq!((group.kind.clone(), group.children.len()), (ShapeType::Group, 0), "{name:?}");
    assert_near(frame(group), was, name);
}

/// Saves, and the check after the save finds the drawing in the file.
#[track_caller]
fn save_whole(s: &mut Session) -> Value {
    let said = save(s);
    assert_eq!((&said["edited"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
    said
}

/// The elements of the page with no space between the tags of an empty group.
fn page_of(dir: &Dir, name: &str) -> String {
    let bytes = dir.read(name);
    if name.ends_with(".fodg") { String::from_utf8(bytes).unwrap() } else { content_of(&bytes) }
}

/// A group of the file whose two members are deleted keeps its element, its name and its frame, with a name and with none, and the next save has nothing to write.
#[test]
fn a_group_whose_members_are_deleted_comes_back_in_its_frame() {
    for name in ["g", ""] {
        let dir = Dir::new();
        let mut s = opened(&dir, "a.odg", &[group(name, &two()), beside()].concat());
        let was = frame(shape(&s, name));
        assert_near(was, [2.0, 29.7 / 2.54 - 1.5, 2.0, 1.0, 1.0, 0.5], "the box of the members");
        delete(&mut s, &["a", "b"]);
        save_whole(&mut s);
        let page = page_of(&dir, "a.odg");
        assert!(page.contains(&group(name, "")), "the element stays, empty: {page}");
        let again = reopened(&dir, "a.odg");
        assert_empty_in(&again, name, was);
        assert_eq!(all(&again).len(), 2);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        let mut again = reopened(&dir, "a.odg");
        assert_eq!(save(&mut again)["edited"], false, "the file opened again");
    }
}

/// A group in a group. The one round it is the box of what it holds and of the frame of the empty one, as the window shows it, and its other member stays where it was.
#[test]
fn an_emptied_group_in_a_group_stays_where_it_was_in_it() {
    let dir = Dir::new();
    let inside = [group("g", &two()), rect("d", (10.16, 7.62, 2.54, 2.54), "")].concat();
    let mut s = opened(&dir, "a.odg", &[group("outer", &inside), beside()].concat());
    delete(&mut s, &["a", "b"]);
    let was = ["outer", "g", "d"].map(|name| frame(shape(&s, name)));
    save_whole(&mut s);
    let again = reopened(&dir, "a.odg");
    for (name, was) in ["outer", "g", "d"].into_iter().zip(was) {
        assert_near(frame(shape(&again, name)), was, name);
    }
    assert_eq!(shape(&again, "outer").children.len(), 2);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A group that holds an emptied group alone has nothing that says where it is either.
#[test]
fn a_group_that_holds_an_emptied_group_alone_comes_back_with_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("outer", &group("g", &two())), beside()].concat());
    delete(&mut s, &["a", "b"]);
    let was = ["outer", "g"].map(|name| frame(shape(&s, name)));
    save_whole(&mut s);
    let again = reopened(&dir, "a.odg");
    assert_near(frame(shape(&again, "outer")), was[0], "outer");
    assert_empty_in(&again, "g", was[1]);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The end of a connector glued to the group stays glued.
#[test]
fn a_connector_glued_to_an_emptied_group_stays_glued() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("g", &two()), beside()].concat());
    let (from, to) = (id(&s, "c"), id(&s, "g"));
    run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to }, "page": 0 }));
    save_whole(&mut s);
    delete(&mut s, &["a", "b"]);
    let was = frame(shape(&s, "g"));
    save_whole(&mut s);
    let again = reopened(&dir, "a.odg");
    assert_empty_in(&again, "g", was);
    let to = id(&again, "g");
    let page = again.document().unwrap().pages.get(0).unwrap();
    assert_eq!(page.connects.iter().filter(|row| row.to_sheet == to).count(), 1, "{:?}", page.connects.iter().collect::<Vec<_>>());
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A turn of the group is kept with its frame.
#[test]
fn a_turned_group_that_is_emptied_keeps_its_turn() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("g", &two()), beside()].concat());
    let turned = id(&s, "g");
    run(&mut s, "shape.rotate", json!({ "page": 0, "ids": [turned], "by": 30.0 }));
    delete(&mut s, &["a", "b"]);
    let (was, turn) = (frame(shape(&s, "g")), number(shape(&s, "g"), "Angle"));
    assert!(turn.abs() > 0.1, "the group is turned: {turn}");
    save_whole(&mut s);
    let again = reopened(&dir, "a.odg");
    assert_empty_in(&again, "g", was);
    assert!((number(shape(&again, "g"), "Angle") - turn).abs() < 1e-9);
}

/// Without DiaCraft's data nothing says where the group is, so the empty `draw:g` is no shape, as in a file another program wrote. It is said, and a save into the file keeps the element.
#[test]
fn an_empty_group_that_no_data_places_is_no_shape_and_stays_in_the_file() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("g", &two()), beside()].concat());
    delete(&mut s, &["a", "b"]);
    save_whole(&mut s);
    for bytes in [without_ours(&dir.read("a.odg")), Drawing::new().page(&[group("", &group("g", "")), beside()].concat()).bytes()] {
        let (_, report) = read_back(&bytes);
        assert!(report.not_kept("empty_group") > 0, "{:?}", report.not_kept);
        let mut s = open_bytes_in(&dir, "b.odg", &bytes);
        assert_eq!(all(&s).iter().map(|shape| shape.name_u.as_deref().unwrap_or("")).collect::<Vec<_>>(), ["c"]);
        let before = page_of(&dir, "b.odg").matches("<draw:g").count();
        let c = id(&s, "c");
        run(&mut s, "shape.move", json!({ "page": 0, "ids": [c], "dx": 1.0, "dy": 0.0 }));
        save_whole(&mut s);
        assert_eq!(page_of(&dir, "b.odg").matches("<draw:g").count(), before, "the element stays");
        assert_saves_again_as_no_edit(&dir, &mut s, "b.odg");
    }
}

/// A group beside an empty one that another program wrote keeps the data it has by its place among the groups of its name.
#[test]
fn an_empty_group_of_another_program_is_not_counted_among_the_groups() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("", ""), group("", &two()), beside()].concat());
    delete(&mut s, &["a"]);
    let grown = shape(&s, "").id;
    run(&mut s, "shape.resize", json!({ "page": 0, "id": grown, "x": 1.0, "y": 8.0, "width": 3.0, "height": 2.0 }));
    let was = frame(shape(&s, ""));
    save_whole(&mut s);
    assert_near(frame(shape(&reopened(&dir, "a.odg"), "")), was, "the group with a member");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A flat drawing has no place for the frame, so the group is left out of the file, the save says so, and an end that was glued to it stays where it is.
#[test]
fn a_flat_drawing_leaves_an_emptied_group_out_and_says_so() {
    let dir = Dir::new();
    let inside = [group("g", &two()), rect("d", (10.16, 7.62, 2.54, 2.54), "")].concat();
    let mut s = opened(&dir, "a.fodg", &[group("alone", &rect("e", (2.0, 20.0, 2.0, 2.0), "")), group("outer", &inside), beside()].concat());
    let (from, to) = (id(&s, "c"), id(&s, "alone"));
    run(&mut s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to }, "page": 0 }));
    delete(&mut s, &["e"]);
    let said = save_loose(&mut s);
    let words = |said: &Value| said["warnings"].as_array().unwrap().iter().any(|w| w == "1 empty group was left out: a flat file cannot hold it");
    assert!(words(&said), "{said}");
    let again = reopened(&dir, "a.fodg");
    assert!(find(&again, "alone").is_none());
    let page = again.document().unwrap().pages.get(0).unwrap();
    assert_eq!(page.connects.len(), 1, "the end at the rectangle alone is glued");
    // The next group to lose its members is in a group that keeps another, and is written about as well.
    delete(&mut s, &["a", "b"]);
    let said = save_loose(&mut s);
    let both = "2 empty groups were left out: a flat file cannot hold them";
    assert!(said["warnings"].as_array().unwrap().iter().any(|w| w == both), "{said}");
    let again = reopened(&dir, "a.fodg");
    assert_eq!(all(&again).iter().filter(|shape| shape.kind == ShapeType::Group).count(), 1);
    assert_eq!(shape(&again, "outer").children.len(), 1);
    assert!(!page_of(&dir, "a.fodg").contains("draw:name=\"g\""));
}

/// The delete taken back after the save puts both members into the group of the file again.
#[test]
fn the_delete_taken_back_after_the_save_fills_the_group_again() {
    for file in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = opened(&dir, file, &[group("g", &two()), beside()].concat());
        let was = ["g", "a", "b"].map(|name| frame(shape(&s, name)));
        delete(&mut s, &["a", "b"]);
        save_loose(&mut s);
        run(&mut s, "edit.undo", json!({}));
        save_whole(&mut s);
        let again = reopened(&dir, file);
        assert_eq!(shape(&again, "g").children.len(), 2, "{file}");
        for (name, was) in ["g", "a", "b"].into_iter().zip(was) {
            assert_near(frame(shape(&again, name)), was, name);
        }
        assert_saves_again_as_no_edit(&dir, &mut s, file);
    }
}

/// A shape added to the emptied group is written into its element, and its entry says the frame beside the member again.
#[test]
fn a_shape_added_to_an_emptied_group_is_written_into_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("g", &two()), beside()].concat());
    delete(&mut s, &["a", "b"]);
    save_whole(&mut s);
    let mut s = reopened(&dir, "a.odg");
    let (to, c) = (id(&s, "g"), id(&s, "c"));
    run(&mut s, "shape.add_to_group", json!({ "page": 0, "group": to, "ids": [c] }));
    let was = ["g", "c"].map(|name| frame(shape(&s, name)));
    save_whole(&mut s);
    let again = reopened(&dir, "a.odg");
    assert_eq!(shape(&again, "g").children.len(), 1);
    for (name, was) in ["g", "c"].into_iter().zip(was) {
        assert_near(frame(shape(&again, name)), was, name);
    }
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A member another program puts in the group says where the group is, and the frame DiaCraft kept for the empty one is left out with a word.
#[test]
fn a_member_that_another_program_puts_in_places_the_group() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("g", &two()), beside()].concat());
    delete(&mut s, &["a", "b"]);
    save_whole(&mut s);
    let bytes = dir.read("a.odg");
    let filled = page_of(&dir, "a.odg").replace(&group("g", ""), &group("g", &rect("n", (12.7, 2.54, 5.08, 5.08), "")));
    let data = part_of(&bytes, "DiaCraft/document.xml");
    let (_, report) = {
        let mut drawing = Drawing::new().file("DiaCraft/document.xml", data.as_bytes());
        drawing.auto =
            filled.split_once("<office:automatic-styles>").and_then(|(_, rest)| rest.split_once("</office:automatic-styles>")).unwrap().0.to_owned();
        drawing.pages = filled.split_once("<office:drawing>").and_then(|(_, rest)| rest.split_once("</office:drawing>")).unwrap().0.to_owned();
        let bytes = drawing.bytes();
        let (doc, report) = read_back(&bytes);
        let g = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some("g")).unwrap().clone();
        assert_near(frame(&g), [6.0, 29.7 / 2.54 - 2.0, 2.0, 2.0, 1.0, 1.0], "the box of the member");
        (doc, report)
    };
    assert_eq!(report.warned("diacraft_group_frame_stale"), 1);
}

/// A move of the emptied group is written: its frame is in its entry alone.
#[test]
fn an_emptied_group_is_moved() {
    let dir = Dir::new();
    let mut s = opened(&dir, "a.odg", &[group("g", &two()), beside()].concat());
    delete(&mut s, &["a", "b"]);
    save_whole(&mut s);
    let g = id(&s, "g");
    run(&mut s, "shape.move", json!({ "page": 0, "ids": [g], "dx": 1.5, "dy": -2.0 }));
    let was = frame(shape(&s, "g"));
    save_whole(&mut s);
    assert_empty_in(&reopened(&dir, "a.odg"), "g", was);
}

/// Ungroup deletes the emptied group that has no words and no outline. The save leaves its element out, and one Undo brings it back.
#[test]
fn an_emptied_group_that_ungroup_deletes_is_saved_away() {
    for file in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = opened(&dir, file, &[group("g", &two()), beside()].concat());
        delete(&mut s, &["a", "b"]);
        let g = id(&s, "g");
        let was = frame(shape(&s, "g"));
        run(&mut s, "shape.ungroup", json!({ "page": 0, "ids": [g] }));
        assert!(find(&s, "g").is_none(), "{file}: the emptied group is gone");
        save_whole(&mut s);
        assert!(!page_of(&dir, file).contains("<draw:g"), "{file}");
        let again = reopened(&dir, file);
        assert!(find(&again, "g").is_none(), "{file}");
        assert_eq!(all(&again).len(), 1, "{file}: only the rectangle beside is left");
        assert_saves_again_as_no_edit(&dir, &mut s, file);
        // Both steps taken back one after the other, each with a save: the empty group, and then the group with its members.
        for members in [0, 2] {
            run(&mut s, "edit.undo", json!({}));
            save_loose(&mut s);
            let again = reopened(&dir, file);
            if members == 0 && file == "a.fodg" {
                assert!(find(&again, "g").is_none(), "a flat file holds no empty group");
                continue;
            }
            let g = shape(&again, "g");
            assert_eq!((g.kind.clone(), g.children.len()), (ShapeType::Group, members), "{file}");
            assert_near(frame(g), was, file);
        }
    }
}

/// A group with words of its own draws them when its members are gone: it is written as the shape that does, and the save says so.
#[test]
fn an_emptied_group_with_words_is_written_as_the_shape_that_shows_them() {
    for file in ["a.odg", "a.fodg"] {
        let dir = Dir::new();
        let mut s = opened(&dir, file, &[group("g", &two()), beside()].concat());
        let g = id(&s, "g");
        run(&mut s, "shape.set_text", json!({ "page": 0, "id": g, "text": "words" }));
        save_whole(&mut s);
        // The session that saved the file, and one that opens it then: a session does not save over a file that another one has written since.
        let mut saved = Some(s);
        for _ in 0..2 {
            let mut s = saved.take().unwrap_or_else(|| reopened(&dir, file));
            let bytes = dir.read(file);
            delete(&mut s, &["a", "b"]);
            let was = frame(shape(&s, "g"));
            let said = save_loose(&mut s);
            let words = said["warnings"].as_array().unwrap().iter().filter_map(Value::as_str);
            assert!(words.clone().any(|w| w.contains("1 group with no members was written as a plain shape")), "{file}: {said}");
            let again = reopened(&dir, file);
            let shown = shape(&again, "g");
            assert_near(frame(shown), was, file);
            assert_eq!(shown.text.as_ref().map(|text| text.parts.len()), Some(1), "{file}: the words");
            assert!(!page_of(&dir, file).contains("<draw:g"), "{file}");
            assert_eq!(save_loose(&mut s)["edited"], false, "{file}");
            // The delete taken back makes the shape in the file that group again, with its words over its members.
            run(&mut s, "edit.undo", json!({}));
            save_whole(&mut s);
            let again = reopened(&dir, file);
            assert_eq!(shape(&again, "g").children.len(), 2, "{file}");
            assert_near(frame(shape(&again, "g")), was, file);
            dir.write(file, &bytes);
        }
    }
}

/// Four groups of a new drawing, each with the `ID`s of its members: one with words of its own, one that draws nothing, and two cubes of a stencil, whose deleted parts leave markers. `nested` puts all of them into a group.
fn side_by_side(nested: bool) -> (Session, [(u32, Vec<u32>); 4]) {
    let mut s = blank_session();
    let mut pair = |x: f64| {
        let ids = [x, x + 1.5].map(|x| drop_shape(&mut s, "rectangle", x, 2.0));
        id_of(&run(&mut s, "shape.group", json!({ "ids": ids })))
    };
    let (words, bare) = (pair(2.0), pair(6.0));
    run(&mut s, "shape.set_text", json!({ "id": words, "text": "words" }));
    let groups = [words, bare, drop_shape(&mut s, "cube", 2.0, 5.0), drop_shape(&mut s, "cube", 5.0, 5.0)];
    if nested {
        run(&mut s, "shape.group", json!({ "ids": groups }));
    }
    let groups = groups.map(|id| (id, by_id(&s, id).children.iter().map(|member| member.id).collect::<Vec<_>>()));
    assert!(groups.iter().all(|(_, members)| members.len() == 2));
    (s, groups)
}

/// A new rectangle at `x`, `y` in the same list as `group`: on the page, or in the group that holds it.
fn drop_beside(s: &mut Session, group: u32, x: f64, y: f64) -> u32 {
    let new = drop_shape(s, "rectangle", x, y);
    let holder = all(s).into_iter().find(|shape| shape.children.iter().any(|member| member.id == group)).map(|shape| shape.id);
    if let Some(holder) = holder {
        run(s, "shape.add_to_group", json!({ "group": holder, "ids": [new] }));
    }
    new
}

#[track_caller]
fn by_id(s: &Session, id: u32) -> &Shape {
    all(s).into_iter().find(|shape| shape.id == id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// The frame of the shape `id` as it is drawn: a dropped cube says its place alone, and its master the rest.
fn drawn_frame(s: &Session, id: u32) -> [f64; 6] {
    let doc = s.document().unwrap();
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap());
    let res = Resolver::new(doc);
    FRAME.map(|cell| res.resolve(&at, &CellAddr::direct(cell)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap())
}

/// What a file has to give back of a group: the shapes of its master that its markers name, its members, whether it has words, and its frame.
fn state(s: &Session, id: u32) -> (Vec<Option<u32>>, usize, bool, [f64; 6]) {
    let group = by_id(s, id);
    let markers: Vec<Option<u32>> = group.children.iter().filter(|member| member.del).map(|member| member.master_shape).collect();
    (markers.clone(), group.children.len() - markers.len(), group.text.is_some(), drawn_frame(s, id))
}

/// The file `a.odg` of `dir`, opened in a session of its own, holds each of `groups` as `s` does.
#[track_caller]
fn assert_file_holds(dir: &Dir, s: &Session, groups: &[(u32, Vec<u32>)], what: &str) {
    let again = reopened(dir, "a.odg");
    for (id, _) in groups {
        let ((markers, members, words, frame), was) = (state(&again, *id), state(s, *id));
        assert_eq!((markers, members, words), (was.0, was.1, was.2), "{what}: group {id}");
        assert_near(frame, was.3, &format!("{what}: group {id}"));
    }
    crate::check_session(&again).unwrap();
}

/// How many groups the page of `a.odg` holds: a `draw:glue-point` is none.
fn elements(dir: &Dir) -> usize {
    let page = page_of(dir, "a.odg");
    ["<draw:g>", "<draw:g ", "<draw:g/>"].iter().map(|tag| page.matches(tag).count()).sum()
}

fn save_as(s: &mut Session, dir: &Dir) {
    run(s, "file.save_as", json!({ "path": dir.path("a.odg") }));
}

/// Each of four groups that lose their members goes its own way: the one with words and the cubes are written as the shape they draw, and the one that draws nothing as an empty `draw:g`. An undo makes each of them a
/// group of the file again, and a redo what it was, each with a save, **whether the file was first saved with the members or without them**. Catches a file that is refused, or keeps the shape a group drew, because
/// it never held a `draw:g` for it.
#[test]
fn emptied_groups_side_by_side_get_their_members_back_in_the_file() {
    for (nested, whole_first) in [(false, true), (false, false), (true, true), (true, false)] {
        let what = format!("nested {nested}, saved with the members first {whole_first}");
        let (mut s, groups) = side_by_side(nested);
        let dir = Dir::new();
        if whole_first {
            save_as(&mut s, &dir);
            assert_eq!(elements(&dir), 4 + usize::from(nested), "{what}");
        }
        let members: Vec<u32> = groups.iter().flat_map(|(_, members)| members.clone()).collect();
        run(&mut s, "shape.delete", json!({ "ids": members }));
        let left = [0, 1, 2, 3].map(|at| state(&s, groups[at].0)).map(|(markers, members, ..)| (markers.len(), members));
        assert_eq!(left, [(0, 0), (0, 0), (2, 0), (2, 0)], "{what}");
        if whole_first {
            save_loose(&mut s);
        } else {
            save_as(&mut s, &dir);
        }
        assert_eq!(elements(&dir), 1 + usize::from(nested), "{what}: the group that draws nothing");
        assert_file_holds(&dir, &s, &groups, &what);
        for (step, drawn) in [("edit.undo", 4), ("edit.redo", 1), ("edit.undo", 4)] {
            run(&mut s, step, json!({}));
            if drawn == 4 {
                save_whole(&mut s);
            } else {
                save_loose(&mut s);
            }
            let what = format!("{what}, {step}");
            assert_eq!(elements(&dir), drawn + usize::from(nested), "{what}");
            assert_file_holds(&dir, &s, &groups, &what);
            assert_eq!(save_loose(&mut s)["edited"], false, "{what}: saved again");
        }
    }
}

/// A shape put into a group that the file has as the shape it draws, one of the file or a new one: the group is a `draw:g` with that member, and an undo takes both back. The cube with its markers alone is one in the session
/// that wrote the file and in one that opens it; a group with words is one in the session alone, as its file says nothing of the group. Catches a save that is refused as a shape turned into a group.
#[test]
fn a_shape_put_into_an_emptied_group_makes_it_a_group_of_the_file_again() {
    for nested in [false, true] {
        for (at, opened) in [(WORDS, false), (CUBE, false), (CUBE, true)] {
            for new in [false, true] {
                let what = format!("nested {nested}, group {at}, opened {opened}, a new shape {new}");
                let (mut s, groups) = side_by_side(nested);
                let dir = Dir::new();
                let (group, members) = &groups[at];
                let mut other = drop_beside(&mut s, *group, 9.0, 7.0);
                run(&mut s, "shape.delete", json!({ "ids": members }));
                save_as(&mut s, &dir);
                if opened {
                    s = reopened(&dir, "a.odg");
                }
                if new {
                    other = drop_beside(&mut s, *group, 8.0, 6.0);
                }
                let before = elements(&dir);
                run(&mut s, "shape.add_to_group", json!({ "group": group, "ids": [other] }));
                assert_eq!(state(&s, *group).1, 1, "{what}");
                save_whole(&mut s);
                assert_eq!(elements(&dir), before + 1, "{what}");
                assert_file_holds(&dir, &s, &groups, &what);
                run(&mut s, "edit.undo", json!({}));
                save_loose(&mut s);
                assert_eq!(elements(&dir), before, "{what}: taken back");
                assert_file_holds(&dir, &s, &groups, &format!("{what}: taken back"));
            }
        }
    }
}
