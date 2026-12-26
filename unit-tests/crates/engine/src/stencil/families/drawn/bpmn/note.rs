//! The Text Annotation as a callout with a leader of its own (M4, M8, M11 to M13, M18): where the handle and the bracket stand, how the leader runs, and
//! how the height follows the words. What a tie does is in `integration-tests/crates/engine/it/draw/callouts/bpmn_annotation.rs`.

use diacraft_doc::{RowKey, ShapeRef};

use super::activity::choose;
use super::figures::{FILES, reopened};
use super::*;
use crate::stencil::flowchart_tests::Dir;

const NOTE: &str = "bpmn.text-annotation";

/// The rows of Orientation, the number each writes, and the middle of the side its bracket stands on, from the middle of the note as it is dropped.
const SIDES: [(&str, f64, (f64, f64)); 4] =
    [("OrientTop", 1.0, (0.0, 0.15625)), ("OrientBottom", 2.0, (0.0, -0.15625)), ("OrientLeft", 3.0, (-0.5, 0.0)), ("OrientRight", 4.0, (0.5, 0.0))];

/// The places of the bracket and the leader among the members.
const BRACKET: u32 = 0;
const LEADER: u32 = 1;
/// The size of a note on a drop (M5).
const WIDTH: f64 = 1.0;
const HEIGHT: f64 = 0.3125;

/// A note as an older drawing holds it, as far as a tie needs to tell it: one shape of one outline with the rows that say what it is, and no handle and no end of a leader.
static OLDER: MasterSpec =
    old_build(4, "test.older-note", WIDTH, HEIGHT, crate::stencil::Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn note_at(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(first_page(s)), id).unwrap()
}

/// The number a cell of the shape at `at` holds or inherits.
fn number(s: &Session, at: &ShapeRef, address: &CellAddr) -> f64 {
    let resolver = Resolver::new(s.document().unwrap());
    let found = resolver.resolve(&SheetRef::Shape(at.clone()), address).unwrap_or_else(|| panic!("no cell {address:?}"));
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or_else(|| panic!("{address:?} holds no number"))
}

fn of_note(s: &Session, id: u32, cell: &str) -> f64 {
    number(s, &note_at(s, id), &CellAddr::direct(cell))
}

fn side(s: &Session, id: u32) -> f64 {
    number(s, &note_at(s, id), &CellAddr::in_row("User", None, RowKey::name("Side"), "Value"))
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    (of_note(s, id, "PinX"), of_note(s, id, "PinY"))
}

fn size(s: &Session, id: u32) -> (f64, f64) {
    (of_note(s, id, "Width"), of_note(s, id, "Height"))
}

/// The two ends of the leader on the page, and whether it is drawn.
fn leader(s: &Session, id: u32) -> ([(f64, f64); 2], bool) {
    let member = note_at(s, id).child(LEADER);
    let (left, low) = (pin(s, id).0 - size(s, id).0 / 2.0, pin(s, id).1 - size(s, id).1 / 2.0);
    let end = |row: u32| {
        let at = |axis: &str| number(s, &member, &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), axis));
        (left + at("X"), low + at("Y"))
    };
    ([end(1), end(2)], number(s, &member, &CellAddr::in_section("Geometry", Some(0), "NoShow")) == 0.0)
}

/// Whether a line runs within two pixels of the offset (`x`, `y`) from the centre.
fn is_inked(r: &Rendered, (x, y): (f64, f64)) -> bool {
    (-2..=2).any(|dx| (-2..=2).any(|dy| is_dark(pixel(r, (x + f64::from(dx) / PPI, y + f64::from(dy) / PPI)))))
}

fn type_lines(s: &mut Session, id: u32, count: usize) {
    let page = first_page(s);
    let words: Vec<String> = (1..=count).map(|line| format!("line {line}")).collect();
    run(s, "shape.set_text", json!({ "id": id, "page": page, "text": words.join("\n") }));
}

