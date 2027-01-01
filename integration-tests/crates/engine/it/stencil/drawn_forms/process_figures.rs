//! The outlines, points and saved forms of eight process engineering symbols: the two equipment figures, the two heat exchangers and the four instruments.

use std::f64::consts::TAU;

use diacraft_doc::{CellAddr, Member, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point};
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::stencil::families::stencils2_support::assert_reads_back_as_made;
use crate::support::native_common::Dir;

const MASTERS: [&str; 8] = [
    "pe-equipment-general.briquetting-machine",
    "pe-equipment-general.electric-motor",
    "pe-heat-exchangers.extractor-hood",
    "pe-heat-exchangers.oil-burner",
    "pe-instruments.indicator-recorder",
    "pe-instruments.level-meters",
    "pe-instruments.pressure-gauges",
    "pe-instruments.thermometers",
];

const RECTANGLE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

const BRIQUETTING: [(f64, f64); 7] = [(0.5, 0.5), (1.0, 0.25), (0.0, 0.25), (0.5, 1.0), (0.5, 0.25), (0.25, 0.0), (0.75, 0.0)];
const MOTOR: [(f64, f64); 4] = [(1.25, 0.5), (0.0, 0.5), (0.5, 1.0), (0.5, 0.0)];
const HOOD: [(f64, f64); 5] = [(0.5, 0.5), (1.0, 0.5), (0.0, 0.5), (0.5, 1.0), (0.5, 0.0)];
const BURNER: [(f64, f64); 5] = [(0.5, 0.5), (1.0, 0.5), (0.0, 0.5), (0.5, 1.0), (0.5, 0.0)];
const INSTRUMENT: [(f64, f64); 5] = [(0.5, 0.0), (0.5, 1.0), (0.0, 0.5), (1.0, 0.5), (0.5, 0.5)];

/// How near a place must lie to a figure: a thousandth of the longer side of its box.
const NEAR: f64 = 0.001;

const MENU_STROKES: [MenuStroke; 4] = [
    // Alternative takes the funnel away and draws one upright line in its place.
    MenuStroke { master: "pe-equipment-general.briquetting-machine", goes: Some((0.375, 0.625)), comes: Some((0.5, 0.7)) },
    // Open draws the line along the lower side.
    MenuStroke { master: "pe-heat-exchangers.extractor-hood", goes: None, comes: Some((0.2, 0.0)) },
    // Without Pressure Taps takes both leads away.
    MenuStroke { master: "pe-instruments.venturi", goes: Some((-0.25, 0.875)), comes: None },
    MenuStroke { master: "pe-instruments.venturi", goes: Some((1.25, 0.875)), comes: None },
];

/// The corners of the two triangles of the briquetting machine.
const BRIQUETTING_CORNERS: [(f64, f64); 3] = [(0.25, 1.0), (0.75, 1.0), (0.5, 0.25)];

/// The ends of the lines beside the box of the electric motor.
const MOTOR_LINES: [(f64, f64); 11] =
    [(0.25, -0.2), (0.25, 1.2), (0.75, -0.2), (0.75, 1.2), (0.25, 0.0), (0.25, 1.0), (0.75, 0.0), (0.75, 1.0), (1.0, 0.5), (1.25, 0.5), (1.125, 0.5)];

/// The corners and the line ends of the extractor hood.
const HOOD_LINES: [(f64, f64); 14] = [
    (0.0, 0.0),
    (0.0, 0.5),
    (0.25, 1.0),
    (0.75, 1.0),
    (1.0, 0.5),
    (1.0, 0.0),
    (0.5, 1.0),
    (0.5, 1.5),
    (0.25, 0.0),
    (0.75, 0.0),
    (0.125, -0.5),
    (0.125, 0.25),
    (0.875, -0.5),
    (0.875, 0.25),
];

/// The corners and the line ends of the oil burner.
const BURNER_LINES: [(f64, f64); 8] = [(0.425, 1.0), (1.0, 1.0), (1.0, 0.5), (0.648, 0.5), (0.0, 0.4), (0.0, 0.0), (0.9, 0.0), (0.9, 0.4)];

/// Two points of the arc that the oil burner draws.
const BURNER_ARC: [(f64, f64); 2] = [(0.425, 0.1), (0.2, 0.55)];

/// The two ends of the recorder's arrow.
const RECORDER_ARROW: [(f64, f64); 2] = [(0.4, 0.3), (0.2, 0.8)];

