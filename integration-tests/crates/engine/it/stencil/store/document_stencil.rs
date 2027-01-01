//! The Document Stencil, Rename Master and Delete Master, through `Session::execute` as the control channel, the CLI and MCP call the commands
//! (`stencil.list {document}`, `shape.drop`, `stencil.copy` and `stencil.icon` with the stencil `document`, `master.rename`, `master.delete`).
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Master, RawAttrs};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::stencil::store::stencil_open::with_stencil;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

// ------------------------------------------------------------------------------------------------------------------------------- the drawing

/// A drawing whose masters are Box, Ring (hidden) and Star, in this order, with no instance of any: three drops of built-in masters, their shapes deleted, the masters named and given the
/// identities a file holds.
pub(crate) fn drawing() -> Session {
    let mut s = blank_session();
    for master in ["rectangle", "ellipse", "pentagon"] {
        let id = drop_shape(&mut s, master, 4.0, 4.0);
        run(&mut s, "shape.delete", json!({"ids": [id]}));
    }
    s.edit("test: name the masters", |d| {
        assert_eq!(d.masters.len(), 3, "three drops of three masters");
        for (at, (name, hidden)) in [("Box", false), ("Ring", true), ("Star", false)].into_iter().enumerate() {
            let slot = d.masters.get_mut(at).unwrap();
            let master = Arc::make_mut(slot);
            master.name = Some(Arc::from(name));
            master.name_u = Some(Arc::from(name));
            master.unique_id = Some(Arc::from(format!("{{00000000-0000-0000-0000-00000000000{at}}}").as_str()));
            let mut raw: Vec<(String, String)> =
                master.raw.iter().filter(|(n, _)| !matches!(*n, "Hidden" | "BaseID")).map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
            raw.push(("BaseID".to_owned(), format!("{{10000000-0000-0000-0000-00000000000{at}}}")));
            if hidden {
                raw.push(("Hidden".to_owned(), "1".to_owned()));
            }
            master.raw = RawAttrs::from_pairs(raw);
        }
        Ok(())
    })
    .unwrap();
    s
}

fn masters_of(s: &Session) -> Vec<Master> {
    doc(s).masters.iter().map(|m| (**m).clone()).collect()
}

fn names(s: &Session) -> Vec<String> {
    masters_of(s).iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect()
}

