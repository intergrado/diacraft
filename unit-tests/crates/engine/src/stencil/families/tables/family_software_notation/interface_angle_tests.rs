//! The UML interfaces turn by their Angle of Interface handle: the foot of the stem stays at the middle of the bottom edge and
//! the head stands at the end of the stem, toward the handle. Every test drops a real master and drags its handle, as a person does.

use std::f64::consts::TAU;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use crate::Session;

/// The four interfaces: `(stencil, master, whether the head is a ball)`.
const MASTERS: [(&str, &str, bool); 4] = [
    ("uml-component", "uml-component.provided-interface", true),
    ("uml-component", "uml-component.required-interface", false),
    ("uml-deployment", "uml-deployment.provided-interface", true),
    ("uml-deployment", "uml-deployment.required-interface", false),
];

/// A millimetre in inches.
const MM: f64 = 1.0 / 25.4;

/// A place of the drawing: the two cells of a `Geometry` row, and where it is `u` across and `v` up from the foot while the figure stands upright.
struct Spot {
    ix: u32,
    row: u32,
    cells: (&'static str, &'static str),
    u: f64,
    v: f64,
}

/// The folder of a test's files, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-ifaceangle-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn session(units: &str) -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": units})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops `master` of `stencil` on page 1 with its middle at (5, 5) inches and answers its ID.
fn drop_on(s: &mut Session, stencil: &str, master: &str) -> u32 {
    let made = run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": 5.0, "y": 5.0, "page": 1}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// The id of the drawing's first page, which a reader of a file may number anew.
fn page_of(doc: &Document) -> u32 {
    doc.pages.get(0).unwrap().id
}

/// A number a cell of the shape `id` reads, its own or its master's.
fn number(doc: &Document, id: u32, addr: &CellAddr) -> f64 {
    let at = doc.find_shape(Owner::Page(page_of(doc)), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), addr)
        .and_then(|r| r.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("no number in {addr:?} of shape {id}"))
}

fn direct(doc: &Document, id: u32, name: &str) -> f64 {
    number(doc, id, &CellAddr::direct(name))
}

fn geometry(doc: &Document, id: u32, ix: u32, row: u32, cell: &str) -> f64 {
    number(doc, id, &CellAddr::in_row("Geometry", Some(ix), RowKey::Ix(row), cell))
}

/// The turn the figure holds, in radians anticlockwise from upright, if it holds one.
fn turn_of(doc: &Document, id: u32) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page_of(doc)), id).unwrap();
    let addr = CellAddr::in_row("User", None, RowKey::name("StemTurn"), "Value");
    Resolver::new(doc).resolve(&SheetRef::Shape(at), &addr).and_then(|r| r.value.cell?.value.as_ref()?.number())
}

/// Where the middle of the bottom edge of the unturned shape `id` is on the page: the foot.
fn foot(doc: &Document, id: u32) -> (f64, f64) {
    (direct(doc, id, "PinX"), direct(doc, id, "PinY") - direct(doc, id, "Height") * 0.5)
}

/// Drags the Angle of Interface handle to half an inch from the foot, `degrees` anticlockwise from straight up.
fn turn(s: &mut Session, id: u32, degrees: f64) {
    let (x, y) = foot(s.document().unwrap(), id);
    let angle = degrees.to_radians();
    drag(s, id, (x - 0.5 * angle.sin(), y + 0.5 * angle.cos()));
}

/// Drags the Angle of Interface handle to the place `to` of the page.
fn drag(s: &mut Session, id: u32, to: (f64, f64)) {
    let page = page_of(s.document().unwrap());
    run(s, "shape.move_control", json!({"id": id, "page": page, "row": "Row_1", "x": to.0, "y": to.1}));
}

fn spot(ix: u32, row: u32, u: f64, v: f64) -> Spot {
    Spot { ix, row, cells: ("X", "Y"), u, v }
}

