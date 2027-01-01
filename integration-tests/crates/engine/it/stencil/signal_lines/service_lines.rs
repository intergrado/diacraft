//! The service lines of the Pipes and Valves - Pipes 1 stencil draw the marks of their kind:
//! a solid line with one slash, three slashes or an L at five places, and five waves with gaps and no line.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, RawAttrs, Resolver, Row, Section, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::GeomRow;
use serde_json::json;

use crate::draw::shapes::edit::id_of;
use crate::run;
use crate::support::native_common::{Dir, opened};

use super::{blank, doc};

/// The eight service lines.
const EIGHT: [&str; 8] = [
    "pipes-1.signal-line",
    "pipes-1.pneumatic-line",
    "pipes-1.electric-line",
    "pipes-1.hydraulic-line",
    "pipes-1.capillary-line",
    "pipes-1.route-radiation",
    "pipes-1.internal-connection",
    "pipes-1.heated-or-cooled",
];

/// The identity of Signal line in 0.3.0 (series 916, number 13) and the one it has since (number 93).
const OLD_SIGNAL: &str = "{D1AC0394-0000-4000-8000-00000000000D}";
const NEW_SIGNAL: &str = "{D1AC0394-0000-4000-8000-00000000005D}";

/// How far from the point named a point may lie, in millimetres.
const NEAR_MM: f64 = 0.01;

fn drop(s: &mut Session, master: &str, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": y})))
}

fn shape_at(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id} on page 1"))
}

fn number(s: &Session, id: u32, cell: &str) -> f64 {
    let d = s.document().unwrap();
    let sheet = SheetRef::Shape(shape_at(s, id));
    let res = Resolver::new(d);
    Worked::new(d).number_at(&res, &sheet, &CellAddr::direct(cell)).unwrap_or(0.0)
}

fn geometry(s: &Session, id: u32) -> Vec<Vec<GeomRow>> {
    let d = s.document().unwrap();
    let sheet = SheetRef::Shape(shape_at(s, id));
    let res = Resolver::new(d);
    let worked = Worked::new(d);
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |cell: &str| worked.number_at(&res, &sheet, &CellAddr::in_section("Geometry", key.ix, cell)).unwrap_or(0.0) != 0.0;
        if flag("NoShow") {
            continue;
        }
        let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
        let (geom, _) = worked.geom_rows(&sheet, &key, &rows);
        out.push(geom);
    }
    out
}

fn line_segments(rows: &[GeomRow]) -> Vec<((f64, f64), (f64, f64))> {
    let mut pen = None;
    let mut out = Vec::new();
    for row in rows {
        match row {
            GeomRow::MoveTo { x, y } => pen = Some((*x, *y)),
            GeomRow::LineTo { x, y } => {
                if let Some(from) = pen {
                    out.push((from, (*x, *y)));
                }
                pen = Some((*x, *y));
            }
            other => panic!("a row that is not a straight piece: {other:?}"),
        }
    }
    out
}

fn near_mm(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() <= NEAR_MM, "{what}: {got:.3} mm, not {want:.2} mm");
}

fn point_mm(what: &str, got: (f64, f64), want: (f64, f64)) {
    near_mm(&format!("{what} x"), got.0 * 25.4, want.0);
    near_mm(&format!("{what} y"), got.1 * 25.4, want.1);
}

fn stroke_counts(rows: &[GeomRow]) -> (usize, usize) {
    let moves = rows.iter().filter(|row| matches!(row, GeomRow::MoveTo { .. })).count();
    let lines = rows.iter().filter(|row| matches!(row, GeomRow::LineTo { .. })).count();
    (moves, lines)
}

