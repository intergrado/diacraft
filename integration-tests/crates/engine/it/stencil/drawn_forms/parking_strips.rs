//! A parking strip is drawn from its stalls: its lines, base line or feet, arcs and connection points
//! follow the width, length, angle and radius of a stall and the box, and a longer strip holds more stalls, never wider ones.

use diacraft_engine::Session;
use serde_json::json;

use super::strip_read::{
    EDITIONS, MM, Pt, STRIPS, Stall, assert_strip, close_to, counted, depth, dropped, handle_share, lines, number, points, size, stall_of, words,
};
use crate::run;

/// Every master of the two stencils, in both units.
fn every_strip() -> Vec<(String, &'static str)> {
    let mut all = Vec::new();
    for edition in EDITIONS {
        for strip in STRIPS {
            for units in ["metric", "us"] {
                all.push((format!("{edition}.{strip}"), units));
            }
        }
    }
    all
}

/// The stalls, outer row and inner, that each strip holds as it is dropped.
fn dropped_stalls(master: &str, units: &str) -> (u32, u32) {
    let classic = master.contains("classic");
    match master.rsplit('.').next().unwrap() {
        "parking-strip-1" if !classic && units == "metric" => (2, 0),
        "parking-strip-1" | "parking-strip-2" => (3, 0),
        "radial-strip-1" if !classic && units == "metric" => (2, 0),
        "radial-strip-1" => (3, 0),
        _ if classic => (4, 3),
        _ if units == "us" => (4, 3),
        _ => (3, 3),
    }
}

#[test]
fn every_strip_draws_the_lines_arcs_and_points_of_its_stalls_as_it_is_dropped() {
    for (master, units) in every_strip() {
        let what = format!("{master} {units}");
        let (mut s, id) = dropped(&master, units);
        let stall = stall_of(units);
        assert_strip(&mut s, 0, &master, units, id, stall, &what);
        let (n, inner) = dropped_stalls(&master, units);
        if master.contains("parking-strip") {
            let rows = if master.ends_with('2') { 2.0 } else { 1.0 };
            assert_eq!(stall.fitting(rows, size(&s, 0, id).0), n, "{what}");
        } else {
            let rows = if master.ends_with('2') { 2 } else { 1 };
            let handle = (number(&s, 0, id, "Controls.Row_1") * MM, number(&s, 0, id, "Controls.Row_1.Y") * MM);
            assert_eq!(counted(stall, rows, handle), (n, inner), "{what}");
            let (share, (w, h)) = (handle_share(master.contains("classic"), rows, units), size(&s, 0, id));
            assert!(
                (handle.0 - share.0 * w).abs() <= close_to((w, h)) && (handle.1 - share.1 * h).abs() <= close_to((w, h)),
                "{what}: handle {handle:?}"
            );
        }
    }
}

/// Holds the lines of the metric strip `master` to `wanted`, millimetres, to a millimetre.
fn assert_millimetres(master: &str, wanted: &[(Pt, Pt)]) {
    let (s, id) = dropped(master, "metric");
    let got = lines(&s, 0, id);
    for line in wanted {
        let near = |a: Pt, b: Pt| (a.0 - b.0).abs() <= 1.5 && (a.1 - b.1).abs() <= 1.5;
        assert!(got.iter().any(|g| near(g.0, line.0) && near(g.1, line.1)), "{master}: {line:?} is not among {got:?}");
    }
}

#[test]
fn the_dropped_strips_have_the_ends_that_the_stalls_of_2500_by_5000_millimetres_give() {
    assert_millimetres(
        "parking-roads.parking-strip-1",
        &[((-311.0, 0.0), (1710.0, 5553.5)), ((2349.0, 0.0), (4371.0, 5553.5)), ((5010.0, 0.0), (7031.0, 5553.5)), ((-311.0, 0.0), (5010.0, 0.0))],
    );
    assert_millimetres(
        "parking-roads-classic.parking-strip-1",
        &[((0.0, 855.0), (1710.0, 5553.5)), ((2349.0, 0.0), (4371.0, 5553.5)), ((5010.0, 0.0), (7031.0, 5553.5)), ((2349.0, 0.0), (0.0, 855.0))],
    );
    assert_millimetres("parking-roads.parking-strip-2", &[((7981.0, 0.0), (11713.0, 10252.0)), ((1866.0, 5126.0), (9847.0, 5126.0))]);
    let (s, id) = dropped("parking-roads.radial-strip-1", "metric");
    let last = lines(&s, 0, id).iter().map(|l| l.1).fold((0.0, 0.0), |far: Pt, p| if p.0 > far.0 { p } else { far });
    assert!((last.0 - 5808.0).abs() <= 1.5 && (last.1 - 4515.0).abs() <= 1.5, "{last:?}");
    let (s, id) = dropped("parking-roads-classic.radial-strip-1", "metric");
    let last = lines(&s, 0, id).iter().map(|l| l.1).fold((0.0, 0.0), |far: Pt, p| if p.0 > far.0 { p } else { far });
    assert!((last.0 - 8662.0).abs() <= 1.5 && (last.1 - 3911.0).abs() <= 1.5, "{last:?}");
}