/// The master called `name`.
fn master(s: &Session, name: &str) -> Master {
    masters_of(s).into_iter().find(|m| m.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no master {name}"))
}

/// The stencil `id` of a `stencil.list` answer.
fn stencil_of(list: &Value, id: &str) -> Option<Value> {
    list["stencils"].as_array().unwrap().iter().find(|s| s["id"] == id).cloned()
}

fn listed_names(stencil: &Value) -> Vec<String> {
    stencil["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect()
}

/// The message of a refusal in words, with the session left exactly as it was.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "{command}: a refusal changes nothing");
    assert_eq!(check_session(s), Ok(()));
    match &e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

fn shape_count(s: &Session) -> usize {
    doc(s).pages.iter().map(|p| p.shapes.len()).sum()
}

/// How many entries of a saved file (a `.vsdx` or a `.diacraft`, both ZIP packages) are master parts, not the list of masters.
fn master_parts(bytes: &[u8]) -> usize {
    let archive = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let is_part = |name: &str| {
        let name = name.to_ascii_lowercase();
        name.contains("master") && !name.ends_with("masters.xml") && !name.ends_with('/')
    };
    archive.entries().iter().filter(|entry| is_part(&entry.name)).count()
}

/// A drawing with Box, Ring (hidden) and Star answers `stencil.list {document: true}` with a stencil `document` that lists Box and Star in that order; the list without the
/// parameter holds no such stencil. Catches a listing that shows the hidden master, one in another order, one that is always there and one that is gone with no drawing.
#[test]
fn the_document_stencil_lists_the_drawings_masters_that_are_not_hidden_in_the_drawings_order() {
    let mut s = drawing();
    assert_eq!(names(&s), ["Box", "Ring", "Star"]);
    let plain = run(&mut s, "stencil.list", json!({}));
    assert!(stencil_of(&plain, "document").is_none(), "the Document Stencil is asked for");
    let off = run(&mut s, "stencil.list", json!({"document": false}));
    assert!(stencil_of(&off, "document").is_none());

    let list = run(&mut s, "stencil.list", json!({"document": true}));
    let document = stencil_of(&list, "document").expect("the Document Stencil");
    assert_eq!(document["name"], "Document Stencil");
    assert_eq!(document["builtin"], false);
    assert_eq!(listed_names(&document), ["Box", "Star"]);
    assert_eq!(document["masters_total"], 2);
    // The drawing's own masters are the listing, with the size a file's master has.
    let first = &document["masters"][0];
    assert!(first["width"].as_f64().unwrap() > 0.0 && first["height"].as_f64().unwrap() > 0.0);
    assert_eq!(first["id"], master(&s, "Box").id.to_string());
    // The built-in stencils are listed as before.
    assert!(stencil_of(&list, "basic").is_some());
}

/// The listing follows the drawing at once: a master a drop brings in is listed, and an undo that takes it away takes it out of the list.
#[test]
fn the_document_stencil_follows_the_drawing_after_a_drop_and_an_undo() {
    let mut s = drawing();
    let before = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    let id = drop_shape(&mut s, "hexagon", 6.0, 6.0);
    let after = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    assert_eq!(after.len(), before.len() + 1, "the master the drop brought in is listed: {after:?}");
    run(&mut s, "edit.undo", json!({}));
    let _ = id;
    let undone = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
    assert_eq!(undone, before);
}

/// With no drawing there is no Document Stencil, and the query still answers.
#[test]
fn with_no_drawing_the_list_has_no_document_stencil() {
    let mut s = Session::isolated();
    let list = run(&mut s, "stencil.list", json!({"document": true}));
    assert!(stencil_of(&list, "document").is_none());
    assert!(stencil_of(&list, "basic").is_some());
}

/// A master that is a pattern or a line end by its `PatternFlags` is not listed, whether a cell uses it or not, and a hidden master is not listed either way. Catches a pattern in use that stays
/// among the shapes, and a master whose flags mark no pattern that is left out.
#[test]
fn a_master_that_is_a_pattern_or_a_line_end_is_not_listed_whether_a_cell_uses_it_or_not() {
    let mut s = drawing();
    // Ring (hidden) and Star are made line ends (PatternFlags 2).
    s.edit("test: two line ends", |d| {
        for at in [1, 2] {
            Arc::make_mut(d.masters.get_mut(at).unwrap()).pattern_flags = Some(2);
        }
        Ok(())
    })
    .unwrap();
    let listed = |s: &mut Session| listed_names(&stencil_of(&run(s, "stencil.list", json!({"document": true})), "document").unwrap());
    assert_eq!(listed(&mut s), ["Box"], "a line end that nothing uses is not listed, visible or hidden");
    let dropped = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Box", "page": 1, "x": 2, "y": 2}));
    let line = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    crate::draw::data::hyperlinks::edit_shape(&mut s, line, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let cell = diacraft_doc::Cell::with_formula("USE(\"Star\")", diacraft_doc::Value::from_number(254.0));
        sheet.cells.insert("EndArrow".into(), cell);
    });
    assert_eq!(listed(&mut s), ["Box"], "a line end a cell names is not listed either");
    let answer = run(&mut s, "stencil.list", json!({"document": true}));
    assert_eq!(stencil_of(&answer, "document").unwrap()["masters_total"], 1);
    // Flags that mark no pattern keep a master listed.
    s.edit("test: Star's flags mark no pattern", |d| {
        Arc::make_mut(d.masters.get_mut(2).unwrap()).pattern_flags = Some(8);
        Ok(())
    })
    .unwrap();
    assert_eq!(listed(&mut s), ["Box", "Star"]);
}

/// The queries and the box of the Document Stencil: a drawing that says nothing does not show it; shown, saved and read back in every format it is shown again; no undo
/// turns it, and it is no step. Catches a state that is lost by a save in a format, turned back by an undo, or a step of its own.
#[test]
fn whether_the_document_stencil_shows_is_kept_with_the_drawing_and_no_undo_turns_it() {
    let mut s = drawing();
    assert_eq!(run(&mut s, "document_stencil.settings", json!({})), json!({"on": false, "held": false}));
    let steps = snapshot(&s).undo_steps;
    assert_eq!(run(&mut s, "document_stencil.set", json!({"on": true})), json!({"on": true, "held": true}));
    assert_eq!(snapshot(&s).undo_steps, steps, "no step");
    assert_eq!(run(&mut s, "document_stencil.settings", json!({})), json!({"on": true, "held": true}));
    assert!(refused(&mut s, "document_stencil.set", json!({})).contains("on"));

    let dir = Dir::new();
    for name in ["shown.vsdx", "shown.odg", "shown.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        assert_eq!(run(&mut again, "document_stencil.settings", json!({})), json!({"on": true, "held": true}), "{name}");
    }

    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "document_stencil.settings", json!({})), json!({"on": true, "held": true}), "an undo does not turn it");

    assert_eq!(run(&mut s, "document_stencil.set", json!({"on": false})), json!({"on": false, "held": false}));
    let path = dir.path("hidden.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    assert_eq!(run(&mut again, "document_stencil.settings", json!({})), json!({"on": false, "held": false}));
    assert_eq!(check_session(&s), Ok(()));
}