fn axis_sections(s: &Session, id: u32, what: &str) -> Vec<Vec<GeomRow>> {
    let sections = geometry(s, id);
    assert_eq!(sections.len(), 2, "{what}: a solid line and its marks, not {} sections: {sections:?}", sections.len());
    let line = line_segments(&sections[0]);
    assert_eq!(line.len(), 1, "{what}: the line is one straight piece from end to end, not {}: {line:?}", line.len());
    let (width, height) = (number(s, id, "Width"), number(s, id, "Height"));
    point_mm(&format!("{what}: the line starts"), line[0].0, (0.0, height * 12.7));
    point_mm(&format!("{what}: the line ends"), line[0].1, (width * 25.4, height * 12.7));
    assert_eq!(number(s, id, "LinePattern"), 1.0, "{what}: the shape's line is solid");
    sections
}

fn check_signal_line() {
    let mut s = blank();
    let id = drop(&mut s, "pipes-1.signal-line", 8.0);
    let sections = axis_sections(&s, id, "Signal line");
    let (width, height) = (number(&s, id, "Width") * 25.4, number(&s, id, "Height") * 25.4);
    near_mm("Signal line width", width, 20.0);
    near_mm("Signal line height", height, 1.43);
    let marks = line_segments(&sections[1]);
    let counts = stroke_counts(&sections[1]);
    assert_eq!(counts, (5, 5), "Signal line: five single slashes, not {counts:?}");
    assert_eq!(marks.len(), 5, "Signal line: five slashes, not {}", marks.len());
    point_mm("Signal line: the third slash starts at", marks[2].0, (9.93, 0.14));
    point_mm("Signal line: the third slash ends at", marks[2].1, (10.07, 1.29));
    for (at, (from, to)) in marks.iter().enumerate() {
        assert!(
            to.1 > from.1 && (to.0 - from.0).abs() < (to.1 - from.1).abs(),
            "Signal line: slash {at} runs across the line, not along it: {from:?} to {to:?}"
        );
    }
}

fn check_electric_line() {
    let mut s = blank();
    let id = drop(&mut s, "pipes-1.electric-line", 8.0);
    let sections = axis_sections(&s, id, "Electric line");
    let (width, height) = (number(&s, id, "Width") * 25.4, number(&s, id, "Height") * 25.4);
    near_mm("Electric line width", width, 20.0);
    near_mm("Electric line height", height, 1.05);
    let marks = line_segments(&sections[1]);
    let counts = stroke_counts(&sections[1]);
    assert_eq!(counts, (15, 15), "Electric line: three slashes at five places, not {counts:?}");
    assert_eq!(marks.len(), 15, "Electric line: fifteen slashes, not {}", marks.len());
    for place in 0..5 {
        for part in 0..3 {
            let at = place * 3 + part;
            let (from, to) = marks[at];
            let middle_x = (from.0 + to.0) * 0.5 * 25.4;
            let middle_y = (from.1 + to.1) * 0.5 * 25.4;
            let base = (0.1 + 0.2 * place as f64) * width;
            let want_x = base + (part as f64 - 1.0) * 0.25 * height;
            near_mm(&format!("Electric line: slash {at} middle x"), middle_x, want_x);
            near_mm(&format!("Electric line: slash {at} middle y"), middle_y, 0.5 * height);
            near_mm(&format!("Electric line: slash {at} height"), (to.1 - from.1) * 25.4, 0.8 * height);
            near_mm(&format!("Electric line: slash {at} width"), (to.0 - from.0) * 25.4, 0.1 * height);
        }
    }
}

fn check_hydraulic_line() {
    let mut s = blank();
    let id = drop(&mut s, "pipes-1.hydraulic-line", 8.0);
    let sections = axis_sections(&s, id, "Hydraulic line");
    let (width, height) = (number(&s, id, "Width") * 25.4, number(&s, id, "Height") * 25.4);
    near_mm("Hydraulic line width", width, 20.0);
    near_mm("Hydraulic line height", height, 1.33);
    let marks = line_segments(&sections[1]);
    let counts = stroke_counts(&sections[1]);
    assert_eq!(counts, (5, 10), "Hydraulic line: five bent strokes of two parts, not {counts:?}");
    assert_eq!(marks.len(), 10, "Hydraulic line: ten pieces, not {}", marks.len());
    let upright = marks[4];
    let foot = marks[5];
    point_mm("Hydraulic line: the third L starts at", upright.0, (9.68, 1.2));
    point_mm("Hydraulic line: the third L bends at", upright.1, (9.68, 0.13));
    point_mm("Hydraulic line: the third L ends at", foot.1, (10.32, 0.13));
    assert!(upright.1.1 < upright.0.1, "Hydraulic line: the L goes down: {upright:?}");
    assert!((foot.0.0 - upright.1.0).abs() < 1.0e-9 && foot.1.0 > foot.0.0, "Hydraulic line: the L's foot goes right: {foot:?}");
}

