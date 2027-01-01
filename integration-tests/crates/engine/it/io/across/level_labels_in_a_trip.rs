//! A label on a bend whose chord is level, or level but for the rounding of its ends, is written to a VSDX file as on a level chord: its `TxtAngle` holds no turn of the chord as a number
//! (N5 of is about a chord that tilts). A half turn of the shape a connector is glued to gives such a chord, 1.9e-16 rad
//! here, and an `.odg` file, which keeps a hundredth of a millimetre, may read it back at 0. The drawing written to a VSDX file before and after an `.odg` round trip then held a formula on
//! the one side alone.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run};

/// The formula and the value of the cell `name` of shape `id` on the first page of a file read back.
fn cell_of(file: &Document, id: u32, name: &str) -> (Option<String>, Option<f64>) {
    let page = file.pages.iter().next().expect("the file has a page");
    let at = file.find_shape(Owner::Page(page.id), id).unwrap_or_else(|| panic!("the file has no shape {id}"));
    let resolver = Resolver::new(file);
    let found = resolver.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).unwrap_or_else(|| panic!("shape {id} has no {name}"));
    let cell = found.formula.cell;
    (cell.and_then(|c| c.formula.text()).map(str::to_owned), found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
}

fn vsdx_of(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

/// Two rectangles joined by a connector with a label, the second one turned by a half turn: the connector leaves the first by its left side, goes round over it to the point that the turn
/// brought to the top of the second, and its label stands off the middle of its chord. The two ends are at one height, 6.65 in, one of them as a sum that rounds otherwise. → the session
/// and the connector's `ID`.
fn joined_round_a_turn() -> (Session, u32) {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 6.65);
    let second = drop_shape(&mut s, "rectangle", 6.0, 6.3);
    run(&mut s, "sheet.set_cell", json!({"id": second, "page": 1, "cell": "Height", "formula": "0.7 in"}));
    let ends = json!({"from": {"id": first, "point": 3}, "to": {"id": second, "point": 0}, "page": 1});
    let link = id_of(&run(&mut s, "connector.add", ends));
    run(&mut s, "shape.set_text", json!({"id": link, "text": "yes"}));
    run(&mut s, "shape.rotate", json!({"ids": [second], "page": 1, "by": 180}));
    (s, link)
}

#[test]
fn a_label_on_a_chord_level_but_for_rounding_is_written_as_on_a_level_chord_before_and_after_an_odg_trip() {
    let (mut s, link) = joined_round_a_turn();
    let angle = num(doc(&s), link, "Angle");
    assert!(angle != 0.0 && angle.abs() < 1.0e-12, "the case needs a chord level but for rounding, and the connector's angle is {angle} rad");
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("direct.vsdx")}));
    run(&mut s, "file.save_as", json!({"path": dir.path("trip.odg")}));
    let mut back = opened(&dir.path("trip.odg"));
    run(&mut back, "file.save_as", json!({"path": dir.path("trip.vsdx")}));
    let (direct, trip) = (cell_of(&vsdx_of(&dir, "direct.vsdx"), link, "TxtAngle"), cell_of(&vsdx_of(&dir, "trip.vsdx"), link, "TxtAngle"));
    let upright = "IF(FlipX=FlipY,1,-1)*(0 deg-Angle)";
    assert_eq!(
        direct.0.as_deref(),
        Some(upright),
        "the label of a level chord is upright, with no turn of that chord written as a number: {direct:?}"
    );
    assert_eq!(direct, trip, "the label's TxtAngle written before the .odg round trip and after it");
}