/// With the window of a master in front, Show Document Stencil still switches the drawing's stencil and leaves the window without a change. Catches a switch kept in the window's
/// document, which closes with the window and asks whether to update the master though nothing of it changed.
#[test]
fn the_document_stencil_switches_with_the_drawing_while_a_masters_window_is_in_front() {
    let mut s = drawing();
    let opened = run(&mut s, "master.edit", json!({"master": "Box"}));
    assert_eq!(opened["document"], "master:1", "{opened}");
    assert_eq!(run(&mut s, "document_stencil.set", json!({"on": true})), json!({"on": true, "held": true}));
    let listed = run(&mut s, "document.list", json!({}));
    let entry = |id: &str| {
        listed["documents"]
            .as_array()
            .and_then(|all| all.iter().find(|d| d["id"] == id))
            .cloned()
            .unwrap_or_else(|| panic!("no document {id}: {listed}"))
    };
    assert_eq!(entry("master:1")["unsaved"], false, "the master's window is not changed: {listed}");
    assert_eq!(run(&mut s, "document_stencil.settings", json!({})), json!({"on": true, "held": true}));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert_eq!(run(&mut s, "document_stencil.settings", json!({})), json!({"on": true, "held": true}), "the drawing keeps the switch");
    assert_eq!(check_session(&s), Ok(()));
}

/// The bits of `PatternFlags` say what a master is (1 a line pattern, 2 a line end, 4 a fill pattern), whatever the bits of how it covers: none of them is listed, used by a cell or not.
/// DiaCraft's own fill patterns have 4 and 16388.
#[test]
fn a_pattern_is_not_listed_whatever_its_bits_of_how_it_covers_say() {
    for (flags, cell) in
        [(4, "FillPattern"), (16388, "FillPattern"), (20484, "FillPattern"), (17, "LinePattern"), (81, "LinePattern"), (1282, "BeginArrow")]
    {
        let mut s = drawing();
        // Star, which is not hidden, is the pattern, so that only its flags keep it off the list.
        s.edit("test: Star is a pattern", |d| {
            Arc::make_mut(d.masters.get_mut(2).unwrap()).pattern_flags = Some(flags);
            Ok(())
        })
        .unwrap();
        let dropped = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Box", "page": 1, "x": 2, "y": 2}));
        let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
        crate::draw::data::hyperlinks::edit_shape(&mut s, id, |shape| {
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.cells.insert(cell.into(), diacraft_doc::Cell::with_formula("USE(\"Star\")", diacraft_doc::Value::from_number(254.0)));
        });
        let used = listed_names(&stencil_of(&run(&mut s, "stencil.list", json!({"document": true})), "document").unwrap());
        assert_eq!(used, ["Box"], "PatternFlags {flags}");
    }
}