#[test]
fn signal_electric_and_hydraulic_lines_have_a_solid_line_beneath_their_marks() {
    check_signal_line();
    check_electric_line();
    check_hydraulic_line();
}

fn check_wave(rows: &[GeomRow], k: usize, width: f64, height: f64, what: &str) {
    let at = k * 3;
    let (
        Some(GeomRow::MoveTo { x: start_x, y: start_y }),
        Some(GeomRow::EllipticalArcTo { x: first_x, y: first_y, mid_x: first_mid_x, mid_y: first_mid_y, .. }),
        Some(GeomRow::EllipticalArcTo { x: end_x, y: end_y, mid_x: second_mid_x, mid_y: second_mid_y, .. }),
    ) = (rows.get(at), rows.get(at + 1), rows.get(at + 2))
    else {
        panic!("{what}: wave {} is a move and two half ellipses", k + 1);
    };
    let place = 0.2 * k as f64;
    near_mm(&format!("{what}: wave {} starts", k + 1), *start_x * 25.4, (0.03 + place) * width);
    near_mm(&format!("{what}: wave {} starts at the middle", k + 1), *start_y * 25.4, 0.5 * height);
    near_mm(&format!("{what}: wave {} first half ends at", k + 1), *first_x * 25.4, (0.10 + place) * width);
    near_mm(&format!("{what}: wave {} first half ends level", k + 1), *first_y * 25.4, 0.5 * height);
    near_mm(&format!("{what}: wave {} first half passes", k + 1), *first_mid_x * 25.4, (0.065 + place) * width);
    near_mm(&format!("{what}: wave {} first half reaches", k + 1), *first_mid_y * 25.4, 0.9 * height);
    near_mm(&format!("{what}: wave {} second half ends at", k + 1), *end_x * 25.4, (0.17 + place) * width);
    near_mm(&format!("{what}: wave {} second half ends level", k + 1), *end_y * 25.4, 0.5 * height);
    near_mm(&format!("{what}: wave {} second half passes", k + 1), *second_mid_x * 25.4, (0.135 + place) * width);
    near_mm(&format!("{what}: wave {} second half reaches", k + 1), *second_mid_y * 25.4, 0.1 * height);
}

fn check_radiation(s: &Session, id: u32, width: f64) {
    let what = format!("Route radiation {width} mm");
    let sections = geometry(s, id);
    assert_eq!(sections.len(), 1, "{what}: five waves and no line, not {} sections", sections.len());
    let rows = &sections[0];
    let moves = rows.iter().filter(|row| matches!(row, GeomRow::MoveTo { .. })).count();
    let arcs = rows.iter().filter(|row| matches!(row, GeomRow::EllipticalArcTo { .. })).count();
    let lines = rows.iter().filter(|row| matches!(row, GeomRow::LineTo { .. } | GeomRow::RelLineTo { .. })).count();
    assert_eq!((moves, arcs, lines), (5, 10, 0), "{what}: five waves of two half ellipses and no line: {rows:?}");
    let (w, h) = (number(s, id, "Width") * 25.4, number(s, id, "Height") * 25.4);
    near_mm(&format!("{what}: width"), w, width);
    near_mm(&format!("{what}: height"), h, 1.67);
    for k in 0..5 {
        check_wave(rows, k, w, h, &what);
    }
}

