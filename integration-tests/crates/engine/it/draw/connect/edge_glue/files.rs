//! Glue to the edge of a shape through a save and an opening: the end stays glued, and the point still goes with it.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{connect, drawn, glued, own_rows, points};
use crate::draw::shapes::edit::{drop_shape, id_of, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

const FORMATS: [&str; 3] = ["vsdx", "diacraft", "odg"];

/// Saves the drawing of `s` as `drawing.<extension>` in `dir`, and opens that file in a session of its own. The check after the save finds the drawing in the file; a new drawing saved as `.diacraft`
/// is not checked, since that file holds the whole model.
fn reopened(s: &mut Session, dir: &Dir, extension: &str) -> Session {
    let path = dir.path(&format!("drawing.{extension}"));
    let saved = run(s, "file.save_as", json!({"path": path}));
    let found = if extension == "diacraft" { Json::Null } else { json!([]) };
    assert_eq!(saved["checked"]["classes"], found, "{extension}: the file holds what the drawing does: {saved}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    back
}

#[test]
fn the_glue_and_its_point_come_back_and_still_go_together() {
    for extension in FORMATS {
        let (mut s, shape) = drawn();
        let lines = [1.0, 5.0].map(|x| connect(&mut s, x, json!({"id": shape, "x": 2.5, "y": 5.5})));
        let dir = Dir::new();
        let mut back = reopened(&mut s, &dir, extension);
        let d = back.document().unwrap();
        assert_eq!(points(d, shape), [("Width*0.25".to_owned(), "Height*1".to_owned(), 0.0, -1.0)], "{extension}");
        for line in lines {
            assert_eq!(glued(d, line, "End"), Some((shape, 0)), "{extension}");
        }
        run(&mut back, "shape.resize", json!({"page": 1, "id": shape, "x": 2.0, "y": 4.5, "width": 4.0, "height": 1.0}));
        assert!((num(back.document().unwrap(), lines[0], "EndX") - 3.0).abs() < 1.0e-6, "{extension}: the end follows the shape");
        run(&mut back, "shape.delete", json!({"ids": [lines[0]]}));
        assert_eq!(points(back.document().unwrap(), shape).len(), 1, "{extension}: one end holds the point");
        run(&mut back, "shape.delete", json!({"ids": [lines[1]]}));
        assert_eq!(points(back.document().unwrap(), shape).len(), 0, "{extension}: the program still knows that glue made the point");
        check_session(&back).unwrap();
    }
}

#[test]
fn a_shape_whose_point_went_is_saved_with_none() {
    for extension in FORMATS {
        let (mut s, shape) = drawn();
        let line = connect(&mut s, 1.0, json!({"id": shape, "x": 2.5, "y": 5.5}));
        run(&mut s, "shape.delete", json!({"ids": [line]}));
        assert_eq!(own_rows(s.document().unwrap(), shape), Some(0));
        let dir = Dir::new();
        let back = reopened(&mut s, &dir, extension);
        assert_eq!(points(back.document().unwrap(), shape), [], "{extension}");
    }
}

#[test]
fn a_point_beside_those_of_a_master_and_one_on_a_curve_come_back() {
    for extension in FORMATS {
        let mut s = blank_session();
        let stencil = drop_shape(&mut s, "rectangle", 3.0, 5.0);
        let ellipse = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[5.0, 4.0], [8.0, 6.0]]})));
        let (w, h) = (num(s.document().unwrap(), stencil, "Width"), num(s.document().unwrap(), stencil, "Height"));
        let first = connect(&mut s, 1.0, json!({"id": stencil, "x": 3.0 + 0.25 * w, "y": 5.0 + 0.5 * h}));
        let second = connect(&mut s, 2.0, json!({"id": ellipse, "x": 7.8, "y": 5.9}));
        let of_shape = |s: &Session| [stencil, ellipse].map(|id| points(s.document().unwrap(), id));
        let of_line = |s: &Session| [first, second].map(|id| glued(s.document().unwrap(), id, "End"));
        let place = |s: &Session| [first, second].map(|id| (num(s.document().unwrap(), id, "EndX"), num(s.document().unwrap(), id, "EndY")));
        let dir = Dir::new();
        let back = reopened(&mut s, &dir, extension);
        assert_eq!((of_shape(&back), of_line(&back)), (of_shape(&s), of_line(&s)), "{extension}");
        for (now, was) in place(&back).into_iter().zip(place(&s)) {
            assert!((now.0 - was.0).abs() < 1.0e-6 && (now.1 - was.1).abs() < 1.0e-6, "{extension}: {now:?} is not {was:?}");
        }
    }
}
