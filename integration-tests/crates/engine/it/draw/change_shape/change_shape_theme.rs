//! A changed shape has the look of its new master and the theme of its page, and holds of its own what a person gave it (`docs/commands/shapes.md`), in a new drawing and in one of each
//! kind of file.

use diacraft_doc::{CellAddr, Links};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::draw::sheet::own_style::{holds, links};
use crate::support::native_common::{Dir, opened, pinned};
use crate::{check_session, run, snapshot};

/// The fill and the line of a shape, as the controls show them.
fn look(s: &mut Session, id: u32) -> [Json; 3] {
    let shown = run(s, "shape.formatting", json!({ "ids": [id], "page": 1 }))["shapes"][0].clone();
    ["fill", "line", "weight"].map(|key| shown[key].clone())
}

/// Changes the shape `id` of page 1 into the master `to` → the `ID` that it has then.
fn changed(s: &mut Session, id: u32, to: &str) -> u32 {
    let said = run(s, "shape.change", json!({ "page": 1, "ids": [id], "master": to }));
    assert_eq!(said["skipped"], json!([]), "{said}");
    u32::try_from(said["renumbered"][0]["now"].as_u64().unwrap()).unwrap()
}

fn themed() -> Session {
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    s
}

/// The shape `id` holds nothing of its look itself: no link to a style, no weight and no color of a line, and no Quick Style.
fn assert_holds_no_look(s: &Session, id: u32, what: &str) {
    assert_eq!(links(doc(s), id), Links::default(), "{what}");
    for cell in ["LineWeight", "LineColor", "QuickStyleLineMatrix", "QuickStyleFillMatrix"] {
        assert!(!holds(doc(s), id, &CellAddr::direct(cell)), "{what}: {cell}");
    }
}

/// The shape `id` looks as one of the master `like` that is dropped on the page now, with the theme that the page has and with another.
fn assert_looks_as_a_dropped_one(s: &mut Session, id: u32, like: &str, what: &str) {
    let dropped = drop_shape(s, like, 6.0, 6.0);
    assert_eq!(look(s, id), look(s, dropped), "{what}");
    run(s, "theme.apply", json!({ "theme": "inkstone", "variant": 3 }));
    assert_eq!(look(s, id), look(s, dropped), "{what}, with another theme");
    check_session(s).unwrap();
}

#[test]
fn a_shape_of_a_stencil_keeps_the_theme_in_a_new_drawing_and_in_each_kind_of_file() {
    for file in [None, Some("a.diacraft"), Some("a.vsdx"), Some("a.odg")] {
        let dir = Dir::new();
        let mut s = themed();
        let shape = drop_shape(&mut s, "rectangle", 2.0, 2.0);
        let before = look(&mut s, shape);
        if let Some(name) = file {
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            s = opened(&dir.path(name));
        }
        let now = changed(&mut s, shape, "ellipse");
        assert_eq!(look(&mut s, now), before, "{file:?}");
        if file == Some("a.odg") {
            // (The element in an `.odg` names the weight that the shape shows, and a read gives it to the shape, which keeps it as one that a person set.)
            assert_eq!(links(doc(&s), now), Links::default());
            assert!(!holds(doc(&s), now, &CellAddr::direct("LineColor")));
        } else {
            assert_holds_no_look(&s, now, &format!("{file:?}"));
        }
        assert_looks_as_a_dropped_one(&mut s, now, "ellipse", &format!("{file:?}"));
    }
}

/// A drawn shape follows the theme by links of its own, which go: they would hide what the new master says. Its size is its own.
#[test]
fn a_drawn_shape_keeps_the_theme_and_its_size() {
    let mut s = themed();
    let drawn = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]] })));
    let now = changed(&mut s, drawn, "ellipse");
    assert_holds_no_look(&s, now, "a drawn rectangle");
    let size = ["Width", "Height"].map(|name| num(doc(&s), now, name));
    assert_eq!(size, [2.0, 1.0]);
    assert_looks_as_a_dropped_one(&mut s, now, "ellipse", "a drawn rectangle");
}