fn ticks_of(s: &mut Session, id: u32) -> Vec<String> {
    let page = first_page(s);
    let items = run(s, "shape.actions", json!({ "id": id, "page": page }));
    let mut found = Vec::new();
    let mut open = vec![items];
    while let Some(value) = open.pop() {
        match value {
            Value::Array(list) => open.extend(list),
            Value::Object(map) => {
                if map.get("checked").and_then(Value::as_bool) == Some(true)
                    && let Some(row) = map.get("row").and_then(Value::as_str)
                {
                    found.push(row.to_owned());
                }
                open.extend(map.into_iter().map(|(_, held)| held));
            }
            _ => {}
        }
    }
    found.sort();
    found
}

/// M8: the handle on a drop is 0.375 of the width to the left of the box and 0.512 of the height under it, and it is where the leader ends.
#[test]
fn a_dropped_note_has_a_handle_with_its_tip_on_the_end_of_its_leader() {
    for units in ["us", "metric"] {
        let mut s = Session::new();
        s.execute("file.new", &json!({ "units": units })).unwrap();
        let note = drop_at(&mut s, NOTE, CENTRE);
        let page = first_page(&s);
        let handles = run(&mut s, "shape.controls", json!({ "id": note, "page": page }))["handles"].clone();
        assert_eq!(handles.as_array().unwrap().len(), 1, "{units}: {handles}");
        assert_eq!((handles[0]["row"].as_str(), handles[0]["tip"].as_str()), (Some("Association"), Some("Draw a new association")), "{units}");
        assert_eq!((handles[0]["visible"].as_bool(), handles[0]["can_glue"].as_bool()), (Some(true), Some(true)), "{units}");
        let want = (CENTRE.0 - WIDTH / 2.0 - 0.375, CENTRE.1 - HEIGHT / 2.0 - 0.16);
        let at = (handles[0]["x"].as_f64().unwrap(), handles[0]["y"].as_f64().unwrap());
        assert!(near(at.0, want.0) && near(at.1, want.1), "{units}: the handle is at {at:?}, not {want:?}");
        let list = run(&mut s, "callout.list", json!({ "id": note, "page": page }));
        assert!(near(list["tip"][0].as_f64().unwrap(), want.0) && near(list["tip"][1].as_f64().unwrap(), want.1), "{units}: {list}");
        assert_eq!(list["text_shape"].as_u64(), Some(u64::from(note)), "{units}: the note holds its words itself");
        let ([begin, end], is_drawn) = leader(&s, note);
        assert!(is_drawn && near(begin.0, CENTRE.0 - WIDTH / 2.0) && near(begin.1, CENTRE.1), "{units}: the leader begins at {begin:?}");
        assert!(near(end.0, want.0) && near(end.1, want.1), "{units}: the leader ends at {end:?}");
    }
}

/// M11, M12, V7: Orientation puts the bracket on each side, the pin stays, and the menu ticks the item chosen. Automatic is the left side of a note tied to nothing.
#[test]
fn each_item_of_orientation_puts_the_bracket_on_its_side_and_leaves_the_pin() {
    let (mut s, note) = one(NOTE);
    let was = (pin(&s, note), size(&s, note));
    assert_eq!(ticks_of(&mut s, note), ["OrientAuto", "ResizeWithText"], "as it is dropped");
    for (row, number, middle) in SIDES {
        choose(&mut s, note, row);
        assert!(near(side(&s, note), number), "{row}: side {}", side(&s, note));
        assert_eq!((pin(&s, note), size(&s, note)), was, "{row}: the pin and the size");
        assert_eq!(ticks_of(&mut s, note), [row, "ResizeWithText"], "{row}");
        let r = picture(&s);
        for (other, _, at) in SIDES {
            assert_eq!(is_inked(&r, at), other == row, "{row}: a line on the side of {other}");
        }
        assert!(
            near(leader(&s, note).0[0].0, CENTRE.0 + middle.0) && near(leader(&s, note).0[0].1, CENTRE.1 + middle.1),
            "{row}: the leader's begin"
        );
    }
    choose(&mut s, note, "OrientAuto");
    assert!(near(side(&s, note), 3.0), "Automatic, tied to nothing");
    assert_eq!(pin(&s, note), was.0);
}

