//! **A change of a master by a person gives it another `UniqueID`**: in the undo step of the change, with the `BaseID` as it was, in a form that says that DiaCraft made it. What
//! a command leaves as it was, a save, a theme and a move in the list are no change. What names the master by its `UniqueID` follows it.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use super::which_master::{
    BASE, BLUE, FIRST, GREEN, RED, bases, both, boxed, digit, drop_thing, groups, look, master_look, names, paint, reopened, stencil, thing, unique,
    with_red,
};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, LOOK, box_cells, open};
use crate::{blank_session, check_session, run};

/// A short icon of a form DiaCraft does not write.
const THEIRS: &str = "AAABAAEAAQEAAAEAIAAwAAAAFgAAACgAAAABAAAAAgAAAAEAIAAAAAAACAAAAAAAAAAAAAAAAAAAAAAAAAD/AAAAAA==";

/// A command and what it is given.
type Call = (&'static str, Value);

/// The master Thing of the drawing.
fn thing_id(s: &Session) -> u32 {
    doc(s).masters.iter().find(|m| m.name_u.as_deref() == Some("Thing")).unwrap().id
}

/// The formula the row `row` of `User` holds in `sheet`.
fn user_formula(d: &Document, sheet: &SheetRef, row: &str) -> String {
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let held = d.sheet_of(sheet).unwrap();
    match held.lookup(&addr) {
        diacraft_doc::Lookup::Found(cell) => cell.formula.text().unwrap_or_default().to_owned(),
        _ => panic!("no User.{row}"),
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------ the form

/// Catches a change that keeps the `UniqueID`, one that Undo or Redo makes anew, and one that is worked out from the old `UniqueID` alone: blue and green would then be one master.
#[test]
fn each_change_has_a_unique_id_of_its_own_that_undo_and_redo_give_back() {
    let (mut s, _) = with_red();
    paint(&mut s, 0, BLUE);
    let blue = unique(&s, 0);
    assert_ne!(groups(&blue), groups(FIRST));
    assert_eq!(digit(&blue, 2), '8', "{blue}");
    assert!(matches!(digit(&blue, 3), '8' | '9' | 'A' | 'B'), "{blue}");
    assert_eq!((blue.len(), bases(&s)), (38, vec![BASE.to_owned()]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(unique(&s, 0), FIRST);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(unique(&s, 0), blue);
    run(&mut s, "edit.undo", json!({}));
    paint(&mut s, 0, GREEN);
    let green = unique(&s, 0);
    assert!(groups(&green) != groups(&blue) && groups(&green) != groups(FIRST), "{green}");
    paint(&mut s, 0, BLUE);
    let last = unique(&s, 0);
    assert!(groups(&last) != groups(&green) && digit(&last, 2) == '8', "{last}");
}

/// A master with no `UniqueID` that is changed is another one than its stencil's. Catches one that stays without, which the next drop would take.
#[test]
fn a_changed_master_that_had_no_unique_id_gets_one() {
    let bare = stencil(vec![boxed(1, "Thing", &format!(r#" BaseID="{BASE}""#), RED)]);
    let mut s = blank_session();
    let first = drop_thing(&mut s, &bare);
    paint(&mut s, 0, GREEN);
    assert_eq!(digit(&unique(&s, 0), 2), '8', "{}", unique(&s, 0));
    assert_eq!((look(&s, first), names(&s).len()), ("green", 1));
}

/// Two copies of one master in a stencil, both made blue: catches two masters with one `UniqueID`.
#[test]
fn two_masters_changed_to_the_same_thing_stay_apart() {
    let (mut s, _) = with_red();
    s.edit("test: a twin", |d| {
        let mut twin = d.masters.get(0).unwrap().as_ref().clone();
        twin.id = 7;
        twin.name = Some(Arc::from("Twin"));
        twin.name_u = Some(Arc::from("Twin"));
        d.add_master(twin).unwrap();
        Ok(())
    })
    .unwrap();
    paint(&mut s, 0, BLUE);
    paint(&mut s, 1, BLUE);
    assert_ne!(groups(&unique(&s, 0)), groups(&unique(&s, 1)));
}

// ------------------------------------------------------------------------------------------------------------------------------ what is no change

/// A stencil file of Thing and Next, whose shapes are numbered from 1 and which have no icon: a save gives them an icon and other numbers.
fn numbered_from_one() -> Vec<u8> {
    let master = |id: u32, name: &str, unique: u32| {
        let attrs =
            format!(r#" UniqueID="{{A{unique}000000-0001-4001-8000-000000000001}}" BaseID="{{B{unique}000000-0000-4000-8000-000000000001}}""#);
        MasterSpec::new(id, name).attrs(&attrs).shapes(&shape(1, &format!("{LOOK}{}", box_cells(1.0, 1.0))))
    };
    VsdxBuilder::new().document_type(CT_STENCIL).master(master(1, "Thing", 1)).master(master(2, "Next", 2)).build()
}

/// Catches a `UniqueID` that changes with a command that changed nothing of the master: each drop after it would add one more.
#[test]
fn what_leaves_the_master_as_it_was_leaves_its_unique_id() {
    let bytes = numbered_from_one();
    let mut s = blank_session();
    for master in ["Thing", "Next"] {
        super::which_master::drop_master(&mut s, &bytes, master);
    }
    let id = thing_id(&s);
    let properties = json!({"master": id, "name": "Thing", "prompt": "Drag it", "icon_size": 2, "match_by_name": true});
    run(&mut s, "master.properties", properties.clone());
    let held = unique(&s, 0);
    let shape = doc(&s).master(id).unwrap().shapes.get(0).unwrap().id;
    let mut wrong = Vec::new();
    let mut told = |s: &Session, what: &str| {
        let at = doc(s).masters.iter().position(|m| m.name_u.as_deref() == Some("Thing")).unwrap();
        if unique(s, at) != held {
            wrong.push(format!("{what}: {}", unique(s, at)));
        }
    };

    run(&mut s, "master.edit", json!({"master": id}));
    run(&mut s, "master.close", json!({"update": true}));
    told(&s, "an update of a window where nothing was changed");

    let cell = |formula: &str| json!({"id": shape, "page": 1, "cell": "FillForegnd", "formula": formula});
    run(&mut s, "master.edit", json!({"master": id}));
    run(&mut s, "sheet.set_cell", cell("4"));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "master.close", json!({"update": true}));
    told(&s, "an update of a window where a change was undone");

    run(&mut s, "master.properties", properties);
    run(&mut s, "master.rename", json!({"master": id, "name": "Thing"}));
    told(&s, "the name and the properties it has");

    run(&mut s, "master.move", json!({"masters": [id], "to": 1}));
    told(&s, "a move of its tile");

    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    told(&s, "a theme");

    let dir = Dir::new();
    for file in ["out.vsdx", "out.odg", "out.diacraft"] {
        let again = reopened(&mut s, &dir, file);
        told(&s, &format!("a save as {file}"));
        told(&again, &format!("a save as {file} that is opened"));
    }
    assert!(wrong.is_empty(), "another `UniqueID` than {held} after\n{}", wrong.join("\n"));
}

// -------------------------------------------------------------------------------------------------------------------------------- what is a change

/// One command each that changes Thing. Catches a command that is forgotten, and one that gives the master a second new `UniqueID` or takes its `BaseID`.
#[test]
fn every_command_that_changes_a_master_gives_it_a_new_unique_id() {
    let define = ("shapedata.set_add", json!({"name": "Costs"}));
    let on = |cell: &str, formula: &str| json!({"master": 1, "id": 5, "cell": cell, "formula": formula});
    let cases: Vec<(&str, Vec<Call>, Call)> = vec![
        ("the name", vec![], ("master.rename", json!({"master": 1, "name": "Part"}))),
        ("the name in the properties", vec![], ("master.properties", json!({"master": 1, "name": "Part"}))),
        ("the prompt", vec![], ("master.properties", json!({"master": 1, "prompt": "Drag it"}))),
        ("a keyword", vec![], ("master.properties", json!({"master": 1, "keywords": "gadget"}))),
        ("the icon's size", vec![], ("master.properties", json!({"master": 1, "icon_size": 4}))),
        ("the place of the name", vec![], ("master.properties", json!({"master": 1, "align_name": 1}))),
        ("the box Match master by name on drop", vec![], ("master.properties", json!({"master": 1, "match_by_name": true}))),
        ("the prompt and the box", vec![], ("master.properties", json!({"master": 1, "prompt": "Drag it", "match_by_name": true}))),
        ("a page cell", vec![], ("sheet.set_cell", json!({"master": 1, "cell": "PageWidth", "formula": "3 in"}))),
        ("a cell of its shape", vec![], ("sheet.set_cell", on("Width", "2 in"))),
        ("two cells at once", vec![], ("sheet.set_cells", json!({"writes": [on("Width", "2 in"), on("Height", "2 in")]}))),
        ("a connection point", vec![], ("sheet.add_row", json!({"master": 1, "id": 5, "section": "Connections"}))),
        ("a connection point less", vec![], ("sheet.delete_row", json!({"master": 1, "id": 5, "section": "Connections", "row": 1}))),
        ("a section", vec![], ("sheet.add_section", json!({"master": 1, "id": 5, "section": "User"}))),
        ("a section less", vec![], ("sheet.delete_section", json!({"master": 1, "id": 5, "section": "Connections"}))),
        ("the alternative text", vec![], ("master.alt_text", json!({"id": 1, "description": "A box"}))),
        ("shape data", vec![define], ("shapedata.set_apply", json!({"sets": ["Costs"], "masters": [1]}))),
    ];
    let mut wrong = Vec::new();
    for (what, first, (command, params)) in cases {
        let (mut s, _) = with_red();
        for (command, params) in first {
            run(&mut s, command, params);
        }
        let steps = run(&mut s, "edit.history", json!({}))["undo"].as_array().unwrap().len();
        run(&mut s, command, params);
        assert_eq!(check_session(&s), Ok(()), "{what}");
        let given = unique(&s, 0);
        if groups(&given) == groups(FIRST) || digit(&given, 2) != '8' || bases(&s) != [BASE] {
            wrong.push(format!("{what}: {given}"));
        }
        assert_eq!(run(&mut s, "edit.history", json!({}))["undo"].as_array().unwrap().len(), steps + 1, "{what}: one step");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(unique(&s, 0), FIRST, "{what}: undone");
    }
    assert!(wrong.is_empty(), "no new `UniqueID` after\n{}", wrong.join("\n"));
}

/// A write to a shape of the page whose master stays as it is. Catches a new `UniqueID` for each write of the page.
#[test]
fn a_change_of_a_shape_of_the_page_is_none_of_its_master() {
    let (mut s, first) = with_red();
    run(&mut s, "sheet.set_cell", json!({"id": first, "page": 1, "cell": "Width", "formula": "4 in"}));
    run(&mut s, "shape.format", json!({"ids": [first], "fill": "#00FF00"}));
    assert_eq!(unique(&s, 0), FIRST);
}

/// The same in a stencil that is open for editing, where the copies in a list keep apart as well. Catches a copy of a changed master that counts as an unchanged one.
#[test]
fn a_copy_beside_its_master_has_a_unique_id_of_the_same_kind() {
    for (held, kind) in [(FIRST, '4'), ("{A1000000-0001-8001-8000-000000000001}", '8'), ("{A1000000-0005-0000-8E40-00608CF305B2}", '0')] {
        let dir = Dir::new();
        let mut s = blank_session();
        let stencil = open(&mut s, &dir.write("things.vssx", &thing(held, RED)))["id"].clone();
        run(&mut s, "stencil.edit", json!({"stencil": stencil}));
        run(&mut s, "master.copy_to", json!({"from": stencil, "masters": ["Thing"], "stencil": stencil}));
        let path = dir.path("two.vssx");
        run(&mut s, "stencil.save_as", json!({"stencil": stencil, "path": path}));
        let (written, _) = diacraft_vsdx::read(&std::fs::read(&path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap();
        let ids: Vec<String> = written.masters.iter().map(|m| m.unique_id.as_deref().unwrap().to_owned()).collect();
        assert_eq!(ids.len(), 2, "{ids:?}");
        assert_eq!(ids[0], held);
        assert!(groups(&ids[1]) != groups(held) && digit(&ids[1], 2) == kind, "{ids:?}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- what follows it

/// A formula that names the master by its `UniqueID` names the new one after the change, on a shape, a page, a style and a master. Catches a `USE` that finds no master any more.
#[test]
fn a_use_of_the_unique_id_names_the_new_one_after_the_change_and_the_old_one_after_an_undo() {
    let (mut s, first) = with_red();
    drop_shape(&mut s, "ellipse", 6.0, 6.0);
    let ellipse = doc(&s).masters.get(1).unwrap().id;
    let sheets = [
        ("a shape", json!({"id": first, "page": 1}), SheetRef::Shape(doc(&s).find_shape(Owner::Page(1), first).unwrap())),
        ("a page", json!({"page": 1}), SheetRef::Page(1)),
        ("a master", json!({"master": ellipse}), SheetRef::Master(ellipse)),
        ("the document", json!({"document": true}), SheetRef::Document),
        // The last one: what the style has, the sheets above take from it.
        ("a style", json!({"style": 0}), SheetRef::Style(0)),
    ];
    let with = |place: &Value, more: Value| {
        let mut params = place.as_object().unwrap().clone();
        params.extend(more.as_object().unwrap().clone());
        Value::Object(params)
    };
    // The text is that of the file, in another case: a `UniqueID` is no text of its own.
    let held = format!("USE({})", FIRST.to_ascii_lowercase());
    for (what, place, sheet) in &sheets {
        // Refused where the sheet or what it comes from has the section: the row can be added there either way.
        s.execute("sheet.add_section", &with(place, json!({"section": "User"}))).ok();
        run(&mut s, "sheet.add_row", with(place, json!({"section": "User", "name": "Named"})));
        run(&mut s, "sheet.set_cell", with(place, json!({"cell": "User.Named", "formula": held})));
        assert_eq!(user_formula(doc(&s), sheet, "Named"), held, "{what}");
    }
    let other = unique(&s, 1);
    let before = doc(&s).clone();
    paint(&mut s, 0, GREEN);
    let given = unique(&s, 0);
    for (what, _, sheet) in &sheets {
        let formula = user_formula(doc(&s), sheet, "Named");
        assert_eq!(formula.to_ascii_uppercase(), format!("USE({given})"), "{what}");
        let named = formula.trim_start_matches("USE(").trim_end_matches(')');
        assert_eq!(doc(&s).master_by_use(named).map(|m| m.id), Some(thing_id(&s)), "{what}: it finds the master");
    }
    assert_eq!(unique(&s, 1), other, "a master that only names it is not changed by hand");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo takes all of it back");
}

// ------------------------------------------------------------------------------------------------------ what knows a master by its `UniqueID`

/// Catches a paste that puts the master of the copy back beside the one that was changed since.
#[test]
fn a_copy_made_before_the_change_is_pasted_with_the_look_after_it() {
    let (mut s, first) = with_red();
    run(&mut s, "edit.copy", json!({"ids": [first]}));
    paint(&mut s, 0, GREEN);
    let answer = run(&mut s, "edit.paste", json!({}));
    let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!((look(&s, pasted), names(&s)), ("green", vec!["Thing".to_owned()]));
    // After an undo that took the change back the same copy is red again, still of the one master.
    for _ in 0..2 {
        run(&mut s, "edit.undo", json!({}));
    }
    let answer = run(&mut s, "edit.paste", json!({}));
    let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!((look(&s, pasted), names(&s).len()), ("red", 1));
}

/// A master with no `BaseID` is known by its name or its shapes. Catches a paste that puts the old Thing back beside the one that was renamed since the copy.
#[test]
fn a_copy_made_before_a_rename_is_pasted_on_the_renamed_master() {
    for attrs in [String::new(), format!(r#" UniqueID="{FIRST}""#), both(FIRST, BASE)] {
        let mut s = blank_session();
        let first = drop_thing(&mut s, &stencil(vec![boxed(1, "Thing", &attrs, RED)]));
        run(&mut s, "edit.copy", json!({"ids": [first]}));
        run(&mut s, "master.rename", json!({"master": "Thing", "name": "Part"}));
        let answer = run(&mut s, "edit.paste", json!({}));
        let pasted = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
        // One master, which keeps its universal name (`names`) under the new name.
        assert_eq!((look(&s, pasted), names(&s)), ("red", vec!["Thing".to_owned()]), "{attrs}");
        assert_eq!(doc(&s).masters.iter().next().and_then(|m| m.name.as_deref()), Some("Part"), "{attrs}");
    }
}

/// The masters of the file at `path`.
fn masters_of(path: &str) -> Vec<diacraft_doc::Master> {
    let (read, _) = diacraft_vsdx::read(&std::fs::read(path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap();
    read.masters.iter().map(|m| m.as_ref().clone()).collect()
}

/// Catches a save that does not know the file's master by its new `UniqueID`, and keeps the icon of the shape it was.
#[test]
fn a_save_keeps_the_icon_of_a_ticked_master_and_draws_that_of_a_repainted_one() {
    let dir = Dir::new();
    let master = boxed(1, "Thing", &both(FIRST, BASE), RED).icon(THEIRS);
    let bytes = VsdxBuilder::new().master(master).page(PageSpec::new(1, "Page-1").shapes(r#"<Shape ID="1" Type="Shape" Master="1"/>"#)).build();
    let path = dir.write("things.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "master.properties", json!({"master": 1, "match_by_name": true}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(masters_of(&path)[0].icon.as_deref(), Some(THEIRS), "the shape is as it was");
    paint(&mut s, 0, GREEN);
    run(&mut s, "file.save", json!({}));
    let icon = masters_of(&path)[0].icon.clone();
    assert!(icon.is_some() && icon.as_deref() != Some(THEIRS), "{icon:?}");
}

/// A master with no prompt is given its name as one in a stencil file, and the drawing is not changed by it. Catches a prompt the file holds that a change of the master's look replaces.
#[test]
fn a_save_keeps_the_prompt_the_stencil_file_has_for_a_changed_master() {
    let prompt = |path: &str| masters_of(path)[0].raw.get("Prompt").map(str::to_owned);
    // The master with both ids, and one with neither, which its name no longer finds.
    for attrs in [both(FIRST, BASE), String::new()] {
        let dir = Dir::new();
        let mut s = blank_session();
        let made = drop_thing(&mut s, &stencil(vec![boxed(1, "Thing", &attrs, RED)]));
        let path = dir.path("things.vssx");
        run(&mut s, "file.save_as", json!({"path": path}));
        assert_eq!(prompt(&path).as_deref(), Some("Thing"));
        run(&mut s, "master.rename", json!({"master": "Thing", "name": "Part"}));
        run(&mut s, "file.save", json!({}));
        assert_eq!(prompt(&path).as_deref(), Some("Thing"), "the prompt the file has: {attrs}");
        assert_eq!((look(&s, made), master_look(&s, 0)), ("red", "red"));
    }
}

/// Compare Drawings pairs a master with itself after it was changed. Catches the old Thing paired with the copy that a drop brought in beside the changed one, which then reads as added.
#[test]
fn a_comparison_pairs_a_changed_master_with_the_one_it_was() {
    let red = thing(FIRST, RED);
    let (mut s, _) = with_red();
    let older = doc(&s).clone();
    paint(&mut s, 0, GREEN);
    let next = drop_thing(&mut s, &red);
    run(&mut s, "shape.delete", json!({"ids": [next]}));
    let answer = diacraft_engine::diff::compare(doc(&s), &older, ("new", "old"), &diacraft_engine::diff::Request::default());
    let words: Vec<String> = answer.items.iter().filter(|item| item.kind.id() == "masters").map(|item| item.words.clone()).collect();
    assert_eq!(words.len(), 2, "{words:?}");
    assert!(words.iter().any(|w| w.starts_with("Master Thing ") && w.contains("changed")), "{words:?}");
    assert!(words.iter().any(|w| w.starts_with("Master Thing.2 ") && w.contains("added")), "{words:?}");
}

/// Catches a drawing that takes the wrong master for the one of its page: two of a stencil's masters stay two after a change of one, whatever the page is asked for.
#[test]
fn a_shape_answers_to_the_changed_master_after_a_save_in_each_format() {
    let (mut s, first) = with_red();
    paint(&mut s, 0, GREEN);
    let given = unique(&s, 0);
    drop_thing(&mut s, &thing(FIRST, RED));
    let dir = Dir::new();
    for file in ["out.vsdx", "out.odg", "out.diacraft"] {
        let mut again = reopened(&mut s, &dir, file);
        assert_eq!((look(&again, first), unique(&again, 0)), ("green", given.clone()), "{file}");
        let next = drop_thing(&mut again, &thing(FIRST, RED));
        assert_eq!((look(&again, next), names(&again)), ("red", vec!["Thing".to_owned(), "Thing.2".to_owned()]), "{file}");
        let id = id_of(&run(&mut again, "shape.drop", json!({"master": "Thing", "stencil": "document", "page": 1, "x": 6.0, "y": 6.0})));
        assert_eq!(look(&again, id), "green", "{file}: the Document Stencil");
    }
}