/// The corners of the head of the recorder's arrow.
const ARROW_HEAD: [(f64, f64); 3] = [(0.2, 0.8), (0.227_330_4, 0.544_916_2), (0.318_431_8, 0.690_678_4)];

/// Points of the half circles of the thermometer.
const THERMOMETER_ARCS: [(f64, f64); 5] = [(0.1, 0.5), (0.3, 0.5), (0.5, 0.5), (0.2, 0.3), (0.4, 0.3)];

/// A menu item of a figure: the master, a place a stroke passes on the drop and none after the item is chosen (`goes`), and a place where it is the other way round (`comes`).
struct MenuStroke {
    master: &'static str,
    goes: Option<(f64, f64)>,
    comes: Option<(f64, f64)>,
}

fn drop_on(master: &str, units: &str) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// How far `place` lies from the lines of `pieces`, as a share of the longer side of a box of `w` by `h`.
fn apart(pieces: &[Piece], place: (f64, f64), (w, h): (f64, f64)) -> f64 {
    pieces.iter().map(|piece| apart_piece(piece, place, (w, h))).fold(f64::INFINITY, f64::min)
}

/// How far `place` lies from one shown piece, as a share of the longer side of a box of `w` by `h`.
fn apart_piece(piece: &Piece, place: (f64, f64), (w, h): (f64, f64)) -> f64 {
    let at = |p: Point| Point::new(p.x * w, p.y * h);
    let target = at(Point::new(place.0, place.1));
    let step = |pair: &[Point]| (pair[1].distance(pair[0]) < 0.05).then(|| Line::new(at(pair[0]), at(pair[1])));
    let segments = piece.points.windows(2).filter_map(step);
    let ends = piece.points.iter().map(|&p| at(p).distance(target));
    let near = segments.map(|line| line.nearest(target, 1e-9).distance_sq.sqrt()).chain(ends);
    near.fold(f64::INFINITY, f64::min) / w.max(h)
}

/// The places of the connection points of the dropped shape, as shares of its box.
fn places(d: &Dropped) -> Vec<(f64, f64)> {
    let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), d.id).unwrap();
    let sheet = SheetRef::Shape(at);
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Connection").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let number = |name: &str| worked.number_at(&res, &sheet, &CellAddr::in_row("Connection", key.ix, row.key.clone(), name));
            if let (Some(x), Some(y)) = (number("X"), number("Y")) {
                out.push((x / w, y / h));
            }
        }
    }
    out
}

fn expected_points(id: &str) -> &'static [(f64, f64)] {
    match id {
        "pe-equipment-general.briquetting-machine" => &BRIQUETTING,
        "pe-equipment-general.electric-motor" => &MOTOR,
        "pe-heat-exchangers.extractor-hood" => &HOOD,
        "pe-heat-exchangers.oil-burner" => &BURNER,
        "pe-instruments.indicator-recorder" | "pe-instruments.level-meters" | "pe-instruments.pressure-gauges" | "pe-instruments.thermometers" => {
            &INSTRUMENT
        }
        _ => &[],
    }
}

/// Whether point `index` of master `id` stands on its outline, as opposed to inside or off it.
fn stands_on_outline(id: &str, index: usize) -> bool {
    !matches!(
        (id, index),
        ("pe-equipment-general.briquetting-machine", 0)
            | ("pe-heat-exchangers.extractor-hood", 0)
            | ("pe-heat-exchangers.oil-burner", 0 | 2)
            | ("pe-instruments.indicator-recorder" | "pe-instruments.level-meters" | "pe-instruments.pressure-gauges", 4)
    )
}

fn check_place(wrong: &mut Vec<String>, pieces: &[Piece], place: (f64, f64), (w, h): (f64, f64), what: &str) {
    let off = apart(pieces, place, (w, h));
    if off > NEAR {
        wrong.push(format!("{what} at {place:?} is {off:.4} of the longer side from the drawing"));
    }
}

/// The places that the outline of master `id` goes through, by what they are.
fn stated_places(id: &str) -> Vec<(&'static [(f64, f64)], &'static str)> {
    match id {
        "pe-equipment-general.briquetting-machine" => vec![(&BRIQUETTING_CORNERS, "triangle corner")],
        "pe-equipment-general.electric-motor" => vec![(&RECTANGLE, "box corner"), (&MOTOR_LINES, "line end")],
        "pe-heat-exchangers.extractor-hood" => vec![(&HOOD_LINES, "corner or line end")],
        "pe-heat-exchangers.oil-burner" => vec![(&BURNER_LINES, "corner or line end"), (&BURNER_ARC, "lower arc point")],
        "pe-instruments.indicator-recorder" => vec![(&RECTANGLE, "box corner"), (&RECORDER_ARROW, "arrow end")],
        "pe-instruments.level-meters" | "pe-instruments.pressure-gauges" => vec![(&RECTANGLE, "box corner")],
        "pe-instruments.thermometers" => vec![(&RECTANGLE, "box corner"), (&THERMOMETER_ARCS, "half circle point")],
        _ => Vec::new(),
    }
}

