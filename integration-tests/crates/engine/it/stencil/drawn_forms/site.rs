//! The figures and handles of the site and map masters that a reading at their own scale gave: the road figures that reach beyond their box, the places of the handles, the Loading dock's size and
//! the Branch duct's taper (with their vectors).

use diacraft_calc::{Budget, EvalOptions, Scope, commit_in, formula_cells};
use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, Sheet, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, Units, all_masters, ensure_master_in, find_master};
use diacraft_geom::kurbo::Point;
use serde_json::json;

use super::reading::{Dropped, Piece, drop_on, drop_over_blue};
use super::seen::Seen;
use crate::run;
use crate::stencil::model::figure_scale::own_scale;
use crate::support::native_common::Dir;

/// The page inches of a millimetre.
const MM: f64 = 1.0 / 25.4;

/// How near a place or an end of a figure comes, as a share of the box.
const AT: f64 = 0.004;

/// The colours the pictures are looked at for.
const GRAY: [u8; 3] = [191, 191, 191];
const YELLOW: [u8; 3] = [255, 204, 0];
const BLACK: [u8; 3] = [0, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];
const BLUE: [u8; 3] = [0, 0, 255];

/// The handles of a master: each row with its place in shares of the box.
type Places = &'static [(&'static str, f64, f64)];

fn cell(d: &mut Dropped, name: &str) -> f64 {
    d.command("sheet.cell", json!({ "page": 1, "id": d.id, "cell": name }))["value"].as_f64().unwrap_or_else(|| panic!("no number in {name}"))
}

/// The width and height of the box, in millimetres of the drawing.
fn size(d: &Dropped) -> (f64, f64) {
    (d.number(None, "Width") / MM, d.number(None, "Height") / MM)
}

/// The place of the handle `row` in shares of the box (a line with no height: in millimetres across).
fn handle(d: &mut Dropped, row: &str) -> (f64, f64) {
    let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
    let (x, y) = (cell(d, &format!("Controls.{row}")), cell(d, &format!("Controls.{row}.Y")));
    (x / w, if h.abs() < 1e-9 { y / MM } else { y / h })
}

/// The place of the handle `row` in millimetres of the drawing from the lower left corner of the box.
fn handle_mm(d: &mut Dropped, row: &str) -> (f64, f64) {
    (cell(d, &format!("Controls.{row}")) / MM, cell(d, &format!("Controls.{row}.Y")) / MM)
}

/// The lowest, leftmost, highest and rightmost ends of everything drawn.
fn reach(pieces: &[Piece]) -> [f64; 4] {
    pieces.iter().map(Piece::bounds).fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[a, b, c, d], [e, f, g, h]| {
        [a.min(e), b.min(f), c.max(g), d.max(h)]
    })
}

/// Whether some drawn piece passes `place` within [`AT`].
fn on_ink(pieces: &[Piece], (x, y): (f64, f64)) -> bool {
    pieces.iter().any(|piece| piece.points.iter().any(|p| (p.x - x).hypot(p.y - y) <= AT))
}

fn near(a: (f64, f64), b: (f64, f64), by: f64) -> bool {
    (a.0 - b.0).abs() <= by && (a.1 - b.1).abs() <= by
}

/// How far `at`, in millimetres, is from the nearest drawn piece, in millimetres of the box.
fn apart_mm(pieces: &[Piece], at: (f64, f64), (w, h): (f64, f64)) -> f64 {
    let mut least = f64::INFINITY;
    for piece in pieces {
        for pair in piece.points.windows(2) {
            if let [a, b] = pair {
                let (a, b) = ((a.x * w, a.y * h), (b.x * w, b.y * h));
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let len2 = dx * dx + dy * dy;
                let t = if len2 <= 0.0 { 0.0 } else { (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / len2).clamp(0.0, 1.0) };
                let q = (a.0 + t * dx, a.1 + t * dy);
                least = least.min((at.0 - q.0).hypot(at.1 - q.1));
            }
        }
    }
    least
}

/// The place of connection point `n` (from 1) in shares of the box.
fn point(d: &mut Dropped, n: usize) -> (f64, f64) {
    let (w, h) = (d.number(None, "Width"), d.number(None, "Height"));
    (cell(d, &format!("Connections.X{n}")) / w, cell(d, &format!("Connections.Y{n}")) / h)
}

