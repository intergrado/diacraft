//! A shape held at a guide point (`docs/commands/page.md`): its two alignment cells are the point's own `PinX` and `PinY`, and its pins name those cells first. Lengths are paper
//! inches.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use super::line_ends::{drawing, formula, guides_only, id_of, near, near_p, rows, undo, value};
use super::point_ends::{move_point, point};
use crate::support::odg_build::Dir;
use crate::{check_session, run};

const ALIGN: [&str; 6] = ["AlignLeft", "AlignCenter", "AlignRight", "AlignBottom", "AlignMiddle", "AlignTop"];

fn pin(s: &Session, id: u32) -> (f64, f64) {
    (value(s, id, "PinX"), value(s, id, "PinY"))
}

/// A guide point at (3, 6) and a rectangle 2 wide and 1 high whose pin was let go at `to`, with the snap. → (session, guide point, rectangle).
fn let_go_at(to: (f64, f64)) -> (Session, u32, u32) {
    let mut s = guides_only();
    let g = point(&mut s, (3.0, 6.0));
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[7.0, 1.0], [9.0, 2.0]]})));
    run(&mut s, "shape.move", json!({"ids": [id], "dx": to.0 - 8.0, "dy": to.1 - 1.5, "snap": true}));
    (s, g, id)
}

/// The alignment cells of shape `id` that name guide `g`, with their formulas; the others are markers.
fn glued(s: &Session, id: u32, g: u32) -> Vec<(&'static str, String)> {
    let cells = ALIGN.into_iter().filter_map(|name| Some((name, formula(s, id, name)?)));
    let (named, others): (Vec<_>, Vec<_>) = cells.partition(|(_, f)| f.contains(&format!("Sheet.{g}!")));
    assert!(others.iter().all(|(_, f)| f == "_MARKER(1)"), "{others:?}");
    named
}

#[test]
fn a_corner_on_a_guide_point_is_held_by_the_pins_of_the_point() {
    let (mut s, g, id) = let_go_at((4.02, 5.49));
    assert!(near_p(pin(&s, id), (4.0, 5.5)), "{:?}", pin(&s, id));
    assert_eq!(glued(&s, id, g), vec![("AlignLeft", format!("Sheet.{g}!PinX")), ("AlignTop", format!("Sheet.{g}!PinY"))]);
    assert_eq!((value(&s, id, "AlignLeft"), value(&s, id, "AlignTop")), (3.0, 6.0));
    assert_eq!(formula(&s, id, "PinX").as_deref(), Some("AlignLeft+LocPinX"));
    assert_eq!(formula(&s, id, "PinY").as_deref(), Some("AlignTop-Height+LocPinY"));
    let row = |cell: &str, part: u32, to: (&str, u32)| (cell.to_owned(), part, g, to.0.to_owned(), to.1);
    assert_eq!(rows(&s, id), [row("AlignLeft", 1, ("PinX", 1)), row("AlignTop", 6, ("PinY", 2))]);
    // It goes along both ways, and a wider one keeps the corner on the point.
    let held = drawing(&s);
    move_point(&mut s, g, (4.0, 7.0));
    assert!(near_p(pin(&s, id), (5.0, 6.5)), "{:?}", pin(&s, id));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Width", "formula": "4 in"}));
    assert!(near(value(&s, id, "PinX") - value(&s, id, "LocPinX"), 4.0), "the left side stays: {:?}", pin(&s, id));
    assert_eq!(check_session(&s), Ok(()));
    undo(&mut s);
    undo(&mut s);
    assert_eq!(drawing(&s), held);
}