/// The arrow of the recorder has a filled head in a member of its own.
fn check_arrow_head(wrong: &mut Vec<String>, id: &str, pieces: &[Piece], (w, h): (f64, f64)) {
    let Some(solid) = pieces.iter().find(|piece| piece.member == "Solid" && piece.filled && !piece.lined) else {
        wrong.push(format!("{id}: no filled arrow head member"));
        return;
    };
    for place in ARROW_HEAD {
        let off = apart_piece(solid, place, (w, h));
        if off > NEAR {
            wrong.push(format!("{id}: the filled arrow head at {place:?} is {off:.4} of the longer side off"));
        }
    }
}

fn check_outline(id: &str, pieces: &[Piece], (w, h): (f64, f64)) -> Vec<String> {
    let mut wrong = Vec::new();
    for (places, what) in stated_places(id) {
        for place in places {
            check_place(&mut wrong, pieces, *place, (w, h), &format!("{id} {what}"));
        }
    }
    match id {
        "pe-equipment-general.briquetting-machine" => {
            for (cx, cy) in [(0.25, 0.25), (0.75, 0.25)] {
                for step in 0..8 {
                    let angle = TAU * f64::from(step) / 8.0;
                    let place = (cx + 0.25 * angle.cos(), cy + 0.25 * angle.sin());
                    check_place(&mut wrong, pieces, place, (w, h), &format!("{id} circle point"));
                }
            }
        }
        "pe-heat-exchangers.oil-burner" if apart(pieces, (0.65, 0.55), (w, h)) <= NEAR => {
            wrong.push(format!("{id}: the upper right of the circle is drawn"));
        }
        "pe-instruments.indicator-recorder" => check_arrow_head(&mut wrong, id, pieces, (w, h)),
        "pe-instruments.thermometers" if apart(pieces, (0.2, 0.7), (w, h)) <= NEAR => {
            wrong.push(format!("{id}: a half circle hangs upward"));
        }
        _ => {}
    }
    wrong
}