#[test]
fn a_corner_curb_3_lies_outside_its_box_and_its_handle_and_points_stand_on_it() {
    let mut curb = drop_on("parking-roads.corner-curb-3", 500.0);
    let (w, h) = size(&curb);
    assert!((w - 6096.0).abs() < 5.0 && (h - 6096.0).abs() < 5.0, "{w} by {h}");
    let pieces = curb.pieces();
    let [left, low, right, high] = reach(&pieces);
    assert!(near((left, low), (-0.323, -0.323), AT) && near((right, high), (1.0, 1.0), AT), "{left} {low} {right} {high}");
    assert!(
        pieces.iter().any(|p| p.filled && p.points.iter().any(|at| at.x > 0.01 && at.x < 0.99 && at.y > 0.01 && at.y < 0.99)),
        "the filled curb reaches inside the box"
    );
    let held = handle_mm(&mut curb, "Row_2");
    assert!(near(held, (-1966.0, 3962.0), 8.0), "{held:?}");
    assert!(!on_ink(&pieces, (held.0 / w, held.1 / h)), "the handle stands on no ink");
    let apart = apart_mm(&pieces, held, (w, h));
    assert!((apart - 78.0).abs() <= 5.0, "the handle is {apart:.1} mm from the edge");
    for (n, at) in [(1, (1.0, 0.0)), (2, (0.0, 1.0))] {
        let held = point(&mut curb, n);
        assert!(near(held, at, AT) && on_ink(&pieces, at), "point {n} at {held:?}");
    }
}

#[test]
fn a_corner_curb_3_is_filled_gray_with_a_black_and_yellow_stripe_along_its_inner_edge() {
    let mut curb = drop_on("parking-roads.corner-curb-3", 500.0);
    let (w, h) = size(&curb);
    let centre = (5000.0 / w, 5000.0 / h);
    let radius = 5000.0 / w;
    for theme in [None, Some("tidepool")] {
        // A rectangle beside the curb shows the fill of the theme.
        let corner = [[4.45, 5.4], [4.65, 5.6]];
        if let Some(theme) = theme {
            curb.command("shape.draw", json!({ "page": 1, "tool": "rectangle", "points": corner }));
            curb.command("theme.apply", json!({ "theme": theme, "page": 1 }));
        }
        let seen = Seen::of(&curb, 500.0);
        let fill = theme.map_or(GRAY, |_| seen.on_paper((4.55, 5.5)));
        assert_ne!(fill, WHITE, "{theme:?}: the theme fills the rectangle");
        for leg in [(-0.2, 0.5), (0.5, -0.2)] {
            assert_eq!(seen.at(leg), fill, "{theme:?}: the leg at {leg:?}");
        }
        assert!(striped(&seen, |t| arc(centre, radius, (180.0, 270.0), t)), "{theme:?}: black and yellow along the inner edge");
        for end in [(-0.2, 1.0), (1.0, -0.2)] {
            assert!(!dark(seen.at(end)), "{theme:?}: no line across the end at {end:?}: {:?}", seen.at(end));
        }
        assert_eq!(seen.at((0.1, 0.1)), fill, "{theme:?}: the curb reaches inside the box");
    }
}

#[test]
fn the_intersection_shows_four_filled_striped_curbs_and_open_roads() {
    // The curbs: the centre of each, and the angles its arcs run through.
    let curbs = [((1.82, 1.82), (180.0, 270.0)), ((1.82, -0.82), (90.0, 180.0)), ((-0.82, -0.82), (0.0, 90.0)), ((-0.82, 1.82), (270.0, 360.0))];
    let master = "parking-roads.intersection";
    let cross = drop_over_blue(master, 500.0);
    let seen = Seen::of(&cross, 500.0);
    for road in [(0.5, 0.5), (0.5, 1.72), (0.5, -0.72), (-0.72, 0.5), (1.72, 0.5), (0.5, 1.82), (0.5, -0.82), (-0.82, 0.5), (1.82, 0.5)] {
        assert_eq!(seen.at(road), BLUE, "{master}: the road at {road:?} is open");
    }
    for (centre, turn) in curbs {
        let middle = arc(centre, 0.658, turn, 0.5);
        assert_eq!(seen.at(middle), GRAY, "{master}: the curb about {centre:?} is filled");
        assert!(striped(&seen, |t| arc(centre, 0.82, turn, t)), "{master}: a stripe along the road side of the curb about {centre:?}");
    }
}

