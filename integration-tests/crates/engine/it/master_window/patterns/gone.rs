//! A pattern that goes: `pattern.delete`, `master.delete` and `master.cut` leave the cells of the shapes that name it, which are drawn plainly until a pattern of that name is
//! there again, and `stencil.copy` and `master.paste` carry a pattern to the drawing and to another one.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_render::Renderer;
use serde_json::json;

use super::{BOX, LINE, Picture, cell, drawn_pattern, master, picture, refused, session};
use crate::draw::shapes::edit::doc;
use crate::stencil::store::stencil_open::Dir;
use crate::{run, snapshot};

/// The PDF of page 1.
fn pdf(s: &Session) -> Vec<u8> {
    let options = diacraft_pdf::PdfOptions { compress: false, ..diacraft_pdf::PdfOptions::default() };
    diacraft_pdf::export_page(&mut Renderer::new(), doc(s), 1, &options).expect("the PDF").bytes
}

/// A session whose box and line have a pattern of each kind, and one whose box and line have none.
fn worn_and_plain() -> (Session, Session) {
    let mut worn = session();
    let format = json!({"ids": [BOX], "fill": "#3366CC"});
    run(&mut worn, "shape.format", format.clone());
    for (kind, name, key, id) in [
        ("fill", "Dots", "fill_pattern_master", BOX),
        ("line", "Beads", "line_pattern_master", LINE),
        ("line_end", "Knob", "begin_arrow_master", LINE),
        ("line_end", "Hook", "end_arrow_master", LINE),
    ] {
        drawn_pattern(&mut worn, kind, name);
        run(&mut worn, "shape.format", json!({"ids": [id], "pattern_stencil": "document", key: name}));
    }
    let mut plain = session();
    run(&mut plain, "shape.format", format);
    (worn, plain)
}

/// The four cells of the shapes that name a pattern.
fn naming(s: &Session) -> [(Option<String>, Option<String>); 4] {
    [(BOX, "FillPattern"), (LINE, "LinePattern"), (LINE, "BeginArrow"), (LINE, "EndArrow")].map(|(id, name)| cell(s, id, name))
}

/// Catches a delete that is refused, one that writes into the shapes, a line end drawn as another in the place of the one that went, more than one step, and a file that comes back changed.
#[test]
fn a_deleted_pattern_leaves_the_cells_and_the_shapes_are_drawn_plainly_everywhere() {
    let (mut s, plain) = worn_and_plain();
    let (before, cells, worn, steps) = (doc(&s).clone(), naming(&s), picture(&s), snapshot(&s).undo_steps);
    assert_eq!(cells[0], (Some("USE(\"Dots\")".to_owned()), Some("254".to_owned())));
    for (name, uses) in [("Dots", 1), ("Beads", 1), ("Knob", 1), ("Hook", 1)] {
        let said = run(&mut s, "pattern.uses", json!({ "pattern": name }));
        assert_eq!((&said["used"], &said["shapes"]), (&json!(true), &json!(uses)), "{name}");
        let answer = run(&mut s, "pattern.delete", json!({ "pattern": name }));
        assert_eq!((&answer["name"], &answer["shapes"]), (&json!(name), &json!(uses)));
        assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Clear"));
    }
    assert!(doc(&s).masters.is_empty());
    assert_eq!(naming(&s), cells, "the cells stay as they were");
    assert_eq!(snapshot(&s).undo_steps, steps + 4);
    let at = |s: &Session| Picture::of(s).0.rgba_premul;
    assert!(at(&s) == at(&plain), "in the window a solid fill, a solid line and no ends");
    assert_eq!((picture(&s), pdf(&s)), (picture(&plain), pdf(&plain)), "in an SVG picture and in a PDF");

    // Undo gives the patterns back, and Redo takes them again.
    for _ in 0..4 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(doc(&s) == &before && picture(&s) == worn);
    for _ in 0..4 {
        run(&mut s, "edit.redo", json!({}));
    }
    assert_eq!((doc(&s).masters.len(), naming(&s)), (0, cells.clone()));

    let dir = Dir::new();
    for name in ["gone.vsdx", "gone.odg", "gone.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(naming(&back), cells, "{name} keeps the cells");
        assert_eq!(picture(&back), picture(&plain), "{name}");
    }
}