/// M18: Automatic is the side that faces the end of the leader of a note that is tied, and turns as the note is moved round the shape it points at.
#[test]
fn automatic_faces_the_shape_a_note_is_tied_to_and_turns_with_it() {
    let (mut s, note) = one(NOTE);
    let page = first_page(&s);
    let task = drop_at(&mut s, "bpmn.task", (CENTRE.0 + 3.0, CENTRE.1));
    run(&mut s, "callout.attach", json!({ "id": note, "target": task, "page": page }));
    assert!(near(side(&s, note), 4.0), "the task is to the right");
    // The note goes round the task: under it, to its right and over it.
    for (dx, dy, want) in [(3.0, -2.0, 1.0), (3.0, 2.0, 3.0), (-3.0, 2.0, 2.0)] {
        run(&mut s, "shape.move", json!({ "ids": [note], "page": page, "dx": dx, "dy": dy }));
        assert!(near(side(&s, note), want), "after ({dx}, {dy}): side {}", side(&s, note));
    }
    run(&mut s, "callout.detach", json!({ "id": note, "page": page }));
    assert!(near(side(&s, note), 3.0), "tied to nothing again");
}

/// The leader goes from the middle of the bracket's side to the end wherever the end is, and none is drawn over the words.
#[test]
fn the_leader_runs_to_an_end_on_each_side_and_is_not_drawn_over_the_words() {
    let (mut s, note) = one(NOTE);
    let page = first_page(&s);
    let begin = (CENTRE.0 - WIDTH / 2.0, CENTRE.1);
    for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.25, 1.0), (0.25, -1.0)] {
        let place = (CENTRE.0 + dx, CENTRE.1 + dy);
        run(&mut s, "callout.detach", json!({ "id": note, "page": page, "x": place.0, "y": place.1 }));
        let (ends, is_drawn) = leader(&s, note);
        assert!(is_drawn, "({dx}, {dy}): it is drawn");
        for (got, want) in ends.into_iter().zip([begin, place]) {
            assert!(near(got.0, want.0) && near(got.1, want.1), "({dx}, {dy}): {got:?} is not {want:?}");
        }
    }
    run(&mut s, "callout.detach", json!({ "id": note, "page": page, "x": CENTRE.0 + 0.1, "y": CENTRE.1 }));
    assert!(!leader(&s, note).1, "an end over the words draws no leader");
}

/// M12, V5: while Resize with Text is on the height follows the words and the width stays; off, the note goes back to the height it had without them.
#[test]
fn the_height_follows_the_words_while_the_item_is_on() {
    for units in ["us", "metric"] {
        let mut s = Session::new();
        s.execute("file.new", &json!({ "units": units })).unwrap();
        let note = drop_at(&mut s, NOTE, CENTRE);
        type_lines(&mut s, note, 1);
        assert!(near(size(&s, note).1, HEIGHT), "{units}: one line, {}", size(&s, note).1);
        type_lines(&mut s, note, 7);
        let seven = size(&s, note).1;
        type_lines(&mut s, note, 6);
        let six = size(&s, note).1;
        let line = seven - six;
        assert!(line > 0.1 && six >= 6.0 * line && six <= 7.0 * line, "{units}: six lines of {line} in a box of {six}");
        assert!(
            near(size(&s, note).0, WIDTH) && near(pin(&s, note).0, CENTRE.0) && near(pin(&s, note).1, CENTRE.1),
            "{units}: the width and the pin"
        );
        choose(&mut s, note, "ResizeWithText");
        assert!(near(size(&s, note).1, HEIGHT), "{units}: off, {}", size(&s, note).1);
        assert_eq!(ticks_of(&mut s, note), ["OrientAuto"], "{units}");
        type_lines(&mut s, note, 7);
        assert!(near(size(&s, note).1, HEIGHT), "{units}: a seventh line, {}", size(&s, note).1);
        choose(&mut s, note, "ResizeWithText");
        assert!(near(size(&s, note).1, seven), "{units}: on again, {}", size(&s, note).1);
    }
}