#[test]
fn the_process_figures_have_the_corners_and_arcs_of_their_tables() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_on(master, units);
            let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
            let pieces = d.pieces();
            let found = check_outline(master, &pieces, (w, h));
            wrong.extend(found.into_iter().map(|said| format!("{units}: {said}")));
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_process_figures_hold_their_points_on_their_outline_inside_or_off_them() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_on(master, units);
            let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
            let pieces = d.pieces();
            let got = places(&d);
            let want = expected_points(master);
            if got.len() != want.len() {
                wrong.push(format!("{master} {units}: {} points, expected {}", got.len(), want.len()));
                continue;
            }
            for (at, (place, wanted)) in got.iter().zip(want).enumerate() {
                if (place.0 - wanted.0).abs() > 1e-3 || (place.1 - wanted.1).abs() > 1e-3 {
                    wrong.push(format!("{master} {units}: point {} is {place:?}, expected {wanted:?}", at + 1));
                    continue;
                }
                let off = apart(&pieces, *place, (w, h));
                let on = off <= NEAR;
                if on != stands_on_outline(master, at) {
                    wrong.push(format!("{master} {units}: point {} at {place:?} is {off:.4} of the longer side from the drawing", at + 1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_process_figures_drop_unflipped_and_unturned() {
    for master in MASTERS {
        for units in ["metric", "us"] {
            let d = drop_on(master, units);
            for cell in ["FlipX", "FlipY", "Angle"] {
                let found = d.number(None, cell);
                assert_eq!(found, 0.0, "{master} {units}: {cell} is {found}");
            }
        }
    }
}

fn begin_of(d: &Dropped, id: u32) -> (Point, bool) {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let number = |cell: String| worked.number_at(&res, &sheet, &CellAddr::direct(&cell)).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == id);
    (Point::new(number("BeginX".to_owned()), number("BeginY".to_owned())), glued)
}

#[test]
fn a_line_glued_to_each_point_of_a_process_figure_ends_there() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            let mut d = drop_on(master, units);
            let found = places(&d);
            let id = d.id;
            for (at, place) in found.iter().enumerate() {
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": id, "point": at }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                let want = d.to_page() * Point::new(place.0, place.1);
                let (got, glued) = begin_of(&d, line);
                if !glued || got.distance(want) >= 1e-4 {
                    wrong.push(format!("{master} {units}: point {} at {want:?}, the line begins at {got:?}, glued {glued}", at + 1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_process_figures_read_back_from_every_format() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let what = format!("{master} {units} {name}");
                let dir = Dir::new();
                let mut made = drop_on(master, units);
                let path = dir.path(name);
                if let Err(why) = made.s.execute("file.save_as", &json!({ "path": path })) {
                    wrong.push(format!("{what}: not saved: {why}"));
                    continue;
                }
                let mut read = Session::isolated();
                if let Err(why) = read.execute("file.open", &json!({ "path": path })) {
                    wrong.push(format!("{what}: not opened: {why}"));
                    continue;
                }
                let made_doc = made.s.document().unwrap();
                let read_doc = read.document().unwrap();
                if let Err(why) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    assert_reads_back_as_made(made_doc, read_doc, 0, &what);
                })) {
                    let said =
                        why.downcast_ref::<String>().cloned().or_else(|| why.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
                    wrong.push(said);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} files differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// The words of each member of the dropped group `d`, with the member's `PinX` and `PinY` as shares of the group's width and height.
fn member_words(d: &Dropped) -> Vec<(String, f64, f64)> {
    let doc = d.s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let top = doc.find_shape(Owner::Page(page), d.id).unwrap();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
    let mut renderer = crate::support::untimed::renderer();
    res.effective_members(&top)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|held| {
            let (Member::Local(at) | Member::Omitted(at)) = held;
            let text = renderer.shape_text_at(doc, page, &at)?;
            let words: String = text.runs.iter().map(|run| run.text.as_str()).collect();
            let sheet = SheetRef::Shape(at);
            let x = worked.number_at(&res, &sheet, &CellAddr::direct("PinX"))? / w;
            let y = worked.number_at(&res, &sheet, &CellAddr::direct("PinY"))? / h;
            Some((words, x, y))
        })
        .collect()
}

/// The text size of the group's member that holds `words`, in points.
fn member_size(d: &Dropped, words: &str) -> Option<f64> {
    let doc = d.s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let top = doc.find_shape(Owner::Page(page), d.id).unwrap();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut renderer = crate::support::untimed::renderer();
    let at = res.effective_members(&top).unwrap_or_default().into_iter().find_map(|held| {
        let (Member::Local(at) | Member::Omitted(at)) = held;
        let text = renderer.shape_text_at(doc, page, &at)?;
        let said: String = text.runs.iter().map(|run| run.text.as_str()).collect();
        (said == words).then_some(at)
    })?;
    let cell = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
    worked.number_at(&res, &SheetRef::Shape(at), &cell).map(|inches| inches * 72.0)
}

#[test]
fn the_instruments_and_the_motor_are_plain_rectangles_with_their_own_marks() {
    let mut wrong = Vec::new();
    for master in [
        "pe-equipment-general.electric-motor",
        "pe-instruments.indicator-recorder",
        "pe-instruments.level-meters",
        "pe-instruments.pressure-gauges",
        "pe-instruments.thermometers",
    ] {
        for units in ["metric", "us"] {
            let d = drop_on(master, units);
            let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
            let pieces = d.pieces();
            let rect = pieces.iter().find(|piece| piece.member.is_empty() && piece.lined && apart_piece(piece, (0.0, 0.0), (w, h)) <= NEAR);
            let Some(rect) = rect else {
                wrong.push(format!("{master} {units}: no rectangle around the box"));
                continue;
            };
            for corner in RECTANGLE {
                if apart_piece(rect, corner, (w, h)) > NEAR {
                    wrong.push(format!("{master} {units}: the box misses the corner {corner:?}"));
                }
            }
            if master != "pe-instruments.thermometers" && pieces.iter().any(|piece| piece.curved) {
                wrong.push(format!("{master} {units}: a curve is drawn in the plain rectangle"));
            }
            // No old bubble: a point inside a circle of half the width round the left quarter is clear of the figure.
            let old = (0.25 + 0.25 * std::f64::consts::FRAC_1_SQRT_2, 0.5 + 0.5 * std::f64::consts::FRAC_1_SQRT_2);
            if apart(&pieces, old, (w, h)) <= NEAR {
                wrong.push(format!("{master} {units}: the old bubble is still drawn at {old:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));

    for (master, letter) in [("pe-instruments.level-meters", "L"), ("pe-instruments.pressure-gauges", "P"), ("pe-instruments.thermometers", "T")] {
        for units in ["metric", "us"] {
            let d = drop_on(master, units);
            let members = member_words(&d);
            let words: Vec<&str> = members.iter().map(|(t, _, _)| t.as_str()).filter(|t| !t.is_empty()).collect();
            assert_eq!(words, [letter], "{master} {units}: the words of its members, without the 2");
            let (_, x, y) = members.iter().find(|(t, _, _)| t == letter).unwrap();
            assert!((x - 0.93).abs() < 1e-5 && (y - 0.23).abs() < 1e-5, "{master} {units}: the letter middle is at ({x}, {y})");
            assert!((member_size(&d, letter).unwrap() - 6.0).abs() < 0.01, "{master} {units}: the letter size");
        }
    }
}

#[test]
fn the_open_burner_and_hood_lines_have_no_fill_of_their_own() {
    for master in ["pe-heat-exchangers.oil-burner", "pe-heat-exchangers.extractor-hood"] {
        for units in ["metric", "us"] {
            let d = drop_on(master, units);
            let doc = d.s.document().unwrap();
            let (res, worked) = (Resolver::new(doc), Worked::new(doc));
            let page = doc.pages.get(0).unwrap().id;
            let top = doc.find_shape(Owner::Page(page), d.id).unwrap();
            let sheet = SheetRef::Shape(top);
            let sections = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
            assert!(!sections.is_empty(), "{master} {units}: has geometry");
            for key in sections {
                let set = |name: &str| worked.number_at(&res, &sheet, &CellAddr::in_section("Geometry", key.ix, name)) == Some(1.0);
                // A section that draws a line is an open line with no fill. The body of the burner's circle is a section that draws no line.
                assert!(set("NoFill") != set("NoLine"), "{master} {units}: section {:?} fills or draws a line, not both and not neither", key.ix);
            }
            let filled = d.pieces().iter().filter(|piece| piece.filled).count();
            assert_eq!(filled, usize::from(master == "pe-heat-exchangers.oil-burner"), "{master} {units}: only the burner's circle is filled");
        }
    }
}

#[test]
fn the_recorder_head_is_a_solid_triangle_of_one_arrow() {
    let d = drop_on("pe-instruments.indicator-recorder", "metric");
    let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
    let pieces = d.pieces();
    let solid = pieces.iter().find(|piece| piece.member == "Solid").expect("the solid arrow head member");
    assert!(solid.filled && !solid.lined, "a filled triangle and no line");
    assert!(solid.fill.ends_with("!LineColor"), "in the line's colour: {}", solid.fill);
    let corners = [(0.2, 0.8), (0.227_330_4, 0.544_916_2), (0.318_431_8, 0.690_678_4)];
    for corner in corners {
        assert!(apart_piece(solid, corner, (w, h)) <= NEAR, "the head corner {corner:?}");
    }
    let at = |p: (f64, f64)| Point::new(p.0 * w * 25.4, p.1 * h * 25.4);
    let (tip, left, right) = (at(corners[0]), at(corners[1]), at(corners[2]));
    let base = left.midpoint(right);
    assert!((left.distance(right) - 1.4).abs() < 0.01, "the head is 1.4 mm wide: {}", left.distance(right));
    assert!((tip.distance(base) - 1.4).abs() < 0.01, "the head is 1.4 mm long: {}", tip.distance(base));
}

#[test]
fn the_menu_item_of_a_process_figure_still_changes_it() {
    let mut wrong = Vec::new();
    for item in &MENU_STROKES {
        for units in ["metric", "us"] {
            let mut d = drop_on(item.master, units);
            let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
            let what = format!("{} {units}", item.master);
            let drawn = |d: &Dropped, place: (f64, f64)| apart(&d.pieces(), place, (w, h)) <= NEAR;
            if item.goes.is_some_and(|place| !drawn(&d, place)) || item.comes.is_some_and(|place| drawn(&d, place)) {
                wrong.push(format!("{what}: the drop is not as the item finds it (goes {:?}, comes {:?})", item.goes, item.comes));
                continue;
            }
            d.choose("Row_1");
            if item.goes.is_some_and(|place| drawn(&d, place)) || item.comes.is_some_and(|place| !drawn(&d, place)) {
                wrong.push(format!("{what}: the item leaves the figure as it was (goes {:?}, comes {:?})", item.goes, item.comes));
            }
        }
    }
    assert!(wrong.is_empty(), "{} menu items are wrong:\n{}", wrong.len(), wrong.join("\n"));
}