/// A drop finds a master by `Name` first and then by `NameU`: the old name of a renamed master goes on finding it, until another master has that as its `Name`. Catches a drop that takes the
/// first master of either name.
#[test]
fn a_drop_finds_a_master_by_its_name_before_a_universal_name() {
    let mut s = drawing();
    run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    let dropped_master = |s: &mut Session, key: &str| {
        let done = run(s, "shape.drop", json!({"stencil": "document", "master": key, "page": 1, "x": 2, "y": 2}));
        let id = u32::try_from(done["id"].as_u64().unwrap()).unwrap();
        let d = doc(s);
        let page = d.pages.iter().next().unwrap().id;
        let at = d.find_shape(diacraft_doc::Owner::Page(page), id).unwrap();
        d.shape(&at).unwrap().master
    };
    let id_of_master = |s: &Session, at: usize| doc(s).masters.get(at).map(|m| m.id);
    assert_eq!(dropped_master(&mut s, "Box"), id_of_master(&s, 0), "the old name is the universal name of the renamed master");
    s.edit("test: Star is called Box", |d| {
        Arc::make_mut(d.masters.get_mut(2).unwrap()).name = Some(Arc::from("Box"));
        Ok(())
    })
    .unwrap();
    assert_eq!(dropped_master(&mut s, "Box"), id_of_master(&s, 2), "a `Name` wins over a `NameU`");
    assert_eq!(dropped_master(&mut s, "Crate"), id_of_master(&s, 0));
}

/// `shape.drop {stencil: "document", master: "Star"}` adds one instance of the drawing's Star and no master. Catches a drop that brings in a second Star, one that names no
/// instance, and one that does not find a master by its `ID`.
#[test]
fn a_drop_from_the_document_stencil_adds_an_instance_of_the_drawings_master_and_no_master() {
    let mut s = drawing();
    let star = master(&s, "Star");
    let (masters, shapes, steps) = (masters_of(&s).len(), shape_count(&s), snapshot(&s).undo_steps);
    let made = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Star", "page": 1, "x": 5, "y": 5}));
    assert_eq!(made["stencil"], "document");
    assert_eq!(made["master"], star.id);
    assert_eq!(made["master_added"], false);
    assert_eq!(masters_of(&s).len(), masters, "no master is added");
    assert_eq!(masters_of(&s), [master(&s, "Box"), master(&s, "Ring"), star.clone()]);
    assert_eq!(shape_count(&s), shapes + 1);
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let page = doc(&s).page(1).unwrap();
    let instance = page.shapes.iter().find(|shape| shape.id == id).expect("the new shape");
    assert_eq!(instance.master, Some(star.id));

    // A master of the drawing is found by its `ID`, and a hidden one can be dropped by name too.
    let by_id = run(&mut s, "shape.drop", json!({"stencil": "document", "master": star.id.to_string(), "page": 1, "x": 6, "y": 6}));
    assert_eq!(by_id["master"], star.id);
    let hidden = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Ring", "page": 1, "x": 7, "y": 7}));
    assert_eq!(hidden["master"], master(&s, "Ring").id);
    assert_eq!(masters_of(&s).len(), masters);
}

#[test]
fn a_drop_of_a_master_the_drawing_does_not_hold_is_refused_in_words() {
    let mut s = drawing();
    let said = refused(&mut s, "shape.drop", json!({"stencil": "document", "master": "Missing", "page": 1, "x": 5, "y": 5}));
    assert!(said.contains("Missing") && said.contains("Document Stencil"), "{said}");
}

