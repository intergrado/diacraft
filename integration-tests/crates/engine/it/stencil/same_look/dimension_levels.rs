//! The dimensions that stay level, or plumb, between ends at two heights through a file (S-R14, S-R15, SV8, SV9): where they stand, their figures and their words are the same
//! when the drawing is opened again, and they go on from there when an end, a handle or a shape that they are glued to is moved.

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use super::dimension_sets::words;
use super::drawing::Drawing;
use super::drop_sizes::{self, Page};
use super::reader::Reader;
use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// The dimensions that stay level, and whether each measures up the page.
const LEVEL: [(&str, bool); 16] = [
    ("dimensioning-architectural.horizontal", false),
    ("dimensioning-architectural.horizontal-baseline", false),
    ("dimensioning-architectural.horizontal-outside", false),
    ("dimensioning-architectural.vertical", true),
    ("dimensioning-architectural.vertical-baseline", true),
    ("dimensioning-architectural.vertical-outside", true),
    ("dimensioning-engineering.horizontal", false),
    ("dimensioning-engineering.horizontal-baseline", false),
    ("dimensioning-engineering.horizontal-outside", false),
    ("dimensioning-engineering.ordinate-horizontal", false),
    ("dimensioning-engineering.ordinate-multi-horizontal", false),
    ("dimensioning-engineering.ordinate-multi-vertical", true),
    ("dimensioning-engineering.ordinate-vertical", true),
    ("dimensioning-engineering.vertical", true),
    ("dimensioning-engineering.vertical-baseline", true),
    ("dimensioning-engineering.vertical-outside", true),
];

/// Where the ends stand, in millimetres from the begin: along the axis, and to the side of the lines.
const ENDS: [(f64, f64); 4] = [(25.0, 20.0), (25.0, -20.0), (-25.0, 20.0), (-25.0, -20.0)];

/// The cells that say where a dimension stands.
const FRAME: [&str; 8] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX"];

const FILES: [&str; 3] = ["levels.vsdx", "levels.odg", "levels.diacraft"];

const MM: f64 = 25.4;

/// A dimension as a person sees it: where it stands and how it is turned, its figure and its words.
type Seen = ([f64; 8], Drawing, Vec<String>);

fn page_id(doc: &Document) -> u32 {
    doc.pages.get(0).unwrap().id
}

/// The `ID` of the shape at the place `at` of the first page's list: the numbers of the shapes are not kept in each format.
fn id_at(doc: &Document, at: usize) -> u32 {
    doc.pages.get(0).unwrap().shapes.get(at).unwrap().id
}

fn numbers<const N: usize>(doc: &Document, at: usize, names: [&str; N]) -> [f64; N] {
    let reader = Reader::new(doc, &[ShapeRef::top(Owner::Page(page_id(doc)), u32::try_from(at).unwrap())]);
    let sheet = SheetRef::Shape(reader.shapes[0].at.clone());
    names.map(|name| reader.number(&sheet, &CellAddr::direct(name)))
}

fn seen(doc: &Document, at: usize) -> Seen {
    let reader = Reader::new(doc, &[ShapeRef::top(Owner::Page(page_id(doc)), u32::try_from(at).unwrap())]);
    (numbers(doc, at, FRAME), reader.drawing(), words(doc, at))
}

fn see(s: &Session, count: usize) -> Vec<Seen> {
    (0..count).map(|at| seen(s.document().unwrap(), at)).collect()
}

/// Asserts that the first dimensions of the page are as they `were`, none of them turned with its ends.
fn assert_as(s: &Session, were: &[Seen], what: &str) {
    for (at, (was, is)) in were.iter().zip(see(s, were.len())).enumerate() {
        let (master, upright) = LEVEL[at % LEVEL.len()];
        let what = format!("{what}: {master}, the place {at} of the page");
        let turn: f64 = if upright { 90.0 } else { 0.0 };
        assert!((is.0[6] - turn.to_radians()).abs() < 1.0e-9, "{what}: it leans: {:?}", is.0);
        assert!(was.0.iter().zip(&is.0).all(|(a, b)| (a - b).abs() < 1.0e-5), "{what}: it stands at {:?}, not {:?}", is.0, was.0);
        assert!(was.1.alike(&is.1), "{what}: it is drawn otherwise");
        assert_eq!(was.2, is.2, "{what}");
    }
}