#[test]
fn the_intersections_of_both_files_run_their_roads_out_of_the_box() {
    for master in ["parking-roads.intersection", "parking-roads-classic.intersection"] {
        let mut cross = drop_on(master, 500.0);
        let pieces = cross.pieces();
        let [left, low, right, high] = reach(&pieces);
        assert!(near((left, low), (-0.82, -0.82), AT) && near((right, high), (1.82, 1.82), AT), "{master}: {left} {low} {right} {high}");
        // The older one has no handle.
        if master == "parking-roads.intersection" {
            let held = handle_mm(&mut cross, "Row_2");
            assert!(near(held, (-1968.0, 11096.0), 8.0), "{master}: {held:?}");
            assert!(on_ink(&pieces, (-0.323, 1.82)), "{master}: the handle stands on the curb");
        }
        let points = [(1.0, 1.82), (1.82, 1.0), (0.0, 1.82), (-0.82, 1.0), (-0.82, 0.0), (0.0, -0.82), (1.0, -0.82), (1.82, 0.0)];
        for (n, at) in points.into_iter().enumerate() {
            let held = point(&mut cross, n + 1);
            assert!(near(held, at, AT) && on_ink(&pieces, at), "{master}: point {} at {held:?}", n + 1);
        }
    }
}

#[test]
fn a_wrap_around_island_is_a_u_that_reaches_beyond_both_ends_of_its_line() {
    for master in ["parking-roads.wrap-around-island", "parking-roads-classic.wrap-around-island"] {
        let mut island = drop_on(master, 500.0);
        let (w, h) = size(&island);
        assert!((w - 10886.0).abs() < 10.0, "{master}: {w} by {h}");
        let pieces = island.pieces();
        for row in ["Row_1", "Row_2"] {
            let at = handle(&mut island, row);
            assert!(on_ink(&pieces, at), "{master} {row}: {at:?} stands on no ink");
        }
        assert!(near(handle(&mut island, "Row_1"), (-0.14, 0.5), AT) && near(handle(&mut island, "Row_2"), (1.14, 0.5), AT), "{master}");
        assert!(on_ink(&pieces, (-0.14, 0.5)) && on_ink(&pieces, (1.14, 0.5)), "{master}: the outline crosses half the height beyond each end");
        let [left, low, right, high] = reach(&pieces);
        assert!(near((left, low), (-0.14, 0.0), AT) && near((right, high), (1.14, 1.0), AT), "{master}: nothing above or below the box");
        // The island drops turned, so that the first handle is seen on the right, the closed side below and the opening above.
        let read = island.command("shape.controls", json!({ "page": 1, "id": island.id }));
        let x = |row: &str| read["handles"].as_array().unwrap().iter().find(|h| h["row"] == row).and_then(|h| h["x"].as_f64()).unwrap();
        assert!(x("Row_1") > x("Row_2"), "{master}: the line is turned, so the first handle is seen on the right");
        let page = island.to_page();
        assert!((page * Point::new(0.5, 1.0)).y < (page * Point::new(0.5, 0.0)).y, "{master}: the closed side is below");
    }
}

#[test]
fn a_wrap_around_island_is_one_open_stroke_with_blue_between_its_arms() {
    for (master, weight) in [("parking-roads.wrap-around-island", 5.0), ("parking-roads-classic.wrap-around-island", 0.24)] {
        let island = drop_over_blue(master, 500.0);
        let pieces = island.pieces();
        assert_eq!(pieces.len(), 1, "{master}: one path, not a band between two outlines");
        let only = &pieces[0];
        assert!(!only.filled && only.lined, "{master}: a line without a fill");
        let (first, last) = (only.points[0], only.points[only.points.len() - 1]);
        let span = first.distance(last);
        assert!((span - 1.0).abs() < 1e-4, "{master}: the path is open one line length apart: {first:?} {last:?} distance {span}");
        assert!((island.number(None, "LineWeight") * 72.0 - weight).abs() < 0.01, "{master}: {} pt", island.number(None, "LineWeight") * 72.0);
        assert_eq!(island.number(None, "LineCap"), 1.0, "{master}: flat ends");
        let seen = Seen::of(&island, 500.0);
        for between in [(0.5, 0.5), (0.0, 0.2), (1.0, 0.2), (0.5, 0.0)] {
            assert_eq!(seen.at(between), BLUE, "{master}: blue at {between:?}");
        }
        for arm in [(-0.14, 0.5), (1.14, 0.5), (0.5, 1.0)] {
            assert!(dark(seen.at(arm)), "{master}: the stroke at {arm:?}: {:?}", seen.at(arm));
        }
    }
}

