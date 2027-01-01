//! What the files keep of a simulation, and what an open leaves out of it.

use super::*;
use crate::support::odg_build::{Drawing, id_of, rect};

/// The drawing that the file `name` of `dir` holds, by the reader of its format and with nothing an open does to it.
fn as_filed(dir: &Dir, name: &str) -> Document {
    let bytes = dir.read(name);
    match name.rsplit_once('.').unwrap().1 {
        "vsdx" => diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap().0,
        "diacraft" => diacraft_native::read(&bytes, &diacraft_native::Limits::default()).unwrap().0,
        _ => diacraft_odg::read(&bytes, &diacraft_odg::Limits::default()).unwrap().0,
    }
}

/// The drawing of the file `name` of `dir`, which holds `bytes`, with what its open says of the file.
fn told(dir: &Dir, name: &str, bytes: &[u8]) -> (Session, Json) {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({"path": dir.write(name, bytes)}));
    (s, answer["file"]["warnings"].clone())
}

#[test]
fn bpsim_v11_an_entry_that_names_nothing_is_gone_from_the_drawing_and_from_the_file_and_no_later_shape_takes_it_over() {
    let dir = Dir::new();
    let strays: String = ["p0.s2", "p0.s99", "p5.s1", "p0.s2.r9", "p0.s02", "r8", "x"].map(cost).concat();
    let (mut s, warnings) = told(&dir, "a.vsdx", &drawing_file(&scenario(&strays)));
    let (sound, of_sound) = told(&dir, "sound.vsdx", &drawing_file(&scenario(&cost("p0.s2"))));
    assert_eq!(text(doc(&s)), text(doc(&sound)));
    assert_eq!(warnings, of_sound, "nothing is said");
    assert!(!s.is_dirty());
    assert_eq!(s.history().unwrap().undo_len(), 0);
    assert_eq!(named(&as_filed(&dir, "a.vsdx")).len(), 7);
    run(&mut s, "file.save", json!({}));
    assert_eq!(named(&as_filed(&dir, "a.vsdx")), ["p0.s2"]);
    let mut s = opened(&dir.path("a.vsdx"));
    let mut last = 0;
    while last < 99 {
        last = ids(&run(&mut s, "shape.duplicate", json!({"page": 0, "ids": [1]})))[0];
    }
    assert_eq!(last, 99);
    assert_eq!(named(doc(&s)), ["p0.s2"], "shape 99 has no values");
}

#[test]
fn an_entry_that_names_nothing_leaves_every_kind_of_file_with_its_next_save() {
    let dir = Dir::new();
    let (mut s, task) = with_a_task();
    simulate(&mut s, &scenario(&(values(1, task) + &cost("p1.s990") + &cost("r7"))));
    for name in ["a.vsdx", "a.odg", "a.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert_eq!(named(&as_filed(&dir, name)).len(), 4, "{name}");
        let mut again = opened(&dir.path(name));
        assert_eq!(named(doc(&again)), valued(1, task), "{name}");
        assert!(!again.is_dirty(), "{name}: the open is no edit");
        run(&mut again, "file.save", json!({}));
        assert_eq!(named(&as_filed(&dir, name)), valued(1, task), "{name}");
    }
}

#[test]
fn bpsim_v19_every_kind_of_file_keeps_the_simulation_node_for_node() {
    let dir = Dir::new();
    let mut s = vector(&dir);
    let made = element(doc(&s)).unwrap().clone();
    assert_eq!(text(doc(&s)), format!("<dc:simulation>{VECTOR}</dc:simulation>"));
    for name in ["b.vsdx", "b.odg", "b.diacraft"] {
        let answer = run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert!(!answer.to_string().contains("DiaCraft's own"), "{name}: {answer}");
        let mut again = opened(&dir.path(name));
        assert_eq!(element(doc(&again)), Some(&made), "{name}");
        // And a save into that file after an edit of the drawing, and one of the simulation.
        run(&mut again, "shape.drop", json!({"master": "rectangle", "page": 0, "x": 4, "y": 8}));
        run(&mut again, "file.save", json!({}));
        let mut again = opened(&dir.path(name));
        assert_eq!(element(doc(&again)), Some(&made), "{name}, saved into");
        run(&mut again, "shape.delete", json!({"page": 0, "ids": [2]}));
        run(&mut again, "file.save", json!({}));
        assert_eq!(named(doc(&opened(&dir.path(name)))), ["p0.s1", "r1"], "{name}, with an edit of the simulation");
    }
}

#[test]
fn bpsim_v19_a_flat_drawing_keeps_the_simulation_in_its_one_document_and_says_nothing() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.fodg", &Drawing::new().page(&rect("A", (1.0, 1.0, 4.0, 2.0), "")).flat_bytes()));
    let page = doc(&s).pages.get(0).unwrap().id;
    let shape = id_of(doc(&s), 0, "A");
    // A flat drawing has no place for the rows of its resources, so the values are those of the page and its shape.
    simulate(&mut s, &scenario(&(cost(&format!("p{page}")) + &cost(&format!("p{page}.s{shape}")))));
    let made = element(doc(&s)).unwrap().clone();
    let answer = run(&mut s, "file.save", json!({}));
    assert_eq!((&answer["warnings"], &answer["dirty"]), (&json!([]), &json!(false)), "{answer}");
    let mut again = opened(&dir.path("a.fodg"));
    assert_eq!(element(doc(&again)), Some(&made));
    run(&mut again, "shape.delete", json!({"page": page, "ids": [shape]}));
    run(&mut again, "file.save", json!({}));
    assert_eq!(named(&as_filed(&dir, "a.fodg")), [format!("p{page}")]);
}

#[test]
fn a_file_with_no_stray_entry_is_the_baseline_and_a_save_of_it_changes_no_byte_of_its_data() {
    let dir = Dir::new();
    let mut s = vector(&dir);
    let before = as_filed(&dir, "a.vsdx").diacraft;
    run(&mut s, "file.save", json!({}));
    assert_eq!(as_filed(&dir, "a.vsdx").diacraft, before);
}