/// Takes the end of the dimension at the place `at`, or its yellow handle of the row `handle`, to (`along`, `side`), as [`ENDS`] says a place.
fn drag(s: &mut Session, at: usize, handle: &str, (along, side): (f64, f64)) {
    let doc = s.document().unwrap();
    let (page, id, [x, y]) = (page_id(doc), id_at(doc, at), numbers(doc, at, ["BeginX", "BeginY"]));
    let (dx, dy) = if LEVEL[at % LEVEL.len()].1 { (-side, along) } else { (along, side) };
    let (x, y) = (x + dx / MM, y + dy / MM);
    if handle == "end" {
        run(s, "shape.set_end", json!({"id": id, "page": page, "end": handle, "x": x, "y": y}));
    } else {
        run(s, "shape.move_control", json!({"id": id, "page": page, "row": handle, "x": x, "y": y}));
    }
}

/// Whether the dimension measures to further ends, which its first three handles hold.
fn is_a_set(master: &str) -> bool {
    master.ends_with("-baseline") || master.contains(".ordinate-multi-")
}

/// What a person does next: the end goes to a third height, the line or the numbers further out, and the number, or the end of the third line, to a place of its own.
fn go_on(s: &mut Session) {
    for at in 0..LEVEL.len() * ENDS.len() {
        drag(s, at, "end", (31.0, -9.0));
        let master = LEVEL[at % LEVEL.len()].0;
        if is_a_set(master) {
            drag(s, at, "Row_4", (0.0, 11.0));
            drag(s, at, "Row_2", (55.0, 6.0));
        } else {
            drag(s, at, "Row_1", (0.0, 11.0));
        }
        if !is_a_set(master) && !master.contains(".ordinate-") {
            drag(s, at, "Row_2", (5.0, 24.0));
        }
    }
}

fn opened(dir: &Dir, name: &str) -> Session {
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path(name)}));
    assert_eq!(check_session(&back), Ok(()), "{name}");
    back
}

#[test]
fn a_dimension_between_two_heights_is_the_same_in_each_format_and_goes_on_from_there() {
    for (page, kind) in [(Page::Metric, "metric"), (Page::Us, "us")] {
        let mut s = drop_sizes::blank(page);
        let first = page_id(s.document().unwrap());
        for end in ENDS {
            for (master, _) in LEVEL {
                let at = s.document().unwrap().pages.get(0).unwrap().shapes.len();
                run(&mut s, "shape.drop", json!({"master": master, "page": first, "x": 4.0, "y": 5.5}));
                drag(&mut s, at, "end", end);
                if is_a_set(master) {
                    drag(&mut s, at, "Row_1", (end.0 * 1.6, 3.0));
                }
            }
        }
        let count = LEVEL.len() * ENDS.len();
        let dir = Dir::new();
        for name in FILES {
            run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        }
        let made = see(&s, count);
        assert_as(&s, &made, kind);
        assert!(made.iter().zip(LEVEL.iter().cycle()).all(|(seen, (master, _))| (seen.2.len() == 2) == is_a_set(master)), "{kind}: the numbers");
        go_on(&mut s);
        let then = see(&s, count);
        for name in FILES {
            let mut back = opened(&dir, name);
            assert_as(&back, &made, &format!("{name}, {kind}"));
            go_on(&mut back);
            assert_as(&back, &then, &format!("{name}, {kind}, gone on with"));
        }
    }
}

#[test]
fn a_dimension_glued_to_two_shapes_at_two_heights_stays_level_when_one_is_moved_after_opening() {
    for (page, kind) in [(Page::Metric, "metric"), (Page::Us, "us")] {
        let mut s = drop_sizes::blank(page);
        let first = page_id(s.document().unwrap());
        let mut drop =
            |master: &str, x: f64, y: f64| run(&mut s, "shape.drop", json!({"master": master, "page": first, "x": x, "y": y}))["id"].clone();
        let lines = LEVEL.map(|(master, _)| drop(master, 4.0, 8.0));
        let (a, b) = (drop("rectangle", 3.0, 3.0), drop("rectangle", 6.0, 5.5));
        for line in &lines {
            for (end, to) in [("begin", &a), ("end", &b)] {
                run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"id": to, "point": 0}}));
            }
        }
        let dir = Dir::new();
        for name in FILES {
            run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        }
        let moved = |s: &mut Session| {
            let doc = s.document().unwrap();
            let (page, id) = (page_id(doc), id_at(doc, LEVEL.len() + 1));
            run(s, "shape.move", json!({"ids": [id], "page": page, "dx": 0.5, "dy": -4.0}));
        };
        let made = see(&s, LEVEL.len());
        assert_as(&s, &made, kind);
        moved(&mut s);
        let then = see(&s, LEVEL.len());
        assert!(made.iter().zip(&then).all(|(was, is)| was.2 != is.2), "{kind}: each measures anew");
        for name in FILES {
            let mut back = opened(&dir, name);
            assert_as(&back, &made, &format!("{name}, {kind}"));
            moved(&mut back);
            assert_as(&back, &then, &format!("{name}, {kind}, a shape moved"));
        }
    }
}
