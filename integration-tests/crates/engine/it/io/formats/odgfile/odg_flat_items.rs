//! What a flat OpenDocument drawing (`.fodg`) keeps in DiaCraft's own element of the file: the print header and footer, the shape data sets, the linked data
//! and the diagram rules, each made by its command, saved, and opened again.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, four, save, shift};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, id_of};

const NAME: &str = "plan.fodg";

const KINDS: [(&str, Make); 4] = [
    ("the header", |s, _| {
        run(s, "file.set_print_header_footer", json!({"header_left": "Sheet 1", "footer_right": "&P", "bold": true, "header_margin": 0.5}));
    }),
    ("the sets", |s, _| {
        run(s, "shapedata.set_add", json!({"name": "Asset"}));
        run(s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"label": "Owner", "name": "Owner", "type": "string"}]}));
    }),
    ("the linked data", |s, dir| {
        dir.write("costs.csv", b"Key,Cost\nA-1,12\nA-2,15\n");
        let set = run(s, "data.import", json!({"kind": "csv", "path": dir.path("costs.csv")}))["set"].clone();
        let shape = id_of(s.document().unwrap(), 0, "C");
        run(s, "data.link", json!({"set": set, "row": 2, "shapes": [shape]}));
    }),
    ("the rules", |s, _| {
        run(s, "process.import_rules", json!({"from": "flowchart"}));
    }),
];

/// Gives the drawing one kind of data. The rows of a data set come from a file in the folder.
type Make = fn(&mut Session, &Dir);

fn flat(dir: &Dir) -> Session {
    opened(&dir.write(NAME, four().flat_xml(DRAWING).as_bytes()))
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |history| history.undo_len())
}

/// What the commands say of the four kinds.
fn told(s: &mut Session) -> Value {
    let header = run(s, "file.print_header_footer", json!({}));
    let sets = run(s, "shapedata.sets", json!({}))["sets"].clone();
    let rules = run(s, "process.rule_sets", json!({}));
    let data = &s.document().unwrap().data_sets;
    let links: Vec<_> = data.iter().flat_map(|set| set.links().map(|link| (set.name().to_owned(), link.row, link.page, link.shape))).collect();
    let rows: Vec<_> = data.iter().map(|set| set.rows().len()).collect();
    json!({"header": header, "sets": sets, "rules": rules, "links": links, "rows": rows})
}

/// Saves, and asserts that the save left nothing out and the drawing is saved.
fn save_whole(s: &mut Session, what: &str) {
    let saved = save(s);
    assert_eq!((&saved["edited"], &saved["form"], &saved["dirty"]), (&json!(true), &json!("flat"), &json!(false)), "{what}: {saved}");
    assert_eq!(saved["warnings"], json!([]), "{what}: {saved}");
    assert!(!s.is_dirty(), "{what}");
}

#[test]
fn each_kind_alone_is_saved_opened_again_and_taken_back() {
    for (what, make) in KINDS {
        let dir = Dir::new();
        let mut s = flat(&dir);
        let before = told(&mut s);
        let steps = undo_steps(&s);
        make(&mut s, &dir);
        let made = told(&mut s);
        assert_ne!(made, before, "{what}");
        save_whole(&mut s, what);
        assert_eq!(told(&mut opened(&dir.path(NAME))), made, "{what}: opened again");
        assert_saves_again_as_no_edit(&dir, &mut s, NAME);
        while undo_steps(&s) > steps {
            run(&mut s, "edit.undo", json!({}));
        }
        save_whole(&mut s, what);
        assert_eq!(told(&mut opened(&dir.path(NAME))), before, "{what}: taken back");
        assert!(!String::from_utf8(dir.read(NAME)).unwrap().contains("diacraft:document"), "{what}: the element is gone");
    }
}

#[test]
fn all_kinds_are_kept_together_and_an_opened_file_is_saved_as_its_own_bytes() {
    let dir = Dir::new();
    let mut s = flat(&dir);
    for (_, make) in KINDS {
        make(&mut s, &dir);
    }
    let made = told(&mut s);
    save_whole(&mut s, "all kinds");
    let written = dir.read(NAME);
    let mut again = opened(&dir.path(NAME));
    assert_eq!(told(&mut again), made);
    assert_eq!(save(&mut again)["edited"], false);
    assert_eq!(dir.read(NAME), written, "the file's own bytes, with the element in them");
}

/// The link names its shape by the number the file gives it: a shape before it goes, and the link is still to its shape.
#[test]
fn a_link_stays_on_its_shape_when_a_shape_before_it_is_deleted() {
    let dir = Dir::new();
    let mut s = flat(&dir);
    KINDS[2].1(&mut s, &dir);
    let first = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.delete", json!({"ids": [first]}));
    shift(&mut s, "D", 0.5, 0.0);
    save_whole(&mut s, "a link and a deleted shape");
    let back = opened(&dir.path(NAME));
    let doc = back.document().unwrap();
    let linked: Vec<u32> = doc.data_sets.iter().flat_map(|set| set.links().map(|link| link.shape)).collect();
    assert_eq!(linked, [id_of(doc, 0, "C")]);
}

/// Save As writes the drawing from its model, which holds the data: the package and the native file have it too, and the flat file stays as it was.
#[test]
fn save_as_from_such_a_drawing_has_the_same_data() {
    let dir = Dir::new();
    let mut s = flat(&dir);
    for (_, make) in KINDS {
        make(&mut s, &dir);
    }
    save_whole(&mut s, "all kinds");
    let (written, made) = (dir.read(NAME), told(&mut s));
    for name in ["plan.odg", "plan.diacraft"] {
        let mut from = opened(&dir.path(NAME));
        run(&mut from, "file.save_as", json!({"path": dir.path(name)}));
        assert_eq!(told(&mut opened(&dir.path(name))), made, "{name}");
    }
    assert_eq!(dir.read(NAME), written);
}