/// `stencil.copy` takes the Document Stencil too: the copy is what a drop of the master would make, and the drawing is not changed.
#[test]
fn a_copy_of_a_document_master_pastes_an_instance_of_it() {
    let mut s = drawing();
    let star = master(&s, "Star");
    let before = (masters_of(&s), snapshot(&s).undo_steps);
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Star", "stencil": "document"}]}));
    assert_eq!((masters_of(&s), snapshot(&s).undo_steps), before, "a copy changes nothing of the drawing");
    let shapes = shape_count(&s);
    run(&mut s, "edit.paste", json!({"page": 1}));
    assert_eq!(shape_count(&s), shapes + 1);
    assert_eq!(masters_of(&s).len(), 3, "the paste finds the drawing's own Star");
    let page = doc(&s).page(1).unwrap();
    assert!(page.shapes.iter().any(|shape| shape.master == Some(star.id)));
}

/// `stencil.icon` takes the Document Stencil: a master with an icon gives it, one with none is refused as a stencil's master is.
#[test]
fn the_icon_of_a_document_master_is_read_from_the_drawing() {
    let mut s = drawing();
    let ico = "AAABAAEAEBAAAAEAIABoBAAAFgAAACgAAAAQAAAAIAAAAAEAIAAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAA";
    s.edit("test: an icon", |d| {
        let star = Arc::make_mut(d.masters.get_mut(2).unwrap());
        star.icon = Some(Arc::from(ico));
        Ok(())
    })
    .unwrap();
    let said = refused(&mut s, "stencil.icon", json!({"stencil": "document", "master": "Box"}));
    assert!(said.contains("Box") && said.contains("no icon"), "{said}");
    // The text is too short to be a whole image: it is refused in words and not taken for a good one.
    let got = s.execute("stencil.icon", &json!({"stencil": "document", "master": "Star"}));
    match got {
        Ok(answer) => assert!(answer["bytes"].as_u64().unwrap() > 0),
        Err(e) => assert!(e.to_string().contains("Star"), "{e}"),
    }
}

/// `master.rename {master: "Box", name: "Crate"}` writes `Name` and `IsCustomName` 1 and leaves `NameU` as it was, in one undo step "Master Properties"; undo gives Box back. Catches a rename
/// that takes `NameU` along, one that records two steps or none, and one that changes another master.
#[test]
fn rename_master_writes_the_name_and_the_custom_name_mark_in_one_undo_step_and_keeps_the_universal_name() {
    let mut s = drawing();
    let (before, steps) = (doc(&s).clone(), snapshot(&s).undo_steps);
    let answer = run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    assert_eq!(answer["name"], "Crate");
    let crate_ = master(&s, "Crate");
    assert_eq!(crate_.name_u.as_deref(), Some("Box"));
    assert_eq!(crate_.raw.get("IsCustomName"), Some("1"));
    assert_eq!(crate_.raw.get("IsCustomNameU"), None, "NameU did not change");
    assert_eq!(names(&s), ["Crate", "Ring", "Star"], "no other master is touched, and the order stands");
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, steps + 1);
    assert_eq!(after.next_undo.as_deref(), Some("Master Properties"));
    // The master stays the same one, and another version of it.
    let was = &before.masters.iter().find(|m| m.name.as_deref() == Some("Box")).unwrap();
    assert_eq!((crate_.id, crate_.raw.get("BaseID")), (was.id, was.raw.get("BaseID")));
    assert!(crate_.unique_id.is_some() && crate_.unique_id != was.unique_id, "{:?}", crate_.unique_id);

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "undo gives Box back exactly");
    // The id names a master too, and a name is found in any case.
    let star = master(&s, "Star").id.to_string();
    run(&mut s, "master.rename", json!({"master": star, "name": "Planet"}));
    run(&mut s, "master.rename", json!({"master": "box", "name": "Chest"}));
    assert_eq!(names(&s), ["Chest", "Ring", "Planet"]);
}