#[test]
fn every_part_of_a_shape_on_a_guide_point_has_its_pins() {
    for (to, cells, pins) in [
        ((3.0, 6.0), ["AlignCenter", "AlignMiddle"], ["AlignCenter-Width/2+LocPinX", "AlignMiddle-Height/2+LocPinY"]),
        ((2.0, 6.5), ["AlignRight", "AlignBottom"], ["AlignRight-Width+LocPinX", "AlignBottom+LocPinY"]),
    ] {
        let (mut s, g, id) = let_go_at((to.0 + 0.02, to.1 - 0.02));
        assert!(near_p(pin(&s, id), to), "{cells:?}: {:?}", pin(&s, id));
        assert_eq!(glued(&s, id, g), vec![(cells[0], format!("Sheet.{g}!PinX")), (cells[1], format!("Sheet.{g}!PinY"))]);
        assert_eq!(["PinX", "PinY"].map(|name| formula(&s, id, name)), pins.map(|f| Some(f.to_owned())));
        move_point(&mut s, g, (4.0, 5.0));
        assert!(near_p(pin(&s, id), (to.0 + 1.0, to.1 - 1.0)), "{cells:?}: {:?}", pin(&s, id));
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// Moved with its point it stays held as it was. Moved off it, and when the point goes, it is let go of where it stands, with plain numbers in its alignment cells.
#[test]
fn a_shape_goes_with_its_guide_point_and_is_let_go_of_off_it() {
    let (mut s, g, id) = let_go_at((4.02, 5.49));
    let cells = |s: &Session| ["AlignLeft", "AlignTop", "PinX", "PinY"].map(|name| formula(s, id, name));
    let as_held = cells(&s);
    run(&mut s, "guide.move", json!({"page": 1, "ids": [g], "shapes": [id], "dx": 1.0, "dy": -0.5}));
    assert!(near_p(pin(&s, id), (5.0, 5.0)) && cells(&s) == as_held && rows(&s, id).len() == 2, "{:?} {:?}", pin(&s, id), cells(&s));
    for (command, params, stands) in
        [("shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}), (5.5, 5.0)), ("guide.delete", json!({"id": g}), (5.0, 5.0))]
    {
        run(&mut s, command, params);
        assert!(near_p(pin(&s, id), stands) && rows(&s, id).is_empty(), "{command}: {:?}", pin(&s, id));
        assert!(glued(&s, id, g).is_empty(), "{command}");
        assert_eq!(check_session(&s), Ok(()), "{command}");
        undo(&mut s);
    }
}

#[test]
fn every_format_keeps_a_shape_at_a_guide_point() {
    for extension in ["vsdx", "diacraft", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("corner.{extension}"));
        let (mut s, g, id) = let_go_at((4.02, 5.49));
        let was = glued(&s, id, g);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert_eq!((glued(&t, id, g), rows(&t, id).len()), (was, 2), "{extension}");
        move_point(&mut t, g, (4.0, 7.0));
        let at = pin(&t, id);
        assert!((at.0 - 5.0).abs() < 1.0e-3 && (at.1 - 6.5).abs() < 1.0e-3, "{extension}: {at:?}");
        assert_eq!(check_session(&t), Ok(()), "{extension}");
    }
}

/// A file whose shape at a guide point has the crossing of two lines through the point in its cells, and rows to the point's `Angle` with part 4, is read as held: the shape goes with the point,
/// alone and selected with it, and let go on the point again it has the pins of the point and the rows to them.
#[test]
fn a_file_s_shape_with_the_rows_of_a_line_guide_is_held_at_its_point() {
    let marker = |n: &str| format!(r#"<Cell N="{n}" V="1" F="_MARKER(1)"/>"#);
    let call = |f: &str| format!("{f}(Sheet.7!PinX,Sheet.7!PinY,Sheet.7!Angle+90 deg,Sheet.7!PinX,Sheet.7!PinY,Sheet.7!Angle)");
    let cells = format!(
        r#"<Cell N="PinX" V="4" F="LocPinX+AlignLeft"/><Cell N="PinY" V="5.5" F="LocPinY+AlignTop-Height"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="AlignLeft" V="3" F="{}"/><Cell N="AlignTop" V="6" F="{}"/>{}{}{}{}"#,
        call("INTERSECTX"),
        call("INTERSECTY"),
        marker("AlignCenter"),
        marker("AlignRight"),
        marker("AlignMiddle"),
        marker("AlignBottom")
    );
    let point_cells = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="6"/><Cell N="Width" V="0"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="Angle" V="0"/>"#;
    let shapes = format!("{}{}", shape_with(7, r#" Type="Guide""#, point_cells), shape_with(1, "", &cells));
    let row =
        |cell: &str, part: u32| format!(r#"<Connect FromSheet="1" FromCell="{cell}" FromPart="{part}" ToSheet="7" ToCell="Angle" ToPart="4"/>"#);
    let connects = format!("{}{}", row("AlignLeft", 1), row("AlignTop", 6));
    let dir = Dir::new();
    let path = dir.path("file.vsdx");
    let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    std::fs::write(&path, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(&shapes).connects(&connects)).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "snap.set", json!({"glue": true, "glue_guides": true, "grid": false, "ruler": false, "dynamic_grid": false}));
    let parts = |s: &Session| rows(s, 1).iter().map(|row| (row.3.clone(), row.4)).collect::<Vec<_>>();
    move_point(&mut s, 7, (4.0, 5.0));
    assert!(near_p(pin(&s, 1), (5.0, 4.5)), "{:?}", pin(&s, 1));
    run(&mut s, "guide.move", json!({"page": 1, "ids": [7], "shapes": [1], "dx": 1.0, "dy": 1.0}));
    assert!(near_p(pin(&s, 1), (6.0, 5.5)), "{:?}", pin(&s, 1));
    assert_eq!(parts(&s), [("Angle".to_owned(), 4), ("Angle".to_owned(), 4)], "its rows are left as they are");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 1.0, "dy": 0.0}));
    assert!(rows(&s, 1).is_empty(), "moved off the point it is let go of");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": -0.98, "dy": 0.01, "snap": true}));
    assert!(near_p(pin(&s, 1), (6.0, 5.5)), "{:?}", pin(&s, 1));
    assert_eq!(parts(&s), [("PinX".to_owned(), 1), ("PinY".to_owned(), 2)]);
    assert_eq!(check_session(&s), Ok(()));
}