/// The number of stalls that the words of a strip say.
fn said(s: &mut Session, id: u32) -> u32 {
    let text = words(s, id);
    let after = text.split(", ").find(|part| part.contains("stall")).unwrap_or_default();
    after.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("no count of stalls in {text:?}"))
}

/// Sets the width of the strip `id` to `mm` millimetres.
fn pull(s: &mut Session, id: u32, mm: f64) {
    run(s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "Width", "formula": format!("{mm} mm") }));
}

#[test]
fn a_pulled_strip_grows_by_whole_stalls_and_its_words_and_points_go_with_them() {
    for edition in EDITIONS {
        for units in ["metric", "us"] {
            let stall = stall_of(units);
            let master = format!("{edition}.parking-strip-1");
            let (mut s, id) = dropped(&master, units);
            let start = size(&s, 0, id).0;
            let held = stall.fitting(1.0, start);
            pull(&mut s, id, start + stall.step());
            assert_eq!(said(&mut s, id), held + 1, "{master} {units}: a stall longer holds one stall more");
            let room_for_five = stall.lean() + 5.4 * stall.step();
            for wide in [start + stall.step(), start + stall.step() / 2.0, room_for_five, stall.lean() + 0.4 * stall.step()] {
                let what = format!("{master} {units} {wide:.0} mm wide");
                pull(&mut s, id, wide);
                assert_strip(&mut s, 0, &master, units, id, stall, &what);
                assert_eq!(said(&mut s, id), stall.fitting(1.0, wide), "{what}: the words");
            }
            pull(&mut s, id, room_for_five);
            assert_eq!(said(&mut s, id), 5, "{master} {units}: room for five");
            pull(&mut s, id, stall.lean() + 0.4 * stall.step());
            assert_eq!(said(&mut s, id), 0, "{master} {units}: less than one stall");
        }
    }
}

#[test]
fn a_strip_of_two_rows_grows_by_whole_stalls_and_holds_no_line_out_of_place_when_it_is_short() {
    for edition in EDITIONS {
        for units in ["metric", "us"] {
            let stall = stall_of(units);
            let master = format!("{edition}.parking-strip-2");
            let (mut s, id) = dropped(&master, units);
            for wide in [stall.drift(2.0) + 6.2 * stall.step(), stall.drift(2.0) + 0.5 * stall.step(), stall.drift(2.0) * 0.5] {
                let what = format!("{master} {units} {wide:.0} mm wide");
                pull(&mut s, id, wide);
                assert_strip(&mut s, 0, &master, units, id, stall, &what);
                assert_eq!(said(&mut s, id), stall.fitting(2.0, wide), "{what}: the words");
            }
        }
    }
}

#[test]
fn a_strip_that_is_pulled_past_the_largest_number_of_stalls_keeps_the_last_line_at_its_end() {
    let (mut s, id) = dropped("parking-roads.parking-strip-1", "metric");
    let stall = stall_of("metric");
    let wide = stall.lean() + 500.0 * stall.step() + 1.0;
    pull(&mut s, id, wide);
    assert_eq!(said(&mut s, id), 500, "the words say the true number");
    let last = lines(&s, 0, id).iter().map(|l| l.1.0).fold(0.0, f64::max);
    assert!((last - (stall.lean() + 500.0 * stall.step())).abs() <= close_to(size(&s, 0, id)), "the last line stands at the end: {last}");
}

/// The words that the list of the field Stall width has for `mm` millimetres: millimetres on a metric page, whole feet on a US one.
fn width_in_the_list(mm: f64) -> String {
    let feet = mm / MM / 12.0;
    if (feet - feet.round()).abs() < 1e-9 { format!("{feet:.0} ft") } else { format!("{mm} mm") }
}