#[test]
fn the_handles_of_the_street_shapes_stand_on_them() {
    let rows: [(&str, Places); 4] = [
        ("crime-scene-outdoor.streets", &[("Row_1", 0.033, 0.5), ("Row_2", 0.25, 0.0), ("Row_3", 0.75, 0.0)]),
        ("crime-scene-outdoor.intersection", &[("Row_1", 0.333, 0.0), ("Row_2", 0.5, 0.667), ("Row_3", 0.5, 1.0)]),
        ("crime-scene-outdoor.divider-lane", &[("Row_1", 1.0, 0.0), ("Row_2", 0.567, 0.0)]),
        ("crime-scene-outdoor.divider-passing", &[("Row_1", 0.992, 0.5), ("Row_2", 0.658, 0.5)]),
    ];
    let mut wrong = Vec::new();
    for (master, handles) in rows {
        let mut street = drop_on(master, 240.0);
        for &(row, x, y) in handles {
            let held = handle(&mut street, row);
            if !near(held, (x, y), 0.002) {
                wrong.push(format!("{master} {row}: {held:?}, not ({x}, {y})"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_loading_docks_have_their_true_size_and_hang_their_words_from_the_upper_edge() {
    for (master, (width, height), words) in
        [("building-core.loading-dock", (5182.0, 1372.0), 0.743), ("building-core-classic.loading-dock", (5500.0, 1400.0), 0.778)]
    {
        let mut dock = drop_on(master, 100.0);
        let (w, h) = size(&dock);
        assert!((w - width).abs() < 1.0 && (h - height).abs() < 1.0, "{master}: {w} by {h}");
        let angle = handle(&mut dock, "Row_1");
        let at_words = handle(&mut dock, "Row_2");
        assert!(near(angle, (0.517, 0.511), 0.002) && near(at_words, (0.5, words), 0.002), "{master}: {angle:?} {at_words:?}");
        let pin = dock.number(None, "TxtPinY") / dock.number(None, "Height");
        assert!((pin - words).abs() < 0.002, "{master}: the words stand at {pin} of the height");
        assert!((cell(&mut dock, "Prop.DockWidth") - width).abs() < 1.0, "{master}");
        assert!((cell(&mut dock, "Prop.DockDepth") - height).abs() < 1.0, "{master}");
    }
}

/// Whether black and yellow both show along `place`.
fn striped(seen: &Seen, place: impl Fn(f64) -> (f64, f64)) -> bool {
    let colours = seen.along(place);
    colours.contains(&BLACK) && colours.contains(&YELLOW)
}

/// Whether a dark line shows at the place.
fn dark(colour: [u8; 3]) -> bool {
    colour.iter().all(|&c| c < 100)
}

/// A point of the arc of radius `r` about `(cx, cy)`, `at` of the way from `from` to `to` degrees.
fn arc((cx, cy): (f64, f64), r: f64, (from, to): (f64, f64), at: f64) -> (f64, f64) {
    let angle = (from + (to - from) * at).to_radians();
    (cx + r * angle.cos(), cy + r * angle.sin())
}

/// The filled piece below the box: the taper, `depth` millimetres under the lower edge, its tip below the lower left corner, which the mirrored drop shows at the right.
fn taper(duct: &mut Dropped, depth: f64, what: &str) {
    let (w, h) = size(duct);
    let pieces = duct.pieces();
    let d = (depth / w, depth / h);
    let found = pieces.iter().find(|p| p.filled && p.bounds()[1] < -0.01);
    let found = found.unwrap_or_else(|| panic!("{what}: no filled piece below the box"));
    for at in [(0.0, 0.0), (0.0, -d.1), (d.0, 0.0)] {
        assert!(found.points.iter().any(|p| (p.x - at.0).hypot(p.y - at.1) <= AT), "{what}: no corner at {at:?}: {:?}", found.bounds());
    }
    let held = handle_mm(duct, "Row_3");
    assert!(near(held, (0.0, -depth), 2.0), "{what}: the handle at {held:?}");
}

/// Holds the size label of a duct above its box: the block on the upper edge, over its middle, and the handle on the block's middle.
fn label_above(duct: &mut Dropped, what: &str) {
    let (w, h) = (duct.number(None, "Width"), duct.number(None, "Height"));
    let (x, y) = (duct.number(None, "TxtPinX"), duct.number(None, "TxtPinY"));
    let (lx, ly) = (duct.number(None, "TxtLocPinX"), duct.number(None, "TxtLocPinY"));
    let (bw, bh) = (duct.number(None, "TxtWidth"), duct.number(None, "TxtHeight"));
    assert!(bh > 0.0 && (y - ly - h).abs() < 1e-6, "{what}: the lower side of the block at {} of a height of {h}", y - ly);
    assert!((x - lx + bw / 2.0 - w / 2.0).abs() < 1e-6, "{what}: the middle of the block at {}", x - lx + bw / 2.0);
    assert_eq!(duct.number(None, "TextBkgnd"), 0.0, "{what}: no ground");
    let held = handle(duct, "Row_2");
    assert!(near(held, (0.5, 1.0 + bh / 2.0 / h), 0.002), "{what}: the handle of the label at {held:?}");
}

/// Whether `text`, a formula, calls TEXTWIDTH or TEXTHEIGHT.
fn counts_words(text: &str) -> bool {
    let upper = text.to_ascii_uppercase();
    upper.contains("TEXTWIDTH") || upper.contains("TEXTHEIGHT")
}

/// Whether `cell` holds a formula that calls TEXTWIDTH or TEXTHEIGHT.
fn holds_word_formula(cell: &Cell) -> bool {
    cell.formula.text().is_some_and(counts_words)
}

/// Whether `sheet` holds a cell with a formula that calls TEXTWIDTH or TEXTHEIGHT.
fn measures_words(sheet: &Sheet) -> bool {
    sheet.cells.values().any(holds_word_formula)
        || sheet.sections.iter().any(|section| {
            section.cells.values().any(holds_word_formula) || section.rows.iter().any(|row| row.cells.values().any(holds_word_formula))
        })
}

/// Drops `master` on a new page of `units` at 1:`scale`, its middle at (4, 5) inches of paper.
fn drop_at_scale(master: &str, units: &str, scale: f64) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let unit = if units == "us" { "in" } else { "mm" };
    run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": unit, "drawing": scale, "drawing_unit": unit }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// Holds the size label's height `paper` times `scale`, and its lower edge on or above the duct's upper edge.
fn assert_label_height(master: &str, duct: &Dropped, units: &str, scale: f64, paper: f64) {
    let expected = paper * scale;
    let got = duct.number(None, "TxtHeight");
    assert!(
        (got - expected).abs() <= 0.01,
        "{master} on a {units} page at 1:{scale}: TxtHeight is {got}, not {expected} (a fixed length on paper times the scale)"
    );
    let lower = duct.number(None, "TxtPinY") - duct.number(None, "TxtLocPinY");
    let upper = duct.number(None, "Height");
    assert!(lower >= upper - 1e-6, "{master} on a {units} page at 1:{scale}: the label's lower edge {lower} is below the duct's upper edge {upper}");
}

/// The built-in masters whose top shape holds a cell that measures words, with the drawing inches to a paper inch of each master's own scale. A master that no drop places as a shape of
/// its own is left out: one that follows another shape of its kind, a fill pattern, a report and a built group.
fn masters_that_measure_words() -> Vec<(String, f64)> {
    let mut found = Vec::new();
    let mut scratch = Document::empty();
    let placed = |spec: &&MasterSpec| {
        !spec.is_pattern_only() && spec.report().is_none() && spec.built().is_none() && !diacraft_engine::schedule::seams::follows_another(spec.id)
    };
    for spec in all_masters().filter(placed) {
        let id = match ensure_master_in(&mut scratch, spec, Units::Metric) {
            Ok(id) => id,
            Err(_) => {
                while scratch.masters.remove(0).is_some() {}
                continue;
            }
        };
        let master = scratch.master(id).cloned();
        while scratch.masters.remove(0).is_some() {}
        let Some(master) = master else { continue };
        let Some(top) = master.shapes.get(0) else { continue };
        if !measures_words(&top.sheet) {
            continue;
        }
        let number =
            |name: &str| master.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number).filter(|n| n.is_finite() && *n > 0.0);
        let own = match (number("PageScale"), number("DrawingScale")) {
            (Some(paper), Some(drawing)) => drawing / paper,
            _ => 1.0,
        };
        found.push((spec.id.to_owned(), own));
    }
    found
}

/// Opens the stencil file `path` in a new metric drawing at 1:`scale` and drops its master `master`.
fn open_and_drop(path: &str, master: &str, scale: f64) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": "mm", "drawing": scale, "drawing_unit": "mm" }));
    run(&mut s, "stencil.open", json!({ "path": path }));
    let answer = run(&mut s, "shape.drop", json!({ "stencil": "file-1", "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// Drags `Resize Transition` by `dy` millimetres of the drawing.
fn drag(duct: &mut Dropped, dy: f64) {
    let by = dy * MM / 100.0;
    duct.command("shape.move_control", json!({ "page": 1, "id": duct.id, "row": "Row_3", "dx": 0.0, "dy": by }));
}

#[test]
fn a_branch_duct_has_a_taper_under_its_lower_right_corner_that_its_handle_and_no_resize_changes() {
    let mut duct = drop_on("hvac-ductwork.branch-duct", 100.0);
    let (w, h) = size(&duct);
    assert!((w - 1500.0).abs() < 1.0 && (h - 600.0).abs() < 1.0, "{w} by {h}");
    taper(&mut duct, 300.0, "on the drop");
    label_above(&mut duct, "on the drop");
    assert_eq!(duct.number(None, "FlipX"), 1.0, "the drop is mirrored");
    let below = duct.pieces().into_iter().filter(|p| p.bounds()[1] < -0.01).all(|p| p.filled && p.bounds()[2] <= 0.6);
    assert!(below, "no ink below the box but the taper");
    let read = duct.command("shape.controls", json!({ "page": 1, "id": duct.id }));
    let page_x = |row: &str| read["handles"].as_array().unwrap().iter().find(|h| h["row"] == row).and_then(|h| h["x"].as_f64()).unwrap();
    assert!(page_x("Row_3") > page_x("Row_1"), "seen on the right");
    let kept = |duct: &mut Dropped| {
        ["TxtPinX", "TxtPinY", "Width", "Height", "Connections.X1", "Connections.Y1", "Connections.X2", "Connections.Y2"].map(|c| cell(duct, c))
    };
    let before = kept(&mut duct);
    drag(&mut duct, -100.0);
    taper(&mut duct, 400.0, "after a drag");
    assert_eq!(kept(&mut duct), before, "the box, the words and the points stay");
    duct.command("sheet.set_cell", json!({ "page": 1, "id": duct.id, "cell": "Height", "formula": "900 mm" }));
    taper(&mut duct, 400.0, "after the duct was made 900 mm high");
    label_above(&mut duct, "after the duct was made 900 mm high");
    drag(&mut duct, 500.0);
    assert!(handle_mm(&mut duct, "Row_3").1 <= 0.001, "the handle does not go above the lower edge");
}

#[test]
fn the_straight_and_vertical_ducts_hang_their_size_label_above_their_box_too() {
    for master in ["hvac-ductwork.straight-duct", "hvac-ductwork.vertical-duct"] {
        let mut duct = drop_on(master, 100.0);
        label_above(&mut duct, master);
        duct.command("sheet.set_cell", json!({ "page": 1, "id": duct.id, "cell": "Height", "formula": "900 mm" }));
        label_above(&mut duct, "made 900 mm high");
    }
}

#[test]
fn the_straight_and_vertical_ducts_keep_their_size_label_on_paper_at_every_scale() {
    for master in ["hvac-ductwork.straight-duct", "hvac-ductwork.vertical-duct"] {
        let spec = find_master(master).expect("a built-in duct master");
        let own = own_scale(master);
        let mut kinds = vec!["metric"];
        if spec.has_unit_sizes() {
            kinds.push("us");
        }
        for units in kinds {
            let paper = drop_at_scale(master, units, own).number(None, "TxtHeight") / own;
            assert!(paper > 0.0, "{master}: no height of the label on paper");
            for scale in [24.0, 50.0, 100.0, 200.0] {
                let duct = drop_at_scale(master, units, scale);
                assert_label_height(master, &duct, units, scale, paper);
            }
        }
    }
}

#[test]
fn the_straight_and_vertical_ducts_keep_their_size_label_on_paper_when_dropped_from_a_stencil_file() {
    let dir = Dir::new();
    let mut maker = Session::isolated();
    run(&mut maker, "file.new", json!({ "units": "metric" }));
    let stencil = run(&mut maker, "stencil.new", json!({ "units": "metric" }))["id"].as_str().unwrap().to_owned();
    run(
        &mut maker,
        "master.copy_to",
        json!({ "from": "hvac-ductwork", "masters": ["hvac-ductwork.straight-duct", "hvac-ductwork.vertical-duct"], "stencil": stencil }),
    );
    let path = dir.path("ducts.vssx");
    run(&mut maker, "stencil.save_as", json!({ "stencil": stencil, "path": path }));
    for master in ["Straight duct", "Vertical duct"] {
        let own = 100.0;
        let paper = open_and_drop(&path, master, own).number(None, "TxtHeight") / own;
        assert!(paper > 0.0, "{master}: no height of the label on paper");
        for scale in [24.0, 50.0, 100.0, 200.0] {
            let duct = open_and_drop(&path, master, scale);
            assert_label_height(master, &duct, "metric", scale, paper);
        }
    }
}

#[test]
fn every_master_that_measures_words_gives_them_on_a_page_of_four_times_its_scale() {
    let masters = masters_that_measure_words();
    assert!(masters.len() > 20, "the masters that measure words: {}", masters.len());
    let mut checked = 0_usize;
    for (id, own) in masters {
        // A drawing of its own for each: one drawing would gather every master and grow with each drop.
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "metric" }));
        run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": "mm", "drawing": 4.0 * own, "drawing_unit": "mm" }));
        let answer = run(&mut s, "shape.drop", json!({ "master": id, "page": 1, "x": 4.0, "y": 5.0 }));
        let shape = u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{id}: no shape dropped: {answer}"))).unwrap();
        {
            let doc = s.document().unwrap();
            let top = doc.find_shape(Owner::Page(1), shape).unwrap();
            let cells: Vec<(SheetRef, CellAddr)> = formula_cells(doc, &top, |formula| counts_words(&formula.source))
                .into_iter()
                .filter(|(sheet, _)| *sheet == SheetRef::Shape(top.clone()))
                .collect();
            assert!(!cells.is_empty(), "{id}: the dropped shape holds no cell that measures words");
            let saved = {
                let resolver = Resolver::new(doc);
                cells
                    .iter()
                    .map(|(sheet, addr)| {
                        let value = resolver
                            .resolve(sheet, addr)
                            .and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number))
                            .unwrap_or_else(|| panic!("{id}: {sheet:?} {addr:?} holds no number"));
                        (sheet.clone(), addr.clone(), value)
                    })
                    .collect::<Vec<_>>()
            };
            let mut again = doc.clone();
            let report = commit_in(&mut again, &Budget::default(), EvalOptions::default(), Scope::Page(1));
            assert!(!report.budget_exhausted, "{id}: working the shape out again spent its budget");
            let resolver = Resolver::new(&again);
            for (sheet, addr, value) in &saved {
                let worked = resolver
                    .resolve(sheet, addr)
                    .and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number))
                    .unwrap_or_else(|| panic!("{id}: {sheet:?} {addr:?} holds no number after working out"));
                assert!((*value - worked).abs() <= 1e-6, "{id}: {sheet:?} {addr:?} gives {value}, working the shape out again gives {worked}");
            }
        }
        checked += 1;
    }
    assert!(checked > 20, "the masters checked: {checked}");
}

#[test]
fn a_branch_duct_keeps_its_taper_when_it_is_flipped_and_when_it_is_saved_and_opened_again() {
    let dir = Dir::new();
    let mut duct = drop_on("hvac-ductwork.branch-duct", 100.0);
    drag(&mut duct, -100.0);
    duct.command("shape.flip", json!({ "ids": [duct.id], "axis": "horizontal" }));
    assert_eq!(duct.number(None, "FlipX"), 0.0, "flipped back");
    taper(&mut duct, 400.0, "flipped");
    let path = dir.path("duct.vsdx");
    run(&mut duct.s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    let mut again = Dropped { s: back, id: duct.id };
    taper(&mut again, 400.0, "saved and opened again");
    drag(&mut again, -100.0);
    taper(&mut again, 500.0, "dragged in the opened file");
}