/// A height that a person gives is the least from then on, and a resize that leaves the height alone gives none (ours).
#[test]
fn a_height_a_person_gives_is_the_least_and_a_new_width_gives_none() {
    let (mut s, note) = one(NOTE);
    let page = first_page(&s);
    let resize = |s: &mut Session, (left, low, width, height): (f64, f64, f64, f64)| {
        run(s, "shape.resize", json!({ "id": note, "page": page, "x": left, "y": low, "width": width, "height": height }));
    };
    type_lines(&mut s, note, 6);
    let grown = size(&s, note).1;
    let low = pin(&s, note).1 - grown / 2.0;
    resize(&mut s, (CENTRE.0 - 0.5, low, 2.0, grown));
    type_lines(&mut s, note, 1);
    assert!(near(size(&s, note).0, 2.0) && near(size(&s, note).1, HEIGHT), "wider, and one line: {:?}", size(&s, note));
    resize(&mut s, (CENTRE.0 - 0.5, CENTRE.1, 2.0, 0.75));
    assert!(near(size(&s, note).1, 0.75), "the height given: {}", size(&s, note).1);
    type_lines(&mut s, note, 6);
    assert!(near(size(&s, note).1, grown), "six lines need more: {}", size(&s, note).1);
    choose(&mut s, note, "ResizeWithText");
    assert!(near(size(&s, note).1, 0.75), "without the words it is the height given: {}", size(&s, note).1);
}

/// A side pulled in past what the words need moves nothing: the side across from it stays.
#[test]
fn a_note_pulled_smaller_than_its_words_keeps_its_place() {
    let (mut s, note) = one(NOTE);
    let page = first_page(&s);
    type_lines(&mut s, note, 6);
    let (was, grown) = (pin(&s, note), size(&s, note).1);
    let low = was.1 - grown / 2.0;
    for (y, what) in [(low + 0.4, "the lower side"), (low, "the upper side")] {
        run(&mut s, "shape.resize", json!({ "id": note, "page": page, "x": was.0 - 0.5, "y": y, "width": 1.0, "height": grown - 0.4 }));
        let now = (pin(&s, note), size(&s, note).1);
        assert!(near(now.1, grown) && near(now.0.1, was.1) && near(now.0.0, was.0), "{what} pulled in: {now:?} is not {was:?}, {grown}");
    }
}

/// M13, V8: the leader is dotted under a theme and under each line format of the note, which its bracket takes. The colour of the note is the leader's too.
#[test]
fn the_leader_stays_dotted_whatever_the_note_is_given() {
    let (mut s, note) = one(NOTE);
    let page = first_page(&s);
    let pattern = |s: &Session, member: u32| number(s, &note_at(s, note).child(member), &CellAddr::direct("LinePattern"));
    let patterns = |s: &Session| (pattern(s, BRACKET), pattern(s, LEADER));
    assert_eq!(patterns(&s), (1.0, 3.0), "as it is dropped");
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    // The bracket's is the theme's to say now, and no number.
    assert_eq!(pattern(&s, LEADER), 3.0, "under a theme");
    run(&mut s, "shape.format", json!({ "ids": [note], "page": page, "pattern": 2, "line": "#C00000" }));
    assert_eq!(patterns(&s), (2.0, 3.0), "dashed");
    let colour = |member: u32| {
        let at = note_at(&s, note).child(member);
        let found = Resolver::new(s.document().unwrap()).resolve(&SheetRef::Shape(at), &CellAddr::direct("LineColor")).unwrap().value.cell.cloned();
        found.and_then(|cell| cell.value).map(|value| value.text().to_owned())
    };
    assert_eq!(colour(LEADER), colour(BRACKET), "one colour");
    run(&mut s, "shape.format", json!({ "ids": [note], "page": page, "line": "none" }));
    assert_eq!(patterns(&s), (0.0, 3.0), "no line");
}