/// The width and length of a stall set as the fields of the shape, with its angle, or in a radial strip the curve radius.
fn set_fields(s: &mut Session, id: u32, master: &str, stall: Stall) {
    let mut values =
        vec![json!({ "row": "SWidth", "value": width_in_the_list(stall.width) }), json!({ "row": "SLen", "value": format!("{} mm", stall.length) })];
    // A radial strip has a curve radius, and the others an angle, a list of whole degrees.
    values.push(if master.contains("radial") {
        json!({ "row": "Radius", "value": format!("{} mm", stall.radius) })
    } else {
        json!({ "row": "SAng", "value": format!("{} deg", stall.angle.to_degrees().round()) })
    });
    run(s, "shapedata.set", json!({ "id": id, "page": 1, "values": values }));
}

#[test]
fn a_field_of_a_strip_redraws_it_at_once_in_one_step_of_undo() {
    for (master, units) in every_strip() {
        let (mut s, id) = dropped(&master, units);
        let stall = stall_of(units);
        // The widest stall of the list.
        let width = if units == "us" { 120.0 * MM } else { 3000.0 };
        let changed = Stall { width, length: stall.length * 0.9, angle: 60.0_f64.to_radians(), radius: stall.radius * 1.5 };
        let before = (lines(&s, 0, id), points(&s, 0, id));
        set_fields(&mut s, id, &master, changed);
        let what = format!("{master} {units} with other fields");
        assert_strip(&mut s, 0, &master, units, id, changed, &what);
        let after = (lines(&s, 0, id), points(&s, 0, id));
        assert_ne!(before.0, after.0, "{what}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((lines(&s, 0, id), points(&s, 0, id)), before, "{what}: one undo gives the drop back");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!((lines(&s, 0, id), points(&s, 0, id)), after, "{what}: and one redo the change");
    }
}

#[test]
fn the_handle_of_a_radial_strip_gives_the_number_of_its_stalls() {
    for edition in EDITIONS {
        for units in ["metric", "us"] {
            for name in ["radial-strip-1", "radial-strip-2"] {
                let master = format!("{edition}.{name}");
                let rows = if name.ends_with('2') { 2 } else { 1 };
                let stall = stall_of(units);
                for stalls in [0_u32, 1, 5] {
                    let (mut s, id) = dropped(&master, units);
                    let angle = (f64::from(stalls) + 0.3) * stall.turn(stall.radius);
                    let reach = stall.radius * 0.99;
                    let place = (reach * angle.sin(), reach * angle.cos() - depth(stall, rows));
                    let dx = place.0 - number(&s, 0, id, "Controls.Row_1") * MM;
                    let dy = place.1 - number(&s, 0, id, "Controls.Row_1.Y") * MM;
                    run(&mut s, "shape.move_control", json!({ "id": id, "page": 1, "row": "Row_1", "dx": dx / MM, "dy": dy / MM }));
                    let what = format!("{master} {units} handle at {stalls} stalls");
                    assert_strip(&mut s, 0, &master, units, id, stall, &what);
                }
            }
        }
    }
}

#[test]
fn a_strip_of_a_right_angle_has_its_lines_upright_and_the_field_takes_no_angle_past_it() {
    for edition in EDITIONS {
        for units in ["metric", "us"] {
            for name in ["parking-strip-1", "parking-strip-2"] {
                let master = format!("{edition}.{name}");
                let what = format!("{master} {units}");
                let (mut s, id) = dropped(&master, units);
                run(&mut s, "shapedata.set", json!({ "id": id, "page": 1, "row": "SAng", "value": "90 deg" }));
                let right = Stall { angle: 90.0_f64.to_radians(), ..stall_of(units) };
                assert_strip(&mut s, 0, &master, units, id, right, &format!("{what} at 90 degrees"));
                let held = lines(&s, 0, id);
                let slanted = held.iter().filter(|line| (line.1.1 - line.0.1).abs() > 1.0 && (line.1.0 - line.0.0).abs() > 1.0).count();
                assert_eq!(slanted, 0, "{what}: every line stands upright or lies level: {held:?}");
                let refused = s.execute("shapedata.set", &json!({ "id": id, "page": 1, "row": "SAng", "value": "95 deg" }));
                assert!(refused.is_err(), "{what}: the list holds no angle past 90 degrees: {refused:?}");
                assert_eq!(lines(&s, 0, id), held, "{what}");
            }
        }
    }
}