#[test]
fn route_radiation_draws_five_half_elliptical_waves_that_grow_with_the_line() {
    let mut s = blank();
    let id = drop(&mut s, "pipes-1.route-radiation", 8.0);
    check_radiation(&s, id, 20.0);
    run(&mut s, "shape.set_length", json!({"id": id, "length": 60.0 / 25.4}));
    check_radiation(&s, id, 60.0);
}

fn figure_key(s: &Session, id: u32) -> String {
    let (w, h) = (number(s, id, "Width"), number(s, id, "Height"));
    let mut key = String::new();
    for rows in geometry(s, id) {
        key.push('[');
        for row in rows {
            match row {
                GeomRow::MoveTo { x, y } => key.push_str(&format!("M{:.5},{:.5};", x / w, y / h)),
                GeomRow::LineTo { x, y } => key.push_str(&format!("L{:.5},{:.5};", x / w, y / h)),
                GeomRow::EllipticalArcTo { x, y, mid_x, mid_y, ratio, .. } => {
                    key.push_str(&format!("E{:.5},{:.5},{:.5},{:.5},{:.5};", x / w, y / h, mid_x / w, mid_y / h, ratio));
                }
                other => key.push_str(&format!("{other:?};")),
            }
        }
        key.push(']');
    }
    key
}

fn signal_slashes(s: &Session, id: u32, what: &str) -> Vec<((f64, f64), (f64, f64))> {
    let sections = geometry(s, id);
    assert_eq!(sections.len(), 2, "{what}: a solid line and its slashes, not {} sections", sections.len());
    let counts = stroke_counts(&sections[1]);
    assert_eq!(counts, (5, 5), "{what}: five single slashes, not {counts:?}");
    let marks = line_segments(&sections[1]);
    assert_eq!(marks.len(), 5, "{what}: five slashes, not {}", marks.len());
    marks
}

#[test]
fn the_eight_service_lines_draw_eight_figures_and_a_long_signal_keeps_its_slashes() {
    let keys: Vec<(&str, String)> = EIGHT
        .iter()
        .map(|master| {
            let mut s = blank();
            let id = drop(&mut s, master, 8.0);
            (*master, figure_key(&s, id))
        })
        .collect();
    for (at, (master, key)) in keys.iter().enumerate() {
        for (other, against) in keys.iter().skip(at + 1) {
            assert_ne!(key, against, "{master} and {other} draw alike: {key}");
        }
    }
    let mut s = blank();
    let id = drop(&mut s, "pipes-1.signal-line", 8.0);
    let short = signal_slashes(&s, id, "Signal line 20 mm");
    run(&mut s, "shape.set_length", json!({"id": id, "length": 60.0 / 25.4}));
    let long = signal_slashes(&s, id, "Signal line 60 mm");
    for at in 0..5 {
        let (short_from, short_to) = short[at];
        let (long_from, long_to) = long[at];
        let (short_width, short_height) = ((short_to.0 - short_from.0).abs() * 25.4, (short_to.1 - short_from.1).abs() * 25.4);
        let (long_width, long_height) = ((long_to.0 - long_from.0).abs() * 25.4, (long_to.1 - long_from.1).abs() * 25.4);
        near_mm(&format!("Signal line: slash {at} is as wide at 60 mm"), long_width, short_width);
        near_mm(&format!("Signal line: slash {at} is as tall at 60 mm"), long_height, short_height);
        assert!((long_height / long_width - short_height / short_width).abs() < 1.0e-9, "Signal line: slash {at} is as steep at 60 mm");
        if at > 0 {
            let short_gap = (short_from.0 - short[at - 1].0.0).abs() * 25.4;
            let long_gap = (long_from.0 - long[at - 1].0.0).abs() * 25.4;
            near_mm(&format!("Signal line: slashes at 20 mm are 4 mm apart ({at})"), short_gap, 4.0);
            near_mm(&format!("Signal line: slashes at 60 mm are 12 mm apart ({at})"), long_gap, 12.0);
        }
    }
}

