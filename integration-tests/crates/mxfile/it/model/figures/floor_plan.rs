//! The walls, doors and stairs of draw.io's floor plans: their rows as places of the box, at more than
//! one size and `wallThickness`, turned and flipped, the notes they are counted in, and what a hostile style or a long stair gives.

use diacraft_doc::{Section, Shape, ShapeType};
use diacraft_mxfile::library::Figure;
use proptest::prelude::*;

use crate::model::mapping_vectors::shapes_model::{S, model, only, read_cells, read_xml, vtx, warning};
use crate::model::text_vectors::oracle;

const NINE: [&str; 9] = ["wall", "window", "room", "wallCorner", "wallU", "doorLeft", "doorRight", "doorDouble", "stairs"];

/// Styles of the nine, with what turns them and their measure.
const STYLES: [&str; 14] = [
    "wall",
    "wall;wallThickness=33.3",
    "window",
    "room",
    "room;wallThickness=300",
    "wallCorner",
    "wallCorner;wallThickness=77.7",
    "wallU",
    "wallU;wallThickness=70",
    "doorLeft",
    "doorRight",
    "doorDouble",
    "stairs",
    "stairs;wallThickness=4",
];

/// A row of a section as its letter and its place in px from the box's top left, y down: `M` a move, `L` a line, `V` the point an arc runs through and `A` its end.
type Place = (char, f64, f64);

/// A section: whether it is filled, and its places.
type Drawn = (bool, Vec<Place>);

/// The style of the shape `name`, with the keys `more` after it.
fn styled(name: &str, more: &str) -> String {
    format!("shape=mxgraph.floorplan.{name};fillColor=strokeColor;html=1;{more}")
}

/// The only shape of a page with a cell of `style`, `w` by `h` px.
fn shape_of(style: &str, w: f64, h: f64) -> std::sync::Arc<Shape> {
    only(&read_cells(&vtx("2", "1", style, 100.0, 100.0, w, h)))
}

/// What each section of `shape` draws, in px of its box.
fn drawn(shape: &Shape) -> Vec<Drawn> {
    let high = S(shape).n("Height");
    S(shape)
        .geo()
        .iter()
        .map(|g| {
            let mut out = Vec::new();
            for row in g.rows() {
                let px = |x: &str, y: &str| (row.cells[x] * 100.0, (high - row.cells[y]) * 100.0);
                match row.kind.as_str() {
                    "EllipticalArcTo" => {
                        let (via, end) = (px("A", "B"), px("X", "Y"));
                        assert_eq!((row.cells["C"], row.cells["D"]), (0.0, 1.0), "a quarter of a circle");
                        out.push(('V', via.0, via.1));
                        out.push(('A', end.0, end.1));
                    }
                    kind => {
                        let at = px("X", "Y");
                        out.push((if kind == "MoveTo" { 'M' } else { 'L' }, at.0, at.1));
                    }
                }
            }
            (!g.flag("NoFill"), out)
        })
        .collect()
}

/// A filled and stroked section: a closed outline through `points`, ending on its first.
fn closed(points: &[(f64, f64)]) -> Drawn {
    let all = points.iter().chain(points.first());
    (true, all.enumerate().map(|(i, &(x, y))| (if i == 0 { 'M' } else { 'L' }, x, y)).collect())
}

