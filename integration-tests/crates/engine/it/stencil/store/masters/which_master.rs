//! **Which master of the drawing a drop from a stencil file takes**: the drawing's own where it is the stencil's by name, by `UniqueID` or, with no `UniqueID`, by `BaseID`; else the stencil's
//! master comes in beside it. So a shape that is dropped has the look of the stencil it comes from, whichever side was changed since the last drop.
//!
//! Every stencil is built in code: the master `Thing`, a box that is red, green or blue. Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Master, Owner, RawAttrs, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, box_cells, open};
use crate::{blank_session, check_session, run};

// ---------------------------------------------------------------------------------------------------------------------------------- the masters

/// The `BaseID` of Thing, and that of a master that is no Thing.
pub(crate) const BASE: &str = "{B0000000-0000-4000-8000-000000000001}";
pub(crate) const OTHER_BASE: &str = "{B0000000-0000-4000-8000-000000000002}";

/// The `UniqueID` of Thing as the stencil has it first, after one change and after two.
pub(crate) const FIRST: &str = "{A1000000-0001-4001-8000-000000000001}";
pub(crate) const SECOND: &str = "{A2000000-0002-8002-8000-000000000002}";
pub(crate) const THIRD: &str = "{A3000000-0003-8003-8000-000000000003}";

/// The colours of the boxes, by their number in the colour table every drawing has.
pub(crate) const RED: &str = "2";
pub(crate) const GREEN: &str = "3";
pub(crate) const BLUE: &str = "4";

// ------------------------------------------------------------------------------------------------------------------------------ the tick by name

const TICKED: &str = r#" MatchByName="1""#;

/// The master `id`, called `name`, of a box filled with `colour`, with these attributes.
pub(crate) fn boxed(id: u32, name: &str, attrs: &str, colour: &str) -> MasterSpec {
    let look = format!(r#"<Cell N="LinePattern" V="1"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="{colour}"/>"#);
    MasterSpec::new(id, name).attrs(attrs).shapes(&shape(5, &format!("{look}{}", box_cells(1.0, 1.0))))
}

/// The attributes of a master that has both ids.
pub(crate) fn both(unique: &str, base: &str) -> String {
    format!(r#" UniqueID="{unique}" BaseID="{base}""#)
}

/// A stencil file of these masters.
pub(crate) fn stencil(masters: Vec<MasterSpec>) -> Vec<u8> {
    masters.into_iter().fold(VsdxBuilder::new().document_type(CT_STENCIL), VsdxBuilder::master).build()
}

/// The stencil file of the one master Thing.
pub(crate) fn thing(unique: &str, colour: &str) -> Vec<u8> {
    stencil(vec![boxed(1, "Thing", &both(unique, BASE), colour)])
}

/// Drops `master` of the stencil file `bytes`, which is opened for it and closed again.
pub(crate) fn drop_master(s: &mut Session, bytes: &[u8], master: &str) -> Value {
    let dir = Dir::new();
    let stencil = open(s, &dir.write("things.vssx", bytes))["id"].clone();
    let page = doc(s).pages.iter().next().unwrap().id;
    let made = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": page, "x": 3.0, "y": 3.0}));
    run(s, "stencil.close", json!({"id": stencil}));
    assert_eq!(check_session(s), Ok(()));
    made
}

/// Drops Thing of the stencil file `bytes` → the shape.
pub(crate) fn drop_thing(s: &mut Session, bytes: &[u8]) -> u32 {
    id_of(&drop_master(s, bytes, "Thing"))
}

/// A drawing with one shape of the red Thing.
pub(crate) fn with_red() -> (Session, u32) {
    let mut s = blank_session();
    let first = drop_thing(&mut s, &thing(FIRST, RED));
    (s, first)
}

// ---------------------------------------------------------------------------------------------------------------------------------- the drawing

/// The colour the shape `id` of the first page is filled with, in a word.
pub(crate) fn look(s: &Session, id: u32) -> &'static str {
    let d = doc(s);
    let page = d.pages.iter().next().unwrap().id;
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    colour_word(d, &SheetRef::Shape(at))
}

/// The colour `sheet` is filled with, in a word.
fn colour_word(d: &Document, sheet: &SheetRef) -> &'static str {
    let found = Resolver::new(d).resolve(sheet, &CellAddr::direct("FillForegnd")).expect("a fill");
    let text = found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_uppercase()).unwrap_or_default();
    match text.as_str() {
        "2" | "#FF0000" => "red",
        "3" | "#00FF00" => "green",
        "4" | "#0000FF" => "blue",
        other => panic!("the fill is {other}"),
    }
}

