//! A connector of a stencil's Dynamic connector lies level on the page, its box as wide and as high as its ends are apart. Where a way round a shape moves an end to another side of its shape
//! (item 5), the route is laid in that box, and the line is drawn from its begin to its end as a plain connector is.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{box_of, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The stencils whose Dynamic connector is tried.
const LOOKS: [&str; 3] = ["connectors", "orgchart", "orgchart-shaded"];

type P = (f64, f64);

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// A box above three that stand side by side, and a line from it to the first of the three, which the second stands in the way of; the line is of the stencil `look`, or a plain one.
/// → the session, the line and the box in the way.
fn over_three(look: Option<&str>) -> (Session, u32, u32) {
    let mut s = blank_session();
    let [top, first, middle, _] = [(4.25, 9.5), (2.0, 5.5), (4.25, 5.5), (6.5, 5.5)].map(|(x, y)| drop_shape(&mut s, "process", x, y));
    let mut asked = json!({"from": {"id": top}, "to": {"id": first}, "page": 1});
    if let Some(look) = look {
        asked["stencil"] = Value::from(look);
        asked["master"] = Value::from(format!("{look}.dynamic-connector"));
    }
    let line = id_of(&run(&mut s, "connector.add", asked));
    (s, line, middle)
}

/// The corners of the line, held to begin and end where its ends are, with every leg level or upright and none through the box in the way.
fn corners(s: &Session, line: u32, middle: u32, what: &str) -> Vec<P> {
    let d = doc(s);
    let way = route(d, line);
    let ends = [(num(d, line, "BeginX"), num(d, line, "BeginY")), (num(d, line, "EndX"), num(d, line, "EndY"))];
    assert!(near(way[0], ends[0]) && near(way[way.len() - 1], ends[1]), "{what}: {way:?} runs from {:?} to {:?}", ends[0], ends[1]);
    assert!(way.windows(2).all(|leg| (leg[0].0 - leg[1].0).abs() < 1.0e-6 || (leg[0].1 - leg[1].1).abs() < 1.0e-6), "{what}: {way:?}");
    assert_eq!(enters(&way, box_of(d, middle)), None, "{what}: {way:?}");
    way
}

#[test]
fn a_connector_of_a_stencil_that_goes_round_a_shape_is_drawn_from_its_begin_to_its_end() {
    let (s, line, middle) = over_three(None);
    let plain = corners(&s, line, middle, "plain");
    for look in LOOKS {
        let (mut s, line, middle) = over_three(Some(look));
        let way = corners(&s, line, middle, look);
        if look == "connectors" {
            assert!(way.len() == plain.len() && way.iter().zip(&plain).all(|(a, b)| near(*a, *b)), "{way:?} against {plain:?}");
        }
        assert_eq!(num(doc(&s), line, "Angle"), 0.0, "{look}: the box is not turned");
        // The saved drawing holds the same line.
        let dir = Dir::new();
        for ext in ["diacraft", "vsdx"] {
            let path = dir.path(&format!("round.{ext}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({"path": path}));
            let read = corners(&back, line, middle, &format!("{look} {ext}"));
            assert!(read.len() == way.len() && read.iter().zip(&way).all(|(a, b)| near(*a, *b)), "{look} {ext}: {read:?} against {way:?}");
        }
    }
}

#[test]
fn a_connector_of_a_stencil_follows_a_shape_moved_into_its_way() {
    for look in LOOKS {
        let (mut s, line, middle) = over_three(Some(look));
        let before = corners(&s, line, middle, look);
        run(&mut s, "shape.move", json!({"ids": [middle], "dx": -1.0, "dy": 1.5, "page": 1}));
        let after = corners(&s, line, middle, &format!("{look} moved"));
        run(&mut s, "shape.move", json!({"ids": [middle], "dx": 1.0, "dy": -1.5, "page": 1}));
        let again = corners(&s, line, middle, &format!("{look} moved back"));
        assert!(again.len() == before.len() && again.iter().zip(&before).all(|(a, b)| near(*a, *b)), "{look}: {before:?}, {after:?}, {again:?}");
    }
}