/// A pattern made later under the name is used by the shapes that name it.
#[test]
fn a_pattern_made_under_the_name_of_one_that_went_is_used_again() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Dots"}));
    let worn = picture(&s);
    run(&mut s, "pattern.delete", json!({"pattern": "Dots"}));
    let plain = picture(&s);
    assert_ne!(plain, worn);
    drawn_pattern(&mut s, "fill", "Dots");
    assert_eq!(picture(&s), worn);
}

/// `master.delete` does the same for a pattern, and a master that is no pattern is refused as before.
#[test]
fn a_master_list_deletes_a_pattern_in_use_and_no_other_master() {
    let mut s = session();
    drawn_pattern(&mut s, "line", "Ring");
    run(&mut s, "shape.format", json!({"ids": [LINE], "pattern_stencil": "document", "line_pattern_master": "Ring"}));
    let cells = naming(&s);
    s.edit("a plain master", |d| {
        Arc::make_mut(d.masters.get_mut(0).unwrap()).pattern_flags = Some(0);
        Ok(())
    })
    .unwrap();
    assert_eq!(refused(&mut s, "master.delete", json!({"masters": ["Ring"]})), "Ring is used by 1 shape in this drawing: delete them first");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    assert!(doc(&s).masters.is_empty());
    assert_eq!(naming(&s), cells);
}

/// What else uses a pattern refuses the delete, and nothing of it is changed: a style, whose shapes are many and are not asked about.
#[test]
fn a_pattern_that_a_style_uses_is_not_deleted() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    let style = doc(&s).styles.iter().next().unwrap().id;
    run(&mut s, "sheet.set_cell", json!({"style": style, "cell": "FillPattern", "formula": "USE(\"Dots\")"}));
    assert_eq!(refused(&mut s, "pattern.delete", json!({"pattern": "Dots"})), "Dots is used by 1 style in this drawing: change them first");
}

/// A pattern whose own shape names it is drawn without being followed, and is not its own user.
#[test]
fn a_pattern_that_names_itself_is_drawn_and_deleted() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    run(&mut s, "master.edit", json!({"master": "Dots"}));
    let inside = doc(&s).pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run(&mut s, "sheet.set_cell", json!({"id": inside, "page": 1, "cell": "FillPattern", "formula": "USE(\"Dots\")"}));
    run(&mut s, "master.close", json!({"update": true}));
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Dots"}));
    assert!(!picture(&s).is_empty());
    assert_eq!(run(&mut s, "pattern.uses", json!({"pattern": "Dots"}))["shapes"], 1, "the box alone");
    run(&mut s, "pattern.delete", json!({"pattern": "Dots"}));
    assert!(doc(&s).masters.is_empty());
}

/// Cut takes a pattern in use out in one step, and Paste brings it back under its name, its flags and its drawing, for the shapes that name it. Catches a paste that adds a plain master.
#[test]
fn a_pattern_is_cut_and_pasted_and_its_shapes_have_it_again() {
    let mut s = session();
    let id = drawn_pattern(&mut s, "fill", "Dots");
    run(&mut s, "pattern.properties", json!({"pattern": id, "mode": "centered", "scaled": true}));
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": id}));
    let (worn, flags) = (picture(&s), master(&s, "Dots").pattern_flags);
    run(&mut s, "master.cut", json!({"masters": [id]}));
    assert_eq!((doc(&s).masters.len(), snapshot(&s).next_undo.as_deref()), (0, Some("Cut")));
    run(&mut s, "master.paste", json!({}));
    let back = master(&s, "Dots");
    assert_eq!((back.pattern_flags, back.name_u.as_deref()), (flags, Some("Dots")));
    assert_eq!((picture(&s), snapshot(&s).next_undo.as_deref()), (worn, Some("Paste")));
}

/// A copy goes to another drawing with its flags.
#[test]
fn a_pattern_is_copied_to_another_drawing() {
    let mut s = session();
    let id = drawn_pattern(&mut s, "line", "Beads");
    run(&mut s, "pattern.properties", json!({"pattern": id, "mode": "on_top"}));
    run(&mut s, "stencil.copy", json!({"masters": [{"master": id, "stencil": "document"}]}));
    let mut other = session();
    other.take_copy_from(&s).unwrap();
    run(&mut other, "master.paste", json!({}));
    run(&mut other, "master.paste", json!({}));
    let made: Vec<Option<u32>> = doc(&other).masters.iter().map(|m| m.pattern_flags).collect();
    assert_eq!(made, [Some(49), Some(49)], "each paste adds one, last");
    assert_eq!(run(&mut other, "pattern.list", json!({"kind": "line"}))["total"], 2);
}