/// The height, the side and the handle come back from each format, with the item off, and go on working.
#[test]
fn a_note_keeps_its_height_its_side_and_its_handle_through_a_file() {
    let dir = Dir::new();
    for name in FILES {
        let (mut s, note) = one(NOTE);
        type_lines(&mut s, note, 6);
        let grown = size(&s, note).1;
        choose(&mut s, note, "ResizeWithText");
        choose(&mut s, note, "OrientTop");
        let page = first_page(&s);
        let handle = run(&mut s, "shape.controls", json!({ "id": note, "page": page }))["handles"].clone();
        let (mut back, note) = reopened(&mut s, &dir, name);
        assert!(near(size(&back, note).1, HEIGHT) && near(side(&back, note), 1.0), "{name}: {:?}, side {}", size(&back, note), side(&back, note));
        let page = first_page(&back);
        let again = run(&mut back, "shape.controls", json!({ "id": note, "page": page }))["handles"].clone();
        assert_eq!((&again[0]["row"], &again[0]["tip"]), (&handle[0]["row"], &handle[0]["tip"]), "{name}");
        assert!(near(again[0]["x"].as_f64().unwrap(), handle[0]["x"].as_f64().unwrap()), "{name}: {again} is not {handle}");
        assert_eq!(ticks_of(&mut back, note), ["OrientTop"], "{name}");
        choose(&mut back, note, "ResizeWithText");
        assert!(near(size(&back, note).1, grown), "{name}: on again, {} and not {grown}", size(&back, note).1);
        choose(&mut back, note, "OrientRight");
        assert!(near(side(&back, note), 4.0), "{name}");
    }
}

/// The note of an older drawing is tied and follows as before: nothing is written into its figure, its words change no height, and a save with no edit gives the file it was read from.
#[test]
fn a_note_of_an_older_drawing_stays_as_it_is() {
    let mut s = session();
    let page = first_page(&s);
    let older = s
        .edit_view("test", |doc: &mut Document| {
            let made = draw::drop_shape(doc, page, &OLDER, CENTRE.0, CENTRE.1).unwrap();
            let at = doc.find_shape(Owner::Page(page), made.id).unwrap();
            let shape = draw::shape_mut(doc, page, &at.path).unwrap();
            for (row, words) in [("msvStructureType", "Callout"), ("msvShapeCategories", "Text Annotation")] {
                let cell = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(words)).with_unit("STR");
                shape.counted_sheet().set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
            }
            Ok((made.id, true))
        })
        .unwrap();
    type_lines(&mut s, older, 6);
    assert_eq!(size(&s, older), (WIDTH, HEIGHT), "its height is its own");
    let dir = Dir::new();
    for name in FILES {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let written = std::fs::read(&path).unwrap();
        let mut again = Session::new();
        run(&mut again, "file.open", json!({ "path": path }));
        run(&mut again, "file.save", json!({}));
        assert_eq!(std::fs::read(&path).unwrap(), written, "{name}: a save with no edit");
    }
    let task = drop_at(&mut s, "bpmn.task", (CENTRE.0, CENTRE.1 - 2.0));
    run(&mut s, "callout.attach", json!({ "id": older, "target": task, "page": page }));
    let list = run(&mut s, "callout.list", json!({ "id": older, "page": page }));
    assert_eq!((list["target"].as_u64(), &list["tip"]), (Some(u64::from(task)), &Value::Null), "{list}");
    let scratch = diacraft_doc::SectionKey::new("Scratch", None);
    assert!(s.document().unwrap().shape(&note_at(&s, older)).unwrap().sheet.section(&scratch).is_none(), "nothing is written into its figure");
    run(&mut s, "shape.move", json!({ "ids": [task], "page": page, "dx": -1.0, "dy": 0.0 }));
    assert!(near(pin(&s, older).0, CENTRE.0 - 1.0), "it goes along with the task");
}