/// The colour of the first shape of the master at place `at`, in a word.
pub(crate) fn master_look(s: &Session, at: usize) -> &'static str {
    let d = doc(s);
    let master = d.masters.get(at).unwrap();
    let shape = master.shapes.get(0).unwrap().id;
    colour_word(d, &SheetRef::Shape(d.find_shape(Owner::Master(master.id), shape).unwrap()))
}

fn text_of(value: Option<&str>) -> String {
    value.unwrap_or_default().to_owned()
}

/// The universal name of each master of the drawing.
pub(crate) fn names(s: &Session) -> Vec<String> {
    doc(s).masters.iter().map(|m| text_of(m.name_u.as_deref())).collect()
}

/// The `UniqueID` of the master at place `at`.
pub(crate) fn unique(s: &Session, at: usize) -> String {
    text_of(doc(s).masters.get(at).unwrap().unique_id.as_deref())
}

/// The `BaseID` of each master of the drawing.
pub(crate) fn bases(s: &Session) -> Vec<String> {
    doc(s).masters.iter().map(|m| text_of(m.raw.get("BaseID"))).collect()
}

/// The name of the master that the shape `id` of the first page is an instance of.
pub(crate) fn master_of(s: &Session, id: u32) -> String {
    let d = doc(s);
    let page = d.pages.iter().next().unwrap().id;
    let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    text_of(d.master(shape.master.unwrap()).unwrap().name_u.as_deref())
}

/// Changes the master at place `at` as a file may hold it, by no command of the app.
pub(crate) fn rewrite_master(s: &mut Session, at: usize, change: impl FnOnce(&mut Master)) {
    s.edit("test: a master as a file holds it", |d| {
        change(Arc::make_mut(d.masters.get_mut(at).unwrap()));
        Ok(())
    })
    .unwrap();
}

/// Gives the master another `UniqueID`, or none.
pub(crate) fn set_unique(master: &mut Master, unique: Option<&str>) {
    master.unique_id = unique.map(Arc::from);
}

/// Gives the master another `BaseID`.
pub(crate) fn set_base(master: &mut Master, base: &str) {
    let pairs = master.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { base.to_owned() } else { value.to_owned() }));
    master.raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
}

/// Changes the colour of the master at place `at` of the drawing as a person does, in its master window.
pub(crate) fn paint(s: &mut Session, at: usize, colour: &str) {
    let master = doc(s).masters.get(at).unwrap();
    let (id, shape) = (master.id, master.shapes.get(0).unwrap().id);
    run(s, "master.edit", json!({"master": id}));
    run(s, "sheet.set_cell", json!({"id": shape, "page": 1, "cell": "FillForegnd", "formula": colour}));
    run(s, "master.close", json!({"update": true}));
    assert_eq!(check_session(s), Ok(()));
}