/// The places of the upright figure of a shape `w` wide and `h` high.
fn upright(w: f64, h: f64, ball: bool) -> Vec<Spot> {
    let side = 2.0 * MM;
    let mut spots = vec![
        spot(1, 1, -side * 0.5, 0.0),
        spot(1, 2, side * 0.5, 0.0),
        spot(1, 3, side * 0.5, side),
        spot(1, 4, -side * 0.5, side),
        spot(1, 5, -side * 0.5, 0.0),
        spot(2, 1, 0.0, side),
        // The stem ends at the head: under the ball a width below the top, at the low side of the socket half a width below it.
        spot(2, 2, 0.0, if ball { h - w } else { h - w * 0.5 }),
    ];
    if ball {
        spots.push(spot(3, 1, 0.0, h - w * 0.5));
    } else {
        spots.extend([spot(3, 1, -w * 0.5, h), spot(3, 2, w * 0.5, h), Spot { ix: 3, row: 2, cells: ("A", "B"), u: 0.0, v: h - w * 0.5 }]);
    }
    spots
}

/// What is wrong with the figure of shape `id`, turned `degrees`: each place that is not where the turn about the foot takes it, the head's radius and the turn it holds.
fn wrongs(doc: &Document, id: u32, ball: bool, degrees: f64) -> Vec<String> {
    let (w, h) = (direct(doc, id, "Width"), direct(doc, id, "Height"));
    let (sin, cos) = degrees.to_radians().sin_cos();
    let mut wrong = Vec::new();
    for s in upright(w, h, ball) {
        let want = (w * 0.5 + s.u * cos - s.v * sin, s.u * sin + s.v * cos);
        let got = (geometry(doc, id, s.ix, s.row, s.cells.0), geometry(doc, id, s.ix, s.row, s.cells.1));
        if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
            wrong.push(format!("Geometry{} row {} {:?}: {got:?}, not {want:?}", s.ix, s.row, s.cells));
        }
    }
    if ball {
        // The head stays a circle of half the width: its right and its top points stand that far from its middle.
        let of = |cell: &str| geometry(doc, id, 3, 1, cell);
        let radius = [of("A") - of("X"), of("D") - of("Y")];
        let flat = [of("B") - of("Y"), of("C") - of("X")];
        if radius.iter().any(|r| (r - w * 0.5).abs() > 1e-6) || flat.iter().any(|d| d.abs() > 1e-6) {
            wrong.push(format!("the ball is no circle of half the width: {radius:?}, {flat:?}"));
        }
    }
    match turn_of(doc, id) {
        Some(held) => {
            let short = (held - degrees.to_radians()).rem_euclid(TAU);
            if short.min(TAU - short) > 1e-6 {
                wrong.push(format!("the turn is {held}, not {}", degrees.to_radians()));
            }
        }
        None => wrong.push("the figure holds no turn".to_owned()),
    }
    wrong
}