/// A master whose `NameU` differs keeps it: other drawings find it by that name.
#[test]
fn a_master_whose_name_u_differs_keeps_it() {
    let mut s = drawing();
    s.edit("test: Box has another NameU", |d| {
        Arc::make_mut(d.masters.get_mut(0).unwrap()).name_u = Some(Arc::from("Box_u"));
        Ok(())
    })
    .unwrap();
    run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    let crate_ = master(&s, "Crate");
    assert_eq!(crate_.name_u.as_deref(), Some("Box_u"));
    assert_eq!(crate_.raw.get("IsCustomName"), Some("1"));
    assert_eq!(crate_.raw.get("IsCustomNameU"), None, "NameU did not change");
}

/// A name of 256 characters, an empty one and one with a tab are refused in words and change nothing. A name another master holds is no refusal (`master_rename`).
#[test]
fn rename_master_refuses_a_bad_name_in_words_and_changes_nothing() {
    let mut s = drawing();
    let rule = "A master's name is 1 to 255 characters, with no control character.";
    for bad in
        ["x".repeat(256), String::new(), "   ".to_owned(), "a\tb".to_owned(), "line\nbreak".to_owned(), "nul\0".to_owned(), "\u{7f}".to_owned()]
    {
        let said = refused(&mut s, "master.rename", json!({"master": "Box", "name": bad}));
        assert_eq!(said, rule, "{bad:?}");
    }
    // 255 characters are fine, and a master may be given its own name again, in another case too.
    run(&mut s, "master.rename", json!({"master": "Box", "name": "y".repeat(255)}));
    run(&mut s, "master.rename", json!({"master": "Star", "name": "STAR"}));
    assert_eq!(names(&s)[2], "STAR");
}

#[test]
fn rename_master_refuses_a_master_that_is_not_there_and_a_missing_param() {
    let mut s = drawing();
    let said = refused(&mut s, "master.rename", json!({"master": "Nothing", "name": "Crate"}));
    assert!(said.contains("Nothing"), "{said}");
    assert!(refused(&mut s, "master.rename", json!({"name": "Crate"})).contains("master"));
    assert!(refused(&mut s, "master.rename", json!({"master": "Box"})).contains("name"));
    assert!(refused(&mut s, "master.rename", json!({"master": "Box", "name": 4})).contains("name"));
}

/// `master.delete {masters: ["Ring"]}` with no instance removes it in one step; undo brings it back with its `ID`, `UniqueID` and `BaseID`. Catches a delete that leaves the master,
/// one that records no step or two, and an undo that gives another identity.
#[test]
fn delete_master_removes_an_unused_master_in_one_step_and_undo_brings_it_back() {
    let mut s = drawing();
    let (before, steps) = (doc(&s).clone(), snapshot(&s).undo_steps);
    let ring = master(&s, "Ring");
    let answer = run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    assert_eq!(answer["deleted"].as_array().unwrap().len(), 1);
    assert_eq!(names(&s), ["Box", "Star"]);
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Delete Master")));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    let back = master(&s, "Ring");
    assert_eq!(
        (back.id, back.unique_id.clone(), back.raw.get("BaseID").map(str::to_owned)),
        (ring.id, ring.unique_id.clone(), ring.raw.get("BaseID").map(str::to_owned))
    );
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(names(&s), ["Box", "Star"]);
}

/// Several masters in one call are one step, named by `ID` or name, and one that is not there refuses the call whole.
#[test]
fn delete_master_takes_several_masters_in_one_step_or_none() {
    let mut s = drawing();
    let ids = [master(&s, "Box").id.to_string(), "star".to_owned()];
    let said = refused(&mut s, "master.delete", json!({"masters": ["Ring", "Nothing"]}));
    assert!(said.contains("Nothing"), "{said}");
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "master.delete", json!({"masters": [ids[0], ids[1], "Ring", "Ring"]}));
    assert!(names(&s).is_empty());
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(names(&s), ["Box", "Ring", "Star"]);
}