/// Saves the drawing as `file` and opens the file in a new session.
pub(crate) fn reopened(s: &mut Session, dir: &Dir, file: &str) -> Session {
    let path = dir.path(file);
    run(s, "file.save_as", json!({"path": path}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    again
}

/// The first three groups of a GUID, in capitals: all that tells two of them apart.
pub(crate) fn groups(guid: &str) -> String {
    guid.trim().split('-').take(3).collect::<Vec<_>>().join("-").to_ascii_uppercase()
}

/// The digit the group `at` of a GUID begins with.
pub(crate) fn digit(guid: &str, at: usize) -> char {
    guid.split('-').nth(at).and_then(|group| group.chars().next()).unwrap_or_else(|| panic!("{guid} has no group {at}"))
}

// ------------------------------------------------------------------------------------------------------------------------- a change of the stencil

/// Catches a drop that goes by the `BaseID` alone and gives the drawing's old look, a copy that is not found again after a save, and shapes on the page that change with the stencil.
#[test]
fn a_master_changed_in_the_stencil_comes_in_beside_the_one_the_drawing_has() {
    let blue = thing(SECOND, BLUE);
    let (mut s, first) = with_red();
    let second = drop_thing(&mut s, &blue);
    assert_eq!((look(&s, first), look(&s, second)), ("red", "blue"));
    assert_eq!(names(&s), ["Thing", "Thing.2"]);
    assert_eq!(doc(&s).masters.iter().map(|m| text_of(m.name.as_deref())).collect::<Vec<_>>(), ["Thing", "Thing.2"]);
    assert_eq!((unique(&s, 0), unique(&s, 1)), (FIRST.to_owned(), SECOND.to_owned()));
    assert_eq!(bases(&s), [BASE, BASE]);
    let third = drop_thing(&mut s, &blue);
    assert_eq!((master_of(&s, third), names(&s).len()), ("Thing.2".to_owned(), 2), "a second drop adds none");

    for file in ["things.diacraft", "things.vsdx", "things.odg"] {
        let dir = Dir::new();
        let mut again = reopened(&mut s, &dir, file);
        let more = drop_thing(&mut again, &blue);
        assert_eq!((look(&again, more), names(&again)), ("blue", names(&s)), "{file}");
    }

    let green = drop_thing(&mut s, &thing(THIRD, GREEN));
    assert_eq!((look(&s, first), look(&s, second), look(&s, green)), ("red", "blue", "green"));
    assert_eq!(names(&s), ["Thing", "Thing.2", "Thing.3"]);
}

/// The whole of it by commands: a stencil open for editing, its master changed in a master window. Catches a change that leaves the stencil's master with the `UniqueID` it had.
#[test]
fn a_master_edited_in_its_stencil_is_dropped_with_its_new_look() {
    let dir = Dir::new();
    let mut s = blank_session();
    let stencil = open(&mut s, &dir.write("things.vssx", &thing(FIRST, RED)))["id"].clone();
    let put = |s: &mut Session| id_of(&run(s, "shape.drop", json!({"master": "Thing", "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0})));
    let first = put(&mut s);
    run(&mut s, "stencil.edit", json!({"stencil": stencil}));
    run(&mut s, "master.edit", json!({"stencil": stencil, "master": "Thing"}));
    run(&mut s, "sheet.set_cell", json!({"id": 5, "page": 1, "cell": "FillForegnd", "formula": BLUE}));
    run(&mut s, "master.close", json!({"update": true}));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    let second = put(&mut s);
    assert_eq!((look(&s, first), look(&s, second)), ("red", "blue"));
    assert_eq!(names(&s), ["Thing", "Thing.2"]);
    put(&mut s);
    assert_eq!(names(&s).len(), 2, "a further drop adds none");
}

/// Catches a drop that follows a change of the drawing's own master, and a copy that takes the stencil's `UniqueID` away.
#[test]
fn a_master_changed_in_the_drawing_stays_and_the_next_drop_has_the_look_of_the_stencil() {
    let red = thing(FIRST, RED);
    let (mut s, first) = with_red();
    paint(&mut s, 0, GREEN);
    assert_eq!(look(&s, first), "green");
    let second = drop_thing(&mut s, &red);
    assert_eq!((look(&s, first), look(&s, second)), ("green", "red"));
    assert_eq!(names(&s), ["Thing", "Thing.2"]);
    assert_ne!(groups(&unique(&s, 0)), groups(FIRST), "the changed master has another one");
    assert_eq!(unique(&s, 1), FIRST);
    assert_eq!(bases(&s), [BASE, BASE]);
    drop_thing(&mut s, &red);
    assert_eq!(names(&s).len(), 2, "a further drop adds none");
}

/// The same between two drawings, in both directions. Catches a paste that gives the shapes the look of the target's master of the `BaseID`.
#[test]
fn a_shape_pasted_into_a_drawing_with_another_version_of_its_master_keeps_its_look() {
    let version = |unique: &str, colour: &str| {
        let mut s = blank_session();
        let id = drop_thing(&mut s, &thing(unique, colour));
        (s, id)
    };
    let (red, blue) = ((FIRST, RED, "red"), (SECOND, BLUE, "blue"));
    for (theirs, ours) in [(red, blue), (blue, red)] {
        let (mut source, copied) = version(theirs.0, theirs.1);
        let (mut target, own) = version(ours.0, ours.1);
        run(&mut source, "edit.copy", json!({"ids": [copied]}));
        let bytes = fragment_of(&source);
        for _ in 0..2 {
            let answer = paste_from(&mut target, &bytes);
            let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
            assert_eq!((look(&target, own), look(&target, pasted)), (ours.2, theirs.2));
            assert_eq!(names(&target), ["Thing", "Thing.2"]);
            assert_eq!((unique(&target, 0).as_str(), unique(&target, 1).as_str()), (ours.0, theirs.0));
            assert_eq!(bases(&target), [BASE, BASE]);
        }
    }
}

/// Ticks Match master by name on drop for the drawing's Thing.
fn tick(s: &mut Session) {
    run(s, "master.properties", json!({"master": "Thing", "match_by_name": true}));
}

/// The box Match master by name on drop counts in the drawing. Catches a tick of the stencil's master that is taken for the drawing's.
#[test]
fn a_tick_of_the_stencils_master_alone_says_nothing() {
    let (mut s, _) = with_red();
    let ticked = stencil(vec![boxed(1, "Thing", &format!("{}{TICKED}", both(SECOND, BASE)), BLUE)]);
    let second = drop_thing(&mut s, &ticked);
    assert_eq!((look(&s, second), names(&s)), ("blue", vec!["Thing".to_owned(), "Thing.2".to_owned()]));
}

/// Catches a tick that is not looked at, names compared letter for letter, the `Name` taken where the master has a `NameU`, and ids that are asked for all the same.
#[test]
fn a_ticked_master_of_the_drawing_is_taken_by_its_name_whatever_its_ids_are() {
    let named = |name: &str| stencil(vec![boxed(1, name, &both(SECOND, BASE), BLUE)]);
    for (what, bytes, master) in [
        ("the stencil as it was", thing(FIRST, RED), "Thing"),
        ("the stencil changed too", named("Thing"), "Thing"),
        ("another case", named("THING"), "THING"),
    ] {
        let (mut s, _) = with_red();
        paint(&mut s, 0, GREEN);
        tick(&mut s);
        let next = id_of(&drop_master(&mut s, &bytes, master));
        assert_eq!((look(&s, next), names(&s).len()), ("green", 1), "{what}");
    }

    let (mut s, _) = with_red();
    paint(&mut s, 0, GREEN);
    tick(&mut s);
    rewrite_master(&mut s, 0, |m| m.name = Some(Arc::from("Box")));
    let next = drop_thing(&mut s, &named("Thing"));
    assert_eq!((look(&s, next), names(&s).len()), ("green", 1), "the `NameU` is the name that counts");

    rewrite_master(&mut s, 0, |m| set_base(m, OTHER_BASE));
    let next = drop_thing(&mut s, &named("Thing"));
    assert_eq!((look(&s, next), names(&s).len()), ("green", 1), "with another `BaseID` too");

    rewrite_master(&mut s, 0, |m| m.name_u = None);
    let next = id_of(&drop_master(&mut s, &named("Box"), "Box"));
    assert_eq!((look(&s, next), names(&s).len()), ("green", 1), "the `Name` stands for a missing `NameU`");
    let next = drop_thing(&mut s, &named("Thing"));
    assert_eq!((look(&s, next), names(&s).len()), ("blue", 2), "and Box is no Thing");
}

/// A copy keeps the tick its master has. Catches a tick that is lost on the way.
#[test]
fn a_tick_that_came_with_the_first_drop_counts_for_the_next() {
    let ticked = |unique: &str, colour: &str| stencil(vec![boxed(1, "Thing", &format!("{}{TICKED}", both(unique, BASE)), colour)]);
    let mut s = blank_session();
    drop_thing(&mut s, &ticked(FIRST, RED));
    let next = drop_thing(&mut s, &ticked(SECOND, BLUE));
    assert_eq!((look(&s, next), names(&s).len()), ("red", 1));
}

// ------------------------------------------------------------------------------------------------------------------------------------- the ids

/// Another program may keep the first three groups of a `UniqueID` alone. Catches the whole text compared.
#[test]
fn a_unique_id_is_compared_by_its_first_three_groups_in_any_case() {
    for (theirs, held) in [(FIRST, "{a1000000-0001-4001-8e40-00608cf305b2}"), (SECOND, "{A2000000-0002-8002-8E40-00608CF305B2}")] {
        let (mut s, _) = with_red();
        rewrite_master(&mut s, 0, |m| set_unique(m, Some(held)));
        drop_thing(&mut s, &thing(theirs, RED));
        assert_eq!(names(&s), ["Thing"], "{held}");
    }
}

/// Catches a drop that looks for the stencil's `UniqueID` alone and adds one more copy each time.
#[test]
fn a_copy_that_took_another_unique_id_is_found_by_it() {
    let red = thing(FIRST, RED);
    let other = stencil(vec![boxed(1, "Other", &both("{A1000000-0001-4001-8000-0000000000FF}", OTHER_BASE), BLUE)]);
    let mut s = blank_session();
    drop_master(&mut s, &other, "Other");
    let answer = drop_master(&mut s, &red, "Thing");
    let given = unique(&s, 1);
    assert_ne!(groups(&given), groups(FIRST));
    assert_eq!(digit(&given, 2), '4', "{given}");
    assert!(answer["notes"].as_array().unwrap().iter().any(|note| note.as_str().unwrap().contains("UniqueID")), "{answer}");
    drop_thing(&mut s, &red);
    assert_eq!(names(&s), ["Other", "Thing"], "a second drop adds none");
    // A master that DiaCraft or another program changed stays a changed one by the first digit of the third group.
    for (theirs, clashing, kind) in [
        ("{A1000000-0001-8001-8000-000000000001}", "{A1000000-0001-8001-8000-0000000000FF}", '8'),
        ("{A1000000-0005-0000-8E40-00608CF305B2}", "{A1000000-0005-0000-8E40-00608CF305B3}", '0'),
    ] {
        let mut s = blank_session();
        drop_master(&mut s, &stencil(vec![boxed(1, "Other", &both(clashing, OTHER_BASE), BLUE)]), "Other");
        for _ in 0..2 {
            let next = drop_thing(&mut s, &thing(theirs, GREEN));
            assert_eq!((look(&s, next), names(&s)), ("green", vec!["Other".to_owned(), "Thing".to_owned()]), "{theirs}");
        }
        assert_eq!(digit(&unique(&s, 1), 2), kind, "{}", unique(&s, 1));
    }
}

/// Catches a `BaseID` that is looked at only where both masters have a `UniqueID`, or never.
#[test]
fn a_missing_unique_id_leaves_the_base_id_to_decide() {
    let (mut s, _) = with_red();
    rewrite_master(&mut s, 0, |m| set_unique(m, None));
    drop_thing(&mut s, &thing(FIRST, RED));
    assert_eq!(names(&s), ["Thing"], "the drawing's master has none");

    let (mut s, _) = with_red();
    let bare = stencil(vec![boxed(1, "Thing", &format!(r#" BaseID="{BASE}""#), RED)]);
    drop_thing(&mut s, &bare);
    assert_eq!(names(&s), ["Thing"], "the stencil's has none");

    // Of several of the `BaseID` it is the one with the name, though another stands before it.
    let mut s = blank_session();
    let pair = stencil(vec![boxed(1, "Else", &both(FIRST, BASE), RED), boxed(2, "Thing", &both(SECOND, BASE), BLUE)]);
    drop_master(&mut s, &pair, "Else");
    drop_master(&mut s, &pair, "Thing");
    assert_eq!(names(&s), ["Else", "Thing"]);
    let next = drop_thing(&mut s, &bare);
    assert_eq!((look(&s, next), names(&s).len()), ("blue", 2));
}

/// Two masters of one `BaseID` in a stencil, as a stencil has that a shape was put into after a drop of a changed master. Catches a shape that lands on the other master.
#[test]
fn two_masters_of_one_base_id_in_a_stencil_stay_apart() {
    let pair = stencil(vec![boxed(1, "Thing", &both(FIRST, BASE), RED), boxed(2, "Thing.4", &both(SECOND, BASE), BLUE)]);
    let same_ids = stencil(vec![boxed(1, "Thing", &both(FIRST, BASE), RED), boxed(2, "Thing.4", &both(FIRST, BASE), BLUE)]);
    // The first three groups are what tells two of them apart.
    let near_ids =
        stencil(vec![boxed(1, "Thing", &both(FIRST, BASE), RED), boxed(2, "Thing.4", &both("{A1000000-0001-4001-9000-000000000009}", BASE), BLUE)]);
    for (what, bytes) in [("two `UniqueID`s", pair), ("one `UniqueID`", same_ids), ("two that begin alike", near_ids)] {
        let mut s = blank_session();
        for round in 0..2 {
            let red = drop_master(&mut s, &bytes, "Thing");
            let blue = drop_master(&mut s, &bytes, "Thing.4");
            assert_eq!((look(&s, id_of(&red)), look(&s, id_of(&blue))), ("red", "blue"), "{what}, round {round}");
            assert_eq!(names(&s), ["Thing", "Thing.4"], "{what}, round {round}");
        }
    }
}

/// Catches a drop from the Document Stencil that is judged as one from a file, and gives the ticked master of the name or the first of the `BaseID`.
#[test]
fn a_master_of_the_document_stencil_is_dropped_as_the_very_one() {
    let (mut s, _) = with_red();
    drop_thing(&mut s, &thing(SECOND, BLUE));
    rewrite_master(&mut s, 1, |m| m.name_u = Some(Arc::from("Thing")));
    tick(&mut s);
    let answer = run(&mut s, "shape.drop", json!({"master": "Thing.2", "stencil": "document", "page": 1, "x": 5.0, "y": 5.0}));
    assert_eq!((look(&s, id_of(&answer)), names(&s).len()), ("blue", 2));
}

/// A master with no id is known by what it holds, and a save gives its shapes other numbers where they start too low. Catches two masters for shapes of one drawing, of which one was copied before
/// the first save and one from the file.
#[test]
fn a_master_with_no_ids_is_one_whether_its_shape_was_copied_before_or_after_the_save() {
    for saved_first in [false, true] {
        let low = MasterSpec::new(1, "Thing").shapes(&shape(1, &box_cells(1.0, 1.0)));
        let mut source = blank_session();
        let made = drop_thing(&mut source, &stencil(vec![low]));
        let dir = Dir::new();
        run(&mut source, "edit.copy", json!({"ids": [made]}));
        let before = fragment_of(&source);
        let number = |s: &Session| doc(s).masters.get(0).unwrap().shapes.get(0).unwrap().id;
        assert_eq!(number(&source), 1);
        let mut file = reopened(&mut source, &dir, "out.vsdx");
        assert_eq!(number(&file), 5, "the numbers a save gives");
        run(&mut file, "edit.copy", json!({"ids": [made]}));
        let after = fragment_of(&file);

        let mut target = blank_session();
        let pastes = if saved_first { [&after, &before] } else { [&before, &after] };
        for bytes in pastes {
            paste_from(&mut target, bytes);
            assert_eq!(names(&target), ["Thing"], "the one of the file first: {saved_first}");
        }
        assert_eq!(check_session(&target), Ok(()));
    }
}

/// A copy whose master is gone from the drawing, where another version of it came in since. Catches a shape that takes the look of that version, and a master that comes back twice.
#[test]
fn a_copy_whose_master_is_gone_brings_it_back_beside_another_version() {
    let (mut s, first) = with_red();
    drop_shape(&mut s, "ellipse", 6.0, 6.0);
    run(&mut s, "edit.copy", json!({"ids": [first]}));
    run(&mut s, "shape.delete", json!({"ids": [first]}));
    run(&mut s, "master.delete", json!({"masters": ["Thing"]}));
    let blue = drop_thing(&mut s, &thing(SECOND, BLUE));
    for _ in 0..2 {
        let answer = run(&mut s, "edit.paste", json!({}));
        let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
        assert_eq!((look(&s, blue), look(&s, pasted)), ("blue", "red"));
        assert_eq!((names(&s).len(), master_of(&s, pasted)), (3, "Thing.1".to_owned()));
    }
    assert_eq!(check_session(&s), Ok(()));
}