/// A shape beside another of its master on a locked layer follows the theme by links of its own and holds what its master says: none of that goes to the next master.
#[test]
fn what_a_shape_holds_for_its_old_master_goes() {
    let mut s = pinned();
    let [locked, free] = [2.0, 5.0].map(|x| drop_shape(&mut s, "rectangle", x, 2.0));
    run(&mut s, "layer.add", json!({ "name": "Frozen" }));
    run(&mut s, "layer.assign", json!({ "ids": [locked], "layers": ["Frozen"] }));
    run(&mut s, "layer.set", json!({ "layer": "Frozen", "lock": true }));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    assert_ne!(links(doc(&s), free), Links::default(), "it is linked itself");
    assert!(holds(doc(&s), free, &CellAddr::direct("LineWeight")));
    let now = changed(&mut s, free, "ellipse");
    assert_holds_no_look(&s, now, "beside a locked one");
    assert_looks_as_a_dropped_one(&mut s, now, "ellipse", "beside a locked one");
}

/// A group takes the theme as a dropped one does: its front, and the faces by shades of it.
#[test]
fn a_shape_that_becomes_a_group_keeps_the_theme() {
    let mut s = themed();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let now = changed(&mut s, shape, "cube");
    assert_looks_as_a_dropped_one(&mut s, now, "cube", "a rectangle that is a cube");
}

#[test]
fn a_connector_keeps_the_theme_as_another_connector() {
    let mut s = themed();
    let ends = [2.0, 6.0].map(|x| drop_shape(&mut s, "rectangle", x, 2.0));
    let line = id_of(&run(&mut s, "connector.add", json!({ "page": 1, "from": { "id": ends[0] }, "to": { "id": ends[1] } })));
    let first = changed(&mut s, line, "gane-sarson.data-flow");
    let [_, color, _] = look(&mut s, first);
    let second = changed(&mut s, first, "uml-class.generalization");
    assert_holds_no_look(&s, second, "a connector");
    let dropped = drop_shape(&mut s, "uml-class.generalization", 6.0, 6.0);
    assert_eq!([&look(&mut s, second)[1], &look(&mut s, dropped)[1]], [&color, &color], "the color of the line");
}

/// On a page with no theme nothing of a theme is written: the drawing has no style more, and no master a link more.
#[test]
fn a_page_with_no_theme_gets_none() {
    let mut s = pinned();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let styles = doc(&s).styles.len();
    let now = changed(&mut s, shape, "ellipse");
    let dropped = drop_shape(&mut s, "ellipse", 6.0, 6.0);
    assert_eq!(look(&mut s, now), look(&mut s, dropped));
    assert_eq!(doc(&s).styles.len(), styles);
    assert_eq!(diacraft_engine::theme::theme_style_id(doc(&s)), None);
}

/// A shape that was put on the page with Apply Theme to New Shapes off has no part of the theme, and what a person chose stays.
#[test]
fn what_follows_no_theme_and_what_a_person_chose_stay_as_they_were() {
    let mut s = themed();
    let red = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "shape.format", json!({ "page": 1, "ids": [red], "fill": "#ff0000" }));
    run(&mut s, "theme.apply_to_new_shapes", json!({ "on": false }));
    let plain = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    run(&mut s, "shape.format", json!({ "page": 1, "ids": [plain], "weight": 4.0 }));
    let (with, without) = (look(&mut s, red), look(&mut s, plain));
    assert_ne!(with[1], without[1], "the line of the theme, and that of none");
    let [red, plain] = [red, plain].map(|id| changed(&mut s, id, "ellipse"));
    assert_eq!((look(&mut s, red), look(&mut s, plain)), (with, without));
    assert!(holds(doc(&s), red, &CellAddr::direct("FillForegnd")) && holds(doc(&s), plain, &CellAddr::direct("LineWeight")));
}

#[test]
fn one_undo_takes_the_change_and_the_theme_back() {
    let mut s = themed();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let before = snapshot(&s);
    changed(&mut s, shape, "ellipse");
    let after = snapshot(&s);
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document() == before.document.as_ref(), "one step takes it back, to the bit");
    run(&mut s, "edit.redo", json!({}));
    assert!(s.document() == after.document.as_ref(), "and one gives it again");
}
