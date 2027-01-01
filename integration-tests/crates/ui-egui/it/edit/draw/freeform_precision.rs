//! Freeform precision (File, Options, Advanced; `window.freeformPrecision`): its command, the tolerance it gives the Freeform tool, the stroke of a wavy line, and the Pencil, which does not go by it.

use diacraft_doc::{Document, Owner, Row, SectionKey};
use egui::{Modifiers, Pos2};
use serde_json::json;

use crate::edit::text::editing::{at, edit_window, hold, shape_ids};
use crate::support::{Rest, Window, button, move_to, run_command};

const WIDE: [f32; 2] = [1600.0, 900.0];

fn stroke_spots(w: &mut Window, spots: &[Pos2]) {
    for _ in 0..3 {
        move_to(w, spots[0]);
    }
    hold(w, Modifiers::NONE);
    button(w, spots[0], true);
    for spot in &spots[1..] {
        move_to(w, *spot);
    }
    if let Some(last) = spots.last() {
        button(w, *last, false);
    }
    w.rest();
}

fn stroke(w: &mut Window, points: &[(f64, f64)]) {
    let spots: Vec<_> = points.iter().map(|p| at(w, p.0, p.1)).collect();
    stroke_spots(w, &spots);
}

/// A level line with a ripple of 0.08 in every 0.8 in, growing out of the line and going back into it, so both ends are level.
fn ripple() -> Vec<(f64, f64)> {
    (0..=120_u32)
        .map(|i| {
            let along = f64::from(i) * 0.05;
            let size = ((along - 1.0).min(5.0 - along) / 0.8).clamp(0.0, 1.0);
            (2.0 + along, 4.0 + 0.08 * size * (along * std::f64::consts::TAU / 0.8).sin())
        })
        .collect()
}

fn inner_points(w: &mut Window, id: u32) -> usize {
    let answer = w.state_mut().execute("shape.vertices", &json!({"id": id})).unwrap();
    answer["sections"][0]["rows"][1]["points"].as_array().unwrap().len()
}

/// The rows of the first `Geometry` section of shape `id`.
fn geometry_rows(doc: &Document, id: u32) -> Vec<Row> {
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let sheet = &doc.shape(&at).unwrap().sheet;
    let section = sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    section.rows.iter().map(|row| (**row).clone()).collect()
}

/// The `NURBSTo` row of the first `Geometry` section of shape `id`.
fn nurbs_row(doc: &Document, id: u32) -> Row {
    geometry_rows(doc, id).into_iter().find(|row| row.row_type.as_deref() == Some("NURBSTo")).unwrap()
}

/// An arc from (3, 4) to (6, 4), 0.6 in high, that dips 2 screen points under its chord just after it begins: a tremble, which is within 3 points and not within 0.75.
fn trembling_arc(scale: f64) -> Vec<(f64, f64)> {
    // The circle through the two ends and the top has its centre at (4.5, 2.425) and a radius of 2.175.
    let mut points: Vec<(f64, f64)> = (0..=40_u32)
        .map(|i| {
            let x = 3.0 + f64::from(i) * 0.075;
            (x, 2.425 + (2.175_f64.powi(2) - (x - 4.5).powi(2)).sqrt())
        })
        .collect();
    points.insert(1, (3.06, 4.0 - 2.0 / scale));
    points
}

/// Round a circle of radius 0.7 in, stopping 10 screen points short of where it began: within 12 points of it and not within 3, and too far to close the path.
fn circle_left_open(scale: f64) -> Vec<(f64, f64)> {
    let radius = 0.7;
    let short = 2.0 * (10.0 / scale / (2.0 * radius)).asin();
    (0..=60_u32)
        .map(|i| {
            let angle = (std::f64::consts::TAU - short) * f64::from(i) / 60.0;
            (5.0 + radius * angle.cos(), 4.5 + radius * angle.sin())
        })
        .collect()
}

#[test]
fn the_freeform_precision_is_a_window_setting_from_0_to_10_with_5_at_first() {
    let mut w = edit_window(WIDE);
    assert_eq!(w.state().window_state()["freeformPrecision"], json!(5.0), "5 at first");
    let read = w.state_mut().execute("window.freeformPrecision", &json!({}));
    assert!(read.is_ok(), "with no parameter it only reads: {read:?}");
    assert_eq!(w.state().window_state()["freeformPrecision"], json!(5.0));
    run_command(&mut w, "window.freeformPrecision", json!({"precision": 8}));
    assert_eq!(w.state().window_state()["freeformPrecision"], json!(8.0));
    for value in [-1.0, 11.0] {
        let e = w.state_mut().execute("window.freeformPrecision", &json!({"precision": value})).unwrap_err();
        assert!(e.to_string().contains("0 to 10"), "{value}: {e}");
        assert_eq!(w.state().window_state()["freeformPrecision"], json!(8.0), "a refusal changes nothing");
    }
    let refused = w.state_mut().execute("window.freeformPrecision", &json!({"percent": 40})).unwrap_err();
    assert!(refused.to_string().contains("percent"), "no old name: {refused}");
    assert_eq!(w.state().window_state()["freeformPrecision"], json!(8.0));
    for (value, want) in [(0.0, 0.0), (10.0, 10.0)] {
        run_command(&mut w, "window.freeformPrecision", json!({"precision": value}));
        assert_eq!(w.state().window_state()["freeformPrecision"], json!(want), "precision {value}");
    }
}