fn old_section(ix: u32) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for (name, value) in [("NoFill", 1.0), ("NoLine", 0.0), ("NoShow", 0.0), ("NoSnap", 0.0), ("NoQuickDrag", 0.0)] {
        section.cells.put(name, Cell::number(value));
    }
    section
}

fn old_signal_sections() -> Vec<Section> {
    let (w, h) = (20.0 / 25.4, 1.43 / 25.4);
    let mut line = old_section(0);
    line.append_row(Row::indexed(1, Some("MoveTo"), vec![("X", Cell::inches(0.01 * w)), ("Y", Cell::inches(0.5 * h))]));
    line.append_row(Row::indexed(2, Some("LineTo"), vec![("X", Cell::inches(0.07 * w)), ("Y", Cell::inches(0.5 * h))]));
    let mut dashes = old_section(1);
    let mut ix = 1;
    for k in 0..9 {
        let left = (0.11 + 0.1 * f64::from(k)) * w;
        let right = left + 0.06 * w;
        dashes.append_row(Row::indexed(ix, Some("MoveTo"), vec![("X", Cell::inches(left)), ("Y", Cell::inches(0.5 * h))]));
        ix += 1;
        dashes.append_row(Row::indexed(ix, Some("LineTo"), vec![("X", Cell::inches(right)), ("Y", Cell::inches(0.5 * h))]));
        ix += 1;
    }
    vec![line, dashes]
}

fn make_old_signal_line(s: &mut Session, id: u32) {
    let master_id = {
        let d = s.document().unwrap();
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        d.shape(&at).unwrap().master.unwrap()
    };
    s.edit("test: a signal line of 0.3.0", |d| {
        let at = d.masters.iter().position(|master| master.id == master_id).unwrap();
        let master = Arc::make_mut(d.masters.get_mut(at).unwrap());
        let pairs: Vec<(String, String)> = master
            .raw
            .iter()
            .map(|(name, value)| (name.to_owned(), if name == "BaseID" { OLD_SIGNAL.to_owned() } else { value.to_owned() }))
            .collect();
        master.raw = RawAttrs::from_pairs(pairs);
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|section| section.name.as_str() != "Geometry");
        for section in old_signal_sections() {
            sheet.sections.push(Arc::new(section));
        }
        Ok(())
    })
    .unwrap();
}

fn horizontal_diagonal(s: &Session, id: u32) -> (usize, usize) {
    let segments: Vec<((f64, f64), (f64, f64))> = geometry(s, id).iter().flat_map(|rows| line_segments(rows)).collect();
    let horizontal = segments.iter().filter(|(from, to)| (from.1 - to.1).abs() < 1.0e-9).count();
    (horizontal, segments.len() - horizontal)
}

#[test]
fn an_old_signal_line_keeps_its_dashes_and_a_new_drop_brings_a_second_master_with_slashes() {
    let mut s = blank();
    let old = drop(&mut s, "pipes-1.signal-line", 8.0);
    make_old_signal_line(&mut s, old);
    let dir = Dir::new();
    let path = dir.path("old-signal.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut s = opened(&path);
    assert_eq!(horizontal_diagonal(&s, old), (10, 0), "the saved signal line draws its dashes");
    let new = drop(&mut s, "pipes-1.signal-line", 5.0);
    assert_eq!(doc(&s).masters.len(), 2, "a drop beside the old master brings a second master");
    let held: Vec<&str> = doc(&s).masters.iter().filter_map(|master| master.raw.get("BaseID")).collect();
    assert!(held.contains(&OLD_SIGNAL), "the old identity {OLD_SIGNAL} stays: {held:?}");
    assert!(held.contains(&NEW_SIGNAL), "the new master has the number 93: {held:?}");
    assert_eq!(horizontal_diagonal(&s, old), (10, 0), "the old master still draws its dashes");
    assert_eq!(horizontal_diagonal(&s, new), (1, 5), "the dropped signal line draws a solid line with five slashes");
}