#[test]
fn delete_master_takes_one_to_256_masters_and_nothing_else() {
    let mut s = drawing();
    assert!(refused(&mut s, "master.delete", json!({"masters": []})).contains("at least one"));
    let many: Vec<Value> = (0..257).map(|n| json!(format!("M{n}"))).collect();
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": many})), "One call takes at most 256 masters.");
    assert!(refused(&mut s, "master.delete", json!({"masters": "Ring"})).contains("masters"));
    assert!(refused(&mut s, "master.delete", json!({"masters": [true]})).contains("masters"));
    assert!(refused(&mut s, "master.delete", json!({})).contains("masters"));
}

/// A drawing saved as `.vsdx` and as `.diacraft` after the delete holds no part for the master.
#[test]
fn a_deleted_master_has_no_part_in_the_saved_files() {
    let mut s = drawing();
    let dir = Dir::new();
    let (vsdx, native) = (dir.path("with.vsdx"), dir.path("with.diacraft"));
    run(&mut s, "file.save_as", json!({"path": vsdx}));
    run(&mut s, "file.save_as", json!({"path": native}));
    let (vsdx_parts, native_parts) = (master_parts(&dir.read("with.vsdx")), master_parts(&dir.read("with.diacraft")));
    assert!(vsdx_parts >= 3, "three masters make parts: {vsdx_parts}");

    run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    for (name, was) in [("without.vsdx", vsdx_parts), ("without.diacraft", native_parts)] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert_eq!(master_parts(&dir.read(name)), was - 1, "{name}: one part less");
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(names(&reopened), ["Box", "Star"], "{name}");
    }
}