#[test]
fn a_dropped_interface_stands_upright_point_for_point() {
    let mut wrong = Vec::new();
    for (stencil, master, ball) in MASTERS {
        for units in ["metric", "us"] {
            let mut s = session(units);
            let id = drop_on(&mut s, stencil, master);
            wrong.extend(wrongs(s.document().unwrap(), id, ball, 0.0).into_iter().map(|w| format!("{master}, {units}: {w}")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_dragged_angle_handle_turns_the_stem_about_its_foot_and_the_head_stays_at_its_end() {
    let mut wrong = Vec::new();
    for (stencil, master, ball) in MASTERS {
        for units in ["metric", "us"] {
            let mut s = session(units);
            let id = drop_on(&mut s, stencil, master);
            for degrees in [90.0, 180.0, 200.0, 270.0] {
                turn(&mut s, id, degrees);
                wrong.extend(wrongs(s.document().unwrap(), id, ball, degrees).into_iter().map(|w| format!("{master}, {units}, {degrees}: {w}")));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_resized_interface_turns_the_same_way() {
    let mut wrong = Vec::new();
    for (stencil, master, ball) in MASTERS {
        let mut s = session("metric");
        let id = drop_on(&mut s, stencil, master);
        let doc = s.document().unwrap();
        let (x, y) = (direct(doc, id, "PinX"), direct(doc, id, "PinY"));
        run(&mut s, "shape.resize", json!({"id": id, "page": 1, "x": x - 0.25, "y": y - 1.5, "width": 0.5, "height": 3.0}));
        for degrees in [0.0, 90.0, 200.0] {
            if degrees > 0.0 {
                turn(&mut s, id, degrees);
            }
            wrong.extend(wrongs(s.document().unwrap(), id, ball, degrees).into_iter().map(|w| format!("{master}, {degrees}: {w}")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_handle_on_the_foot_or_a_stem_of_no_length_is_no_error() {
    let mut wrong = Vec::new();
    for (stencil, master, ball) in MASTERS {
        let mut s = session("metric");
        let id = drop_on(&mut s, stencil, master);
        turn(&mut s, id, 90.0);
        let back = foot(s.document().unwrap(), id);
        drag(&mut s, id, back);
        wrong.extend(wrongs(s.document().unwrap(), id, ball, 0.0).into_iter().map(|w| format!("{master}, on the foot: {w}")));
        // Height as the width: the stem from the head to the foot has no length.
        let width = direct(s.document().unwrap(), id, "Width");
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": format!("{width} in")}));
        wrong.extend(wrongs(s.document().unwrap(), id, ball, 0.0).into_iter().map(|w| format!("{master}, no stem: {w}")));
        turn(&mut s, id, 90.0);
        wrong.extend(wrongs(s.document().unwrap(), id, ball, 90.0).into_iter().map(|w| format!("{master}, no stem turned: {w}")));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_label_keeps_its_own_handle_while_the_stem_turns() {
    let mut wrong = Vec::new();
    for (stencil, master, _) in MASTERS {
        let mut s = session("metric");
        let id = drop_on(&mut s, stencil, master);
        let label = |doc: &Document| {
            let row = |cell: &str| number(doc, id, &CellAddr::in_row("Control", None, RowKey::name("Row_2"), cell));
            [direct(doc, id, "TxtPinX"), direct(doc, id, "TxtPinY"), row("X"), row("Y")]
        };
        let before = label(s.document().unwrap());
        turn(&mut s, id, 200.0);
        let after = label(s.document().unwrap());
        if before.iter().zip(after.iter()).any(|(a, b)| (a - b).abs() > 1e-9) {
            wrong.push(format!("{master}: the label moved from {before:?} to {after:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_turned_interface_reads_back_from_vsdx_odg_and_diacraft_and_still_turns() {
    let mut wrong = Vec::new();
    for file in ["a.vsdx", "a.odg", "a.diacraft"] {
        for (stencil, master, ball) in MASTERS {
            let mut s = session("metric");
            let id = drop_on(&mut s, stencil, master);
            turn(&mut s, id, 200.0);
            let dir = Dir::new();
            let path = dir.path(file);
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = Session::new();
            run(&mut again, "file.open", json!({"path": path}));
            wrong.extend(wrongs(again.document().unwrap(), id, ball, 200.0).into_iter().map(|w| format!("{master}, {file}: {w}")));
            turn(&mut again, id, 90.0);
            wrong.extend(wrongs(again.document().unwrap(), id, ball, 90.0).into_iter().map(|w| format!("{master}, {file}, turned again: {w}")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// An end glued to the whole interface meets the middle of the side of the upright figure's box, and the head once it turns out of the box.
#[test]
fn an_end_glued_to_the_whole_interface_follows_its_head() {
    let mut wrong = Vec::new();
    for (stencil, master, _) in MASTERS.into_iter().filter(|(_, _, ball)| *ball) {
        let mut s = session("metric");
        let id = drop_on(&mut s, stencil, master);
        let doc = s.document().unwrap();
        let (x, y) = foot(doc, id);
        let (w, h) = (direct(doc, id, "Width"), direct(doc, id, "Height"));
        let line = run(&mut s, "connector.add", json!({"from": {"x": x - 3.0, "y": y}, "to": {"id": id}, "page": 1}));
        let line = u32::try_from(line["id"].as_u64().unwrap()).unwrap();
        let end = |s: &Session| (direct(s.document().unwrap(), line, "EndX"), direct(s.document().unwrap(), line, "EndY"));
        let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
        let (before, want_before) = (end(&s), (x - w * 0.5, y + h * 0.5));
        turn(&mut s, id, 90.0);
        // Turned a quarter, the head points left of the foot: its far side is `h` from the foot.
        let (after, want_after) = (end(&s), (x - h, y));
        if !near(before, want_before) {
            wrong.push(format!("{master}: the end started at {before:?}, not {want_before:?}"));
        }
        if !near(after, want_after) {
            wrong.push(format!("{master}: after the turn the end is at {after:?}, not {want_after:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