/// The box from (`x0`, `y0`) to (`x1`, `y1`).
fn boxed(x0: f64, y0: f64, x1: f64, y1: f64) -> Drawn {
    closed(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// An open path with no fill: each of `strokes` moves to its first point and lines to the others.
fn open(strokes: &[&[(f64, f64)]]) -> Drawn {
    let places = strokes.iter().flat_map(|stroke| stroke.iter().enumerate().map(|(i, &(x, y))| (if i == 0 { 'M' } else { 'L' }, x, y)));
    (false, places.collect())
}

/// The stroke of a door: from `from` along a quarter of a circle through `via` to `to`, and a line to `back`.
fn swing(from: (f64, f64), via: (f64, f64), to: (f64, f64), back: (f64, f64)) -> Drawn {
    (false, vec![('M', from.0, from.1), ('V', via.0, via.1), ('A', to.0, to.1), ('L', back.0, back.1)])
}

/// Holds each section of the shape of `style`, `w` by `h` px, to `want`, each place within 0.01 px.
#[track_caller]
fn check(style: &str, (w, h): (f64, f64), want: &[Drawn]) {
    holds(&drawn(&shape_of(style, w, h)), want, &format!("{style} {w}x{h}"));
}

/// Holds each section of `got` to `want`, each place within 0.01 px.
#[track_caller]
fn holds(got: &[Drawn], want: &[Drawn], of: &str) {
    let what = format!("{of}: {got:?}");
    assert_eq!(got.len(), want.len(), "sections: {what}");
    for ((filled, places), (want_filled, want_places)) in got.iter().zip(want) {
        assert_eq!(filled, want_filled, "filled: {what}");
        assert_eq!(places.len(), want_places.len(), "rows: {what}");
        for (p, q) in places.iter().zip(want_places) {
            assert!(p.0 == q.0 && (p.1 - q.1).abs() < 0.01 && (p.2 - q.2).abs() < 0.01, "{p:?} is not {q:?}: {what}");
        }
    }
}

#[test]
fn v154_the_nine_are_drawn_as_the_walls_doors_and_stairs_of_a_floor_plan() {
    check(&styled("wall", ""), (200.0, 10.0), &[boxed(0.0, 0.0, 200.0, 10.0)]);
    check(&styled("window", "wallThickness=4;"), (60.0, 10.0), &[boxed(0.0, 3.0, 60.0, 7.0), open(&[&[(0.0, 5.0), (60.0, 5.0)]])]);
    check(&styled("room", ""), (300.0, 200.0), &[boxed(0.0, 0.0, 300.0, 200.0), boxed(10.0, 10.0, 290.0, 190.0)]);
    let corner = closed(&[(0.0, 0.0), (100.0, 0.0), (100.0, 10.0), (10.0, 10.0), (10.0, 80.0), (0.0, 80.0)]);
    check(&styled("wallCorner", ""), (100.0, 80.0), &[corner]);
    let u = closed(&[(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (90.0, 80.0), (90.0, 10.0), (10.0, 10.0), (10.0, 80.0), (0.0, 80.0)]);
    check(&styled("wallU", ""), (100.0, 80.0), &[u]);
    check(&styled("doorLeft", ""), (80.0, 85.0), &[boxed(0.0, 0.0, 80.0, 5.0), swing((80.0, 5.0), (56.57, 61.57), (0.0, 85.0), (0.0, 5.0))]);
    check(&styled("doorRight", ""), (80.0, 40.0), &[boxed(0.0, 0.0, 80.0, 5.0), swing((0.0, 5.0), (23.43, 61.57), (80.0, 85.0), (80.0, 5.0))]);
    check(
        &styled("doorDouble", ""),
        (160.0, 85.0),
        &[
            boxed(0.0, 0.0, 160.0, 5.0),
            open(&[&[(80.0, 0.0), (80.0, 5.0)]]),
            swing((80.0, 5.0), (56.57, 61.57), (0.0, 85.0), (0.0, 5.0)),
            swing((80.0, 5.0), (103.43, 61.57), (160.0, 85.0), (160.0, 5.0)),
        ],
    );
    check(
        &styled("stairs", ""),
        (110.0, 50.0),
        &[
            boxed(0.0, 0.0, 110.0, 50.0),
            open(&[&[(25.0, 0.0), (25.0, 50.0)], &[(50.0, 0.0), (50.0, 50.0)], &[(75.0, 0.0), (75.0, 50.0)], &[(100.0, 0.0), (100.0, 50.0)]]),
            open(&[&[(0.0, 25.0), (110.0, 25.0)]]),
            open(&[&[(85.0, 0.0), (110.0, 25.0), (85.0, 50.0)]]),
        ],
    );
}

#[test]
fn m_geo_r11_the_nine_at_another_size_keep_their_px_and_follow_their_box() {
    check(&styled("wall", ""), (400.0, 20.0), &[boxed(0.0, 5.0, 400.0, 15.0)]);
    check(&styled("window", ""), (120.0, 30.0), &[boxed(0.0, 10.0, 120.0, 20.0), open(&[&[(0.0, 15.0), (120.0, 15.0)]])]);
    check(&styled("room", ""), (100.0, 60.0), &[boxed(0.0, 0.0, 100.0, 60.0), boxed(10.0, 10.0, 90.0, 50.0)]);
    let corner = closed(&[(0.0, 0.0), (40.0, 0.0), (40.0, 10.0), (10.0, 10.0), (10.0, 30.0), (0.0, 30.0)]);
    check(&styled("wallCorner", ""), (40.0, 30.0), &[corner]);
    let u = closed(&[(0.0, 0.0), (200.0, 0.0), (200.0, 60.0), (190.0, 60.0), (190.0, 10.0), (10.0, 10.0), (10.0, 60.0), (0.0, 60.0)]);
    check(&styled("wallU", ""), (200.0, 60.0), &[u]);
    check(&styled("doorLeft", ""), (40.0, 45.0), &[boxed(0.0, 0.0, 40.0, 5.0), swing((40.0, 5.0), (28.28, 33.28), (0.0, 45.0), (0.0, 5.0))]);
    check(&styled("doorRight", ""), (100.0, 5.0), &[boxed(0.0, 0.0, 100.0, 5.0), swing((0.0, 5.0), (29.29, 75.71), (100.0, 105.0), (100.0, 5.0))]);
    check(
        &styled("doorDouble", ""),
        (100.0, 55.0),
        &[
            boxed(0.0, 0.0, 100.0, 5.0),
            open(&[&[(50.0, 0.0), (50.0, 5.0)]]),
            swing((50.0, 5.0), (35.36, 40.36), (0.0, 55.0), (0.0, 5.0)),
            swing((50.0, 5.0), (64.64, 40.36), (100.0, 55.0), (100.0, 5.0)),
        ],
    );
    check(
        &styled("stairs", ""),
        (60.0, 30.0),
        &[
            boxed(0.0, 0.0, 60.0, 30.0),
            open(&[&[(25.0, 0.0), (25.0, 30.0)], &[(50.0, 0.0), (50.0, 30.0)]]),
            open(&[&[(0.0, 15.0), (60.0, 15.0)]]),
            open(&[&[(35.0, 0.0), (60.0, 15.0), (35.0, 30.0)]]),
        ],
    );
}

#[test]
fn v154_a_wall_thickness_is_read_in_px_and_held_to_the_box_where_it_would_leave_it() {
    let wall = |key: &str, y0: f64, y1: f64| check(&styled("wall", key), (200.0, 10.0), &[boxed(0.0, y0, 200.0, y1)]);
    wall("wallThickness=4;", 3.0, 7.0);
    wall("wallThickness=30;", -10.0, 20.0);
    wall("wallThickness=0;", 5.0, 5.0);
    wall("wallThickness=-7;", 5.0, 5.0);
    wall("wallThickness=thick;", 0.0, 10.0);
    wall("wallThickness=;", 0.0, 10.0);
    check(&styled("window", "wallThickness=30;"), (60.0, 10.0), &[boxed(0.0, -10.0, 60.0, 20.0), open(&[&[(0.0, 5.0), (60.0, 5.0)]])]);
    for (key, t) in [("wallThickness=4;", 4.0), ("wallThickness=10;", 10.0), ("wallThickness=0;", 0.0), ("wallThickness=x;", 10.0)] {
        check(&styled("room", key), (100.0, 60.0), &[boxed(0.0, 0.0, 100.0, 60.0), boxed(t, t, 100.0 - t, 60.0 - t)]);
    }
    // Larger than the box: held to half of each side of a room, which is then filled whole.
    check(&styled("room", "wallThickness=200;"), (100.0, 60.0), &[boxed(0.0, 0.0, 100.0, 60.0), boxed(50.0, 30.0, 50.0, 30.0)]);
    check(&styled("room", "wallThickness=40;"), (100.0, 60.0), &[boxed(0.0, 0.0, 100.0, 60.0), boxed(40.0, 30.0, 60.0, 30.0)]);
    // To the box in a corner.
    let held = closed(&[(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (100.0, 80.0), (100.0, 80.0), (0.0, 80.0)]);
    check(&styled("wallCorner", "wallThickness=200;"), (100.0, 80.0), &[held]);
    let thin = closed(&[(0.0, 0.0), (100.0, 0.0), (100.0, 4.0), (4.0, 4.0), (4.0, 80.0), (0.0, 80.0)]);
    check(&styled("wallCorner", "wallThickness=4;"), (100.0, 80.0), &[thin]);
    // To half the width and the whole height in a U.
    let full = closed(&[(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (50.0, 80.0), (50.0, 80.0), (50.0, 80.0), (50.0, 80.0), (0.0, 80.0)]);
    check(&styled("wallU", "wallThickness=200;"), (100.0, 80.0), &[full]);
}

#[test]
fn m_geo_r11_a_direction_turns_the_nine_in_their_box() {
    // A wall turned a quarter is as wide as the box is high, and fills it.
    check(&styled("wall", "direction=south;"), (10.0, 200.0), &[closed(&[(10.0, 0.0), (10.0, 200.0), (0.0, 200.0), (0.0, 0.0)])]);
    let door = styled("doorLeft", "direction=south;");
    check(
        &door,
        (85.0, 80.0),
        &[closed(&[(85.0, 0.0), (85.0, 80.0), (80.0, 80.0), (80.0, 0.0)]), swing((80.0, 80.0), (23.43, 56.57), (0.0, 0.0), (80.0, 0.0))],
    );
    let west = styled("doorRight", "direction=west;");
    check(
        &west,
        (80.0, 85.0),
        &[closed(&[(80.0, 85.0), (0.0, 85.0), (0.0, 80.0), (80.0, 80.0)]), swing((80.0, 80.0), (56.57, 23.43), (0.0, 0.0), (0.0, 80.0))],
    );
}

#[test]
fn m_geo_r11_a_flip_is_the_cells_and_leaves_the_rows_and_a_group_mirrors_them() {
    for name in NINE {
        let plain = shape_of(&styled(name, ""), 120.0, 80.0);
        for (keys, cell) in [("flipH=1;", "FlipX"), ("flipV=1;", "FlipY")] {
            let flipped = shape_of(&styled(name, keys), 120.0, 80.0);
            assert_eq!(S(&flipped).o(cell), Some(1.0), "{name} {keys}");
            assert_eq!(drawn(&flipped), drawn(&plain), "{name} {keys}");
        }
    }
    let member = vtx("k", "2", "", 10.0, 10.0, 20.0, 20.0);
    let cells = format!("{}{member}", vtx("2", "1", &styled("wallCorner", "flipH=1;"), 100.0, 100.0, 100.0, 80.0));
    let group = only(&read_cells(&cells));
    assert_eq!(group.kind, ShapeType::Group);
    let mirrored = closed(&[(100.0, 0.0), (0.0, 0.0), (0.0, 10.0), (90.0, 10.0), (90.0, 80.0), (100.0, 80.0)]);
    holds(&drawn(&group), &[mirrored], "a mirrored corner that holds a member");
}

/// The nine on one page, each with its number as the id, `w` by `h` px.
fn all_nine(keys: &str) -> diacraft_mxfile::Read {
    let cells: String =
        NINE.iter().enumerate().map(|(i, name)| vtx(&format!("s{i}"), "1", &styled(name, keys), 10.0, 200.0 * i as f64, 120.0, 80.0)).collect();
    read_cells(&cells)
}

#[test]
fn dlib_r31_a_drawn_floor_plan_shape_is_no_stand_in_and_keeps_its_name_and_keys() {
    let read = all_nine("");
    assert_eq!(warning(&read, "drawio_shape_approximated"), (0, Vec::new()));
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    assert_eq!(warning(&read, "drawio_style_bad_value"), (0, Vec::new()));
    let (count, mut cases) = warning(&read, "drawio_library_shape_drawn");
    cases.sort();
    let mut want: Vec<String> = NINE.iter().map(|name| format!("mxgraph.floorplan.{name} 1")).collect();
    want.sort();
    assert_eq!((count, cases), (9, want));
    let shapes = crate::model::mapping_vectors::shapes_model::top(&read);
    for (shape, name) in shapes.iter().zip(NINE) {
        let user = S(shape).user();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some(format!("mxgraph.floorplan.{name}").as_str()));
        for row in ["drawio_library_values", "drawio_direction", "drawio_params"] {
            assert_eq!(user.get(row), None, "{name} {row}");
        }
        assert!(shape.master.is_none(), "{name}");
    }
    let keyed = all_nine("wallThickness=4;direction=north;");
    for (shape, name) in crate::model::mapping_vectors::shapes_model::top(&keyed).iter().zip(NINE) {
        let user = S(shape).user();
        assert_eq!(user.get("drawio_library_values").map(String::as_str), Some("wallThickness=4"), "{name}");
        assert_eq!(user.get("drawio_direction").map(String::as_str), Some("north"), "{name}");
        assert_eq!(user.get("drawio_params"), None, "{name}: once");
    }
}

#[test]
fn a_floor_plan_shape_that_is_none_of_the_nine_stays_a_stand_in_with_its_keys() {
    let read = read_cells(&vtx("2", "1", &styled("chair", "wallThickness=4;"), 0.0, 0.0, 40.0, 40.0));
    assert_eq!(warning(&read, "drawio_shape_approximated"), (1, vec!["mxgraph.floorplan.chair 1".to_owned()]));
    assert_eq!(S(&only(&read)).user().get("drawio_params").map(String::as_str), Some("wallThickness=4"));
}

/// The `Connection` rows of a shape.
fn connections(shape: &Shape) -> Vec<std::sync::Arc<Section>> {
    shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").cloned().collect()
}

#[test]
fn m_geo_r11_the_connection_points_and_the_label_are_a_stand_ins() {
    let stand_in = shape_of(&styled("chair", ""), 120.0, 80.0);
    for name in NINE {
        let shape = shape_of(&styled(name, ""), 120.0, 80.0);
        assert_eq!(connections(&shape), connections(&stand_in), "{name}: the same connection points");
        for cell in ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"] {
            assert_eq!(S(&shape).o(cell), S(&stand_in).o(cell), "{name} {cell}");
        }
    }
}

#[test]
fn a_hostile_wall_thickness_and_a_stair_of_100_000_px_are_bounded() {
    for bad in ["NaN", "inf", "-inf", "1e999", "1e300", "-1e300", "9999999999999999999999", "0x10", "1;wallThickness=;", "%%%", "  "] {
        for name in NINE {
            let shape = shape_of(&styled(name, &format!("wallThickness={bad};")), 120.0, 80.0);
            for g in S(&shape).geo() {
                for row in g.rows() {
                    assert!(row.cells.values().all(|v| v.is_finite()), "{name} {bad}: {row:?}");
                }
            }
        }
    }
    let steps = |w: f64| {
        let shape = shape_of(&styled("stairs", ""), w, 50.0);
        let g = S(&shape).geo();
        if g.len() == 4 { g[1].rows().len() / 2 } else { 0 }
    };
    assert_eq!(steps(100_000.0), 400);
    // Past the largest size a file is read at, and held to it.
    assert_eq!(steps(1.0e9), 400);
    // A step stands where it is less than the width.
    assert_eq!((steps(0.0), steps(25.0), steps(26.0), steps(100.0), steps(101.0), steps(10_000.0), steps(10_025.0)), (0, 0, 1, 3, 4, 399, 400));
}

#[test]
fn m_geo_r11_a_wall_made_longer_keeps_its_thickness() {
    let kept = Some("wallThickness=4");
    let figure = Figure { shape: "mxgraph.floorplan.wall", kept, ..Figure::default() };
    for (w, h) in [(200.0, 10.0), (400.0, 10.0), (400.0, 60.0), (4000.0, 2.0)] {
        let sections = figure.built(w / 100.0, h / 100.0).expect("a figure").sections;
        let ys: Vec<f64> = sections[0]
            .rows
            .iter()
            .filter_map(|row| row.cells.get("Y").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
            .collect();
        let (low, high) = (ys.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MIN, f64::max));
        assert!(((high - low) * 100.0 - 4.0).abs() < 0.01, "{w}x{h}: {ys:?}");
    }
}

/// A side in px: nothing, small, and up to 1,000 inches.
fn side() -> impl Strategy<Value = f64> {
    prop_oneof![Just(0.0), 0.0f64..60.0, 0.0f64..2000.0]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, ..ProptestConfig::default() })]

    /// Every formula cell of such a shape holds what the calculator gives.
    #[test]
    fn the_value_of_a_floor_plan_length_is_what_its_formula_gives(
        at in 0..STYLES.len(),
        turn in prop_oneof![Just(""), Just(";direction=south"), Just(";direction=west"), Just(";direction=north")],
        (w, h) in (side(), side()),
    ) {
        let (name, more) = STYLES[at].split_once(';').unwrap_or((STYLES[at], ""));
        let style = styled(name, &format!("{more}{turn};"));
        let read = read_xml(&model("pageWidth=\"850\" pageHeight=\"1100\"", &vtx("a", "1", &style, 10.0, 10.0, w, h)));
        let (differed, unsupported) = oracle(&read.doc);
        prop_assert!(differed.is_empty() && unsupported.is_empty(), "{} {}x{}: {:?} {:?}", style, w, h, differed, unsupported);
    }
}