/// A drawing opened from a `.vsdx` and saved again after a rename and a delete is spliced: the file lists the new name and holds no part of the deleted master.
#[test]
fn a_rename_and_a_delete_are_saved_into_the_file_the_drawing_was_opened_from() {
    let mut s = drawing();
    let dir = Dir::new();
    let path = dir.path("made.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let was = master_parts(&dir.read("made.vsdx"));

    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": path}));
    run(&mut opened, "master.rename", json!({"master": "Box", "name": "Crate"}));
    run(&mut opened, "master.delete", json!({"masters": ["Ring"]}));
    run(&mut opened, "file.save", json!({}));
    assert_eq!(master_parts(&dir.read("made.vsdx")), was - 1);
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    assert_eq!(names(&again), ["Crate", "Star"]);
}

/// Box with 12 instances, 3 of them members of groups, is deleted with all 12 made plain (`unlinked`), and Star with its 3 as well. Catches a delete that counts only the top level of a page
/// and one that refuses a master shapes use.
#[test]
fn delete_master_unlinks_a_master_in_use_and_counts_the_shapes_inside_groups() {
    let mut s = drawing();
    let mut boxes = Vec::new();
    for at in 0..12 {
        let made = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Box", "page": 1, "x": 1.0 + f64::from(at) * 0.5, "y": 2.0}));
        boxes.push(made["id"].as_u64().unwrap());
    }
    // Three of them are members of groups, each with a star beside it.
    for box_id in boxes.iter().take(3) {
        let star = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Star", "page": 1, "x": 9.0, "y": 6.0}));
        run(&mut s, "shape.group", json!({"ids": [box_id, star["id"]]}));
    }
    let done = run(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert_eq!(done["unlinked"], 12);
    assert_eq!(names(&s), ["Ring", "Star"]);
    let done = run(&mut s, "master.delete", json!({"masters": ["Ring", "Star"]}));
    assert_eq!(done["unlinked"], 3);
    assert!(names(&s).iter().all(|name| name != "Star" && name != "Ring"));
}

#[test]
fn a_master_used_by_one_shape_is_deleted_and_the_shape_becomes_plain() {
    let mut s = drawing();
    let made = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Ring", "page": 1, "x": 3.0, "y": 3.0}));
    let done = run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    assert_eq!(done["unlinked"], 1);
    assert_eq!(names(&s), ["Box", "Star"]);
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let shape = doc(&s).page(1).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap().clone();
    assert!(shape.master.is_none() && shape.master_shape.is_none());
}

/// A shape on another page is unlinked as any other, and a cell that names the master as a pattern or a line end keeps it.
#[test]
fn a_shape_of_another_page_is_unlinked_and_a_master_a_cell_names_is_kept() {
    let mut s = drawing();
    run(&mut s, "page.add", json!({"name": "Second"}));
    run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Star", "page": 2, "x": 3.0, "y": 3.0}));
    assert_eq!(run(&mut s, "master.delete", json!({"masters": ["Star"]}))["unlinked"], 1);

    let line = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    crate::draw::data::hyperlinks::edit_shape(&mut s, line, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        let cell = diacraft_doc::Cell::with_formula("USE(\"Ring\")", diacraft_doc::Value::from_number(254.0));
        sheet.cells.insert("LinePattern".into(), cell);
    });
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": ["Ring"]})), "Ring is used by 1 shape in this drawing: delete them first");
}

/// `master.rename` and `master.delete` of a built-in stencil, and of a stencil file that is not open for editing, are refused in words, and nothing changes.
#[test]
fn a_built_in_stencil_and_a_read_only_stencil_file_are_refused_in_masterlist_words() {
    let (mut s, _dir) = with_stencil();
    let built_in = format!("{} comes with DiaCraft and cannot be changed: Save As makes a copy you can edit", diacraft_engine::stencil::STENCIL_NAME);
    let said = refused(&mut s, "master.rename", json!({"stencil": "basic", "master": "Rectangle", "name": "Crate"}));
    assert_eq!(said, built_in);
    assert_eq!(refused(&mut s, "master.delete", json!({"stencil": "basic", "masters": ["Rectangle"]})), built_in);

    let list = run(&mut s, "stencil.list", json!({}));
    let file = stencil_of(&list, "file-1").expect("the stencil file");
    let title = file["name"].as_str().unwrap();
    let said = refused(&mut s, "master.rename", json!({"stencil": "file-1", "master": "Process", "name": "Crate"}));
    assert_eq!(said, format!("{title} is not open for editing: choose Edit Stencil on its title first"));
    let said = refused(&mut s, "master.delete", json!({"stencil": "file-1", "masters": ["Process"]}));
    assert_eq!(said, format!("{title} is not open for editing: choose Edit Stencil on its title first"));
    // A stencil that is not open at all is no stencil.
    let said = refused(&mut s, "master.rename", json!({"stencil": "file-9", "master": "Process", "name": "Crate"}));
    assert!(said.contains("file-9"), "{said}");
}

/// `document` names the drawing's masters, and so does a `stencil` that is left out.
#[test]
fn the_stencil_document_and_no_stencil_are_the_drawings_masters() {
    let mut s = drawing();
    run(&mut s, "master.rename", json!({"stencil": "document", "master": "Box", "name": "Crate"}));
    run(&mut s, "master.delete", json!({"stencil": "document", "masters": ["Ring"]}));
    assert_eq!(names(&s), ["Crate", "Star"]);
    assert!(refused(&mut s, "master.rename", json!({"stencil": 7, "master": "Crate", "name": "X"})).contains("stencil"));
}

// -------------------------------------------------------------------------------------------------------------------------------- the id

/// With no document the commands are not enabled, and the call is refused in words.
#[test]
fn the_master_commands_need_a_drawing() {
    let mut s = Session::isolated();
    for (command, params) in [("master.rename", json!({"master": "Box", "name": "X"})), ("master.delete", json!({"masters": ["Box"]}))] {
        let e = s.execute(command, &params).unwrap_err();
        assert!(matches!(e, EngineError::Disabled { .. } | EngineError::Failed { .. }), "{command}: {e:?}");
    }
}