#[test]
fn a_tighter_freeform_precision_keeps_at_least_as_many_points_of_the_same_wavy_stroke() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "tool.freeform", json!({}));
    let mut counts = Vec::new();
    for step in [0_u8, 5, 10] {
        let set = w.state_mut().execute("window.freeformPrecision", &json!({"precision": step}));
        assert!(set.is_ok(), "precision {step}: {set:?}");
        w.state_mut().select(&[]);
        w.rest();
        let before = shape_ids(&w).len();
        stroke(&mut w, &ripple());
        let ids = shape_ids(&w);
        assert_eq!(ids.len(), before + 1, "step {step} draws one shape");
        let id = *ids.last().expect("the new shape");
        counts.push(inner_points(&mut w, id));
    }
    assert!(counts[0] >= counts[1], "0 has at least as many points as 5: {counts:?}");
    assert!(counts[1] >= counts[2], "5 has at least as many points as 10: {counts:?}");
    assert!(counts[0] > counts[2], "the precision changes the curve: {counts:?}");
}

#[test]
fn at_precision_five_the_row_is_the_one_the_base_writes() {
    let mut w = edit_window(WIDE);
    let set = w.state_mut().execute("window.freeformPrecision", &json!({"precision": 5}));
    assert!(set.is_ok(), "window.freeformPrecision: {set:?}");
    run_command(&mut w, "tool.freeform", json!({}));
    let spots: Vec<_> = ripple().iter().map(|&(x, y)| at(&w, x, y)).collect();
    stroke_spots(&mut w, &spots);
    let id = *shape_ids(&w).last().expect("a shape");
    let inch = |v: f64| (v * 1.0e6).round() / 1.0e6;
    let points: Vec<(f64, f64)> = spots.iter().filter_map(|spot| w.state().page_point_at(*spot)).map(|(x, y)| (inch(x), inch(y))).collect();
    assert_eq!(points.len(), spots.len(), "the page points of the stroke");
    let (view, _area) = w.state().shown_view().expect("the page is drawn");
    let tolerance = (3.0 / view.scale()).clamp(0.002, 0.5);
    let mut base = diacraft_testkit::fixtures::landscape_session();
    let made = base.execute(
        "shape.draw",
        &json!({
            "page": 1,
            "tool": "freeform",
            "points": points.iter().map(|&(x, y)| json!([x, y])).collect::<Vec<_>>(),
            "tolerance": tolerance,
            "smoothing": 0.5,
        }),
    );
    assert!(made.is_ok(), "the base stroke draws: {made:?}");
    let made_id = u32::try_from(made.unwrap()["id"].as_u64().expect("the id")).expect("an id");
    let window_row = nurbs_row(w.state().session().document().unwrap(), id);
    let base_row = nurbs_row(base.document().unwrap(), made_id);
    assert_eq!(window_row, base_row, "precision 5 writes the row of the base, to the last bit");
}

/// The Pencil does not go by the slider. A stroke with a tremble and one that ends near where it began give the same rows at 0, 5 and 10.
#[test]
fn the_pencil_gives_the_same_rows_at_every_freeform_precision() {
    let strokes = [("an arc with a tremble", trembling_arc as fn(f64) -> Vec<(f64, f64)>), ("a circle left open", circle_left_open)];
    for (what, points) in strokes {
        let rows: Vec<Vec<Row>> = [0_u8, 5, 10]
            .into_iter()
            .map(|step| {
                let mut w = edit_window(WIDE);
                run_command(&mut w, "window.freeformPrecision", json!({"precision": step}));
                run_command(&mut w, "tool.pencil", json!({}));
                let (view, _area) = w.state().shown_view().expect("the page is drawn");
                stroke(&mut w, &points(view.scale()));
                let ids = shape_ids(&w);
                assert_eq!(ids.len(), 1, "{what} at {step}: one shape");
                geometry_rows(w.state().session().document().unwrap(), ids[0])
            })
            .collect();
        assert_eq!(rows[1].last().and_then(|row| row.row_type.as_deref()), Some("EllipticalArcTo"), "{what} is an arc: {:?}", rows[1]);
        assert_eq!(rows[0], rows[1], "{what}: at 0 as at 5");
        assert_eq!(rows[2], rows[1], "{what}: at 10 as at 5");
    }
}
