//! **Lines of a new metric page**, whose average shape size is 5 mm and whose Connector to shape is 2.5 mm: a level line between two free places steps from 12.5 mm on, and the corners between two shapes
//! stand where those two lengths put them. The same lines stand in a drawing saved in each format and opened again.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::flow_turns::{assert_none, joined, off};
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::support::odg_build::Dir;
use crate::{check_session, run};

const MM: f64 = 1.0 / 25.4;

type P = (f64, f64);

/// A drawing as `file.new` makes it from `new`: nothing of its routing is set.
fn page_of(new: Value) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", new);
    run(&mut s, "page.auto_size", json!({"on": false}));
    s
}

/// [`page_of`] a blank metric drawing.
fn page() -> Session {
    page_of(json!({"units": "metric"}))
}

/// A place given in mm on paper, in the inches that commands take.
fn inches((x, y): P) -> P {
    (x * MM, y * MM)
}

fn place(at: P) -> Value {
    let (x, y) = inches(at);
    json!({"x": x, "y": y})
}

/// Processes, 20 by 15 mm, with their middles at `a` and `b` in mm, joined by a right-angle connector between the whole of each.
fn two_boxes(s: &mut Session, a: P, b: P) -> u32 {
    let ids = [a, b].map(|at| {
        let (x, y) = inches(at);
        let id = drop_shape(s, "process", x, y);
        let (width, height) = (20.0 * MM, 15.0 * MM);
        run(s, "shape.resize", json!({"id": id, "x": x - width / 2.0, "y": y - height / 2.0, "width": width, "height": height}));
        id
    });
    joined(s, json!({"id": ids[0]}), json!({"id": ids[1]}))
}

/// A connector between two free places, at 150 mm up the page from `from` to `to` mm across it.
fn level_line(s: &mut Session, to: f64) -> u32 {
    joined(s, place((75.0, 150.0)), place((to, 150.0)))
}

/// The corners of connector `id`, in mm on paper.
fn corners(s: &mut Session, id: u32) -> Vec<P> {
    let points: Vec<P> = serde_json::from_value(run(s, "connector.path", json!({"id": id}))["points"].clone()).unwrap();
    points.into_iter().map(|(x, y)| (x / MM, y / MM)).collect()
}

/// A level line 12.5 mm long, the average shape size and the space between shapes together, is straight, and one 13 mm long steps down and back: by half the space between shapes on a blank page, and
/// by 0.176 in on the page of Basic Diagram, which has a color scheme.
#[test]
fn a_level_line_of_12_5_mm_is_straight_and_one_of_13_mm_has_the_step() {
    let mut wrong = Vec::new();
    for (what, new, down) in
        [("a blank page", json!({"units": "metric"}), 3.75), ("Basic Diagram", json!({"units": "metric", "template": "basic_diagram"}), 0.176 * 25.4)]
    {
        let mut s = page_of(new.clone());
        let short = level_line(&mut s, 87.5);
        wrong.push(off(&format!("{what}, 12.5 mm"), &mut s, short, &[inches((75.0, 150.0)), inches((87.5, 150.0))]));
        let mut s = page_of(new);
        let long = level_line(&mut s, 88.0);
        let step = [(75.0, 150.0), (75.0, 150.0 - down), (88.0, 150.0 - down), (88.0, 150.0)].map(inches);
        wrong.push(off(&format!("{what}, 13 mm"), &mut s, long, &step));
    }
    assert_none(wrong);
}

/// On a slant the line leaves by the side from `BlockSize` and `AvenueSize` together less a tenth of the shorter sides: 12.5 - 3 = 9.5 mm apart across, and these are 10.
#[test]
fn the_corner_on_a_slant_goes_by_the_shape_size_of_5_mm() {
    let mut s = page();
    let line = two_boxes(&mut s, (50.0, 150.0), (80.0, 130.0));
    assert_none([off("on a slant", &mut s, line, &[inches((60.0, 150.0)), inches((80.0, 150.0)), inches((80.0, 137.5))])]);
}

/// With 15 mm between shapes the least leg at a corner is Connector to shape, 2.5 mm: a second box 10.3 mm up leaves a leg of 2.8 mm, and the line turns once.
#[test]
fn the_least_leg_at_a_corner_is_connector_to_shape_2_5_mm() {
    let mut s = page();
    run(&mut s, "page.set_routing", json!({"between_shapes": {"x": 15.0 * MM, "y": 15.0 * MM}}));
    let line = two_boxes(&mut s, (50.0, 150.0), (90.0, 160.3));
    assert_none([off("one bend", &mut s, line, &[inches((60.0, 150.0)), inches((90.0, 150.0)), inches((90.0, 152.8))])]);
}

/// The cells and the lines of the page, as the drawing holds them: each of the eight spacing cells in drawing units, and the corners of each connector.
fn kept(s: &mut Session, lines: &[u32]) -> (Vec<Option<f64>>, Vec<Vec<P>>) {
    let page = doc(s).page(1).unwrap();
    let cells = ["AvenueSizeX", "AvenueSizeY", "BlockSizeX", "BlockSizeY", "LineToNodeX", "LineToNodeY", "LineToLineX", "LineToLineY"]
        .map(|name| page.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()))
        .to_vec();
    (cells, lines.iter().map(|&id| corners(s, id)).collect())
}

#[test]
fn the_cells_and_the_lines_are_the_same_after_each_format() {
    let dir = Dir::new();
    for ext in ["vsdx", "odg", "diacraft"] {
        let mut s = page();
        let lines = [level_line(&mut s, 88.0), two_boxes(&mut s, (50.0, 100.0), (80.0, 80.0))];
        let was = kept(&mut s, &lines);
        assert_eq!(was.0.iter().filter(|cell| cell.is_some()).count(), 8, "{ext}: the new page holds all eight");
        let path = dir.path(&format!("lines.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        let now = kept(&mut s, &lines);
        for (a, b) in was.0.iter().zip(&now.0) {
            assert!((a.unwrap() - b.unwrap()).abs() < 1.0e-6, "{ext}: {was:?} and {now:?}");
        }
        for (a, b) in was.1.iter().zip(&now.1) {
            assert_eq!(a.len(), b.len(), "{ext}: {a:?} and {b:?}");
            assert!(a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-3 && (p.1 - q.1).abs() < 1.0e-3), "{ext}: {a:?} and {b:?}");
        }
        assert_eq!(num(doc(&s), lines[0], "ObjType"), 2.0, "{ext}: the line is still a connector");
        assert_eq!(check_session(&s), Ok(()), "{ext}");
    }
}
