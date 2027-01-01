//! The figures of the process engineering masters that follow a choice: the compressor or turbine, the energy triangles of a pump or motor, the gauge's dial, and the two
//! masters of the dimensioning stencil whose menu turns a triangle solid.

use diacraft_doc::TextPart;
use serde_json::json;

use super::reading::{Dropped, Piece, close, drawn, drop_master};

const OUT_RIGHT: [(f64, f64); 3] = [(0.597, 0.325), (0.741, 0.5), (0.597, 0.675)];
const OUT_LEFT: [(f64, f64); 3] = [(0.403, 0.325), (0.259, 0.5), (0.403, 0.675)];
const IN_RIGHT: [(f64, f64); 3] = [(0.725, 0.325), (0.581, 0.5), (0.725, 0.675)];
const IN_LEFT: [(f64, f64); 3] = [(0.275, 0.325), (0.419, 0.5), (0.275, 0.675)];

const DATUM: [(f64, f64); 3] = [(0.172, 0.013), (0.828, 0.013), (0.5, 0.238)];

/// The filled triangles of the member of the solid marks, each as the places of its three corners.
fn solid(pieces: &[Piece]) -> Vec<&Piece> {
    pieces.iter().filter(|p| p.filled && p.member == "Solid").collect()
}

/// Whether the filled marks are exactly the triangles with `corners`.
#[track_caller]
fn marks_are(shape: &Dropped, corners: &[[(f64, f64); 3]], what: &str) {
    let pieces = shape.pieces();
    let marks = solid(&pieces);
    assert_eq!(marks.len(), corners.len(), "{what}: solid triangles");
    for wanted in corners {
        assert!(marks.iter().any(|m| m.passes_all(wanted)), "{what}: no solid triangle at {wanted:?}");
        assert!(marks.iter().all(|m| m.fill.ends_with("!LineColor")), "{what}: solid in the line's colour");
    }
}

#[test]
fn the_stubs_of_a_compressor_and_of_a_turbine_end_at_the_two_ports() {
    let mut machine = drop_master("pe-pumps.compressor-turbine");
    let stubs = |pieces: &[Piece], top: f64, lower: f64| drawn(pieces, &[(0.0, top), (0.0, 1.25)]) && drawn(pieces, &[(1.0, lower), (1.0, -0.25)]);
    assert!(stubs(&machine.pieces(), 1.0, 0.25), "the compressor's stubs start at its two corners and end at the ports");
    machine.choose("Row_1");
    assert!(stubs(&machine.pieces(), 0.75, 0.0), "so do the turbine's");
}

#[test]
fn a_pump_has_its_two_solid_triangles_out_at_the_ports_and_a_motor_has_them_in() {
    for master in ["me-fluid-power-equipment.pump-motor-1", "me-fluid-power-equipment.pump-motor-2"] {
        let mut machine = drop_master(master);
        marks_are(&machine, &[OUT_RIGHT, OUT_LEFT], "a pump");
        machine.choose("Row_3");
        marks_are(&machine, &[IN_RIGHT, IN_LEFT], "a motor");
        machine.choose("Row_4");
        marks_are(&machine, &[OUT_RIGHT, IN_LEFT], "a pump-motor");
        machine.choose("Row_2");
        machine.choose("Row_1");
        marks_are(&machine, &[], "a pneumatic pump");
        let pieces = machine.pieces();
        assert!(drawn(&pieces, &OUT_RIGHT) && drawn(&pieces, &OUT_LEFT), "{master}: its triangles are open");
        assert!(drawn(&pieces, &[(0.0, 0.5), (0.5, 0.5), (1.0, 0.5)]), "{master}: the line between the ports");
    }
}

#[test]
fn a_gauge_keeps_its_arrow_in_its_dial_and_a_differential_gauge_has_two_connections() {
    let mut gauge = drop_master("me-fluid-power-equipment.pressure-gauge");
    let dial =
        |pieces: &[Piece], radius: f64| pieces.iter().any(|p| p.member.is_empty() && p.passes_all(&[(0.375 - radius, 0.5), (0.375 + radius, 0.5)]));
    assert!(dial(&gauge.pieces(), 0.359), "the dial fills the box");
    marks_are(&gauge, &[[(0.222, 0.297), (0.285, 0.536), (0.401, 0.38)]], "the head of the arrow");
    assert!(drawn(&gauge.pieces(), &[(0.732, 0.5), (1.0, 0.5)]), "the stem to the right port");
    gauge.choose("Row_3");
    assert!(dial(&gauge.pieces(), 0.188), "a smaller dial");
    let pieces = gauge.pieces();
    assert!(drawn(&pieces, &[(0.563, 0.5), (1.0, 0.5)]) && drawn(&pieces, &[(0.375, 0.0), (0.375, 0.25)]), "the second connection below");
    marks_are(&gauge, &[[(0.296, 0.394), (0.329, 0.519), (0.39, 0.438)]], "the head in the small dial");
}

#[test]
fn a_datum_has_its_letter_in_the_square_and_a_solid_triangle_that_the_alternate_symbol_opens() {
    let mut datum = drop_master("me-gdt.datum-new");
    let (width, height) = (datum.number(None, "Width"), datum.number(None, "Height"));
    assert!(close(datum.number(None, "TxtPinY") / height, 0.75, 1e-6), "the letter stands in the middle of the square");
    assert!(close(datum.number(None, "TxtPinX") / width, 0.5, 1e-6));
    marks_are(&datum, &[DATUM], "on drop");
    datum.choose("Row_1");
    marks_are(&datum, &[], "the alternate symbol");
    assert!(drawn(&datum.pieces(), &DATUM), "the open triangle stays");
}

#[test]
fn a_runout_has_an_open_head_and_a_solid_one_as_its_alternate_symbol() {
    let mut runout = drop_master("me-gdt.circular-runout");
    let barbs = |pieces: &[Piece]| drawn(pieces, &[(0.694, 0.868), (0.972, 0.959), (0.826, 0.568)]);
    assert!(barbs(&runout.pieces()), "two open barbs");
    marks_are(&runout, &[], "on drop");
    runout.choose("Row_1");
    marks_are(&runout, &[[(0.694, 0.868), (0.972, 0.959), (0.826, 0.568)]], "the alternate symbol");
}

#[test]
fn a_datum_target_holds_its_size_above_its_letter_and_is_found_by_its_name_of_target() {
    let mut target = drop_master("me-gdt.datum-symbol");
    let doc = target.s.document().unwrap();
    let text = doc.page(1).unwrap().shapes.get(0).unwrap().text.clone().expect("the target has words");
    let words: String = text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect();
    assert_eq!(words, "Ø1\nA1");
    let found = target.command("stencil.search", json!({ "text": "datum target" })).to_string();
    assert!(found.contains("me-gdt.datum-symbol"), "{found}");
}

#[test]
fn a_junction_dot_and_the_disc_of_a_globe_valve_are_solid() {
    let dot = drop_master("me-fluid-power-valve-assembly.junction-dot").pieces();
    assert!(dot.iter().any(|p| p.filled && p.member.is_empty() && p.fill == "LineColor"), "the dot is solid in the line's colour, and one shape");
    for master in ["valves-1.globe-valves", "pe-valves-fittings.butt-weld"] {
        let pieces = drop_master(master).pieces();
        assert!(
            pieces.iter().any(|p| p.filled && p.member.starts_with("Drawing ") && p.fill == "LineColor"),
            "{master}: a disc in the line's colour"
        );
    }
}
