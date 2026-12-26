//! The figures and handles of the site and map masters that a reading at their own scale gave: the road figures that reach beyond their box, the places of the handles, the Loading dock's size and
//! the Branch duct's taper (with their vectors).

use diacraft_engine::Session;
use diacraft_geom::kurbo::Point;
use serde_json::json;

use super::reading::{Dropped, Piece, drop_on, drop_over_blue};
use super::seen::Seen;
use crate::run;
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
        !pieces.iter().any(|p| p.points.iter().any(|at| at.x > 0.01 && at.x < 0.99 && at.y > 0.01 && at.y < 0.99)),
        "the inside of the box is empty"
    );
    let held = handle_mm(&mut curb, "Row_2");
    assert!(near(held, (-1966.0, 3962.0), 8.0), "{held:?}");
    assert!(on_ink(&pieces, (held.0 / w, held.1 / h)), "the handle stands on the outer edge");
    for (n, at) in [(1, (1.0, 0.0)), (2, (0.0, 1.0))] {
        let held = point(&mut curb, n);
        assert!(near(held, at, AT) && on_ink(&pieces, at), "point {n} at {held:?}");
    }
}

#[test]
fn a_corner_curb_3_is_filled_gray_with_a_black_and_yellow_stripe_along_its_inner_edge() {
    let mut curb = drop_on("parking-roads.corner-curb-3", 500.0);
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
        assert!(striped(&seen, |t| (0.0, t)) && striped(&seen, |t| (t, 0.0)), "{theme:?}: black and yellow along the inner edge");
        for end in [(-0.2, 1.0), (1.0, -0.2)] {
            assert!(dark(seen.at(end)), "{theme:?}: a black line across the end at {end:?}: {:?}", seen.at(end));
        }
        assert_eq!(seen.at((0.5, 0.5)), WHITE, "{theme:?}: nothing inside the box");
    }
}

#[test]
fn the_intersections_of_both_files_show_four_filled_striped_curbs_and_open_roads() {
    // The curbs: the centre of each, and the angles its arcs run through.
    let curbs = [((1.82, 1.82), (180.0, 270.0)), ((1.82, -0.82), (90.0, 180.0)), ((-0.82, -0.82), (0.0, 90.0)), ((-0.82, 1.82), (270.0, 360.0))];
    for master in ["parking-roads.intersection", "parking-roads-classic.intersection"] {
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
}

#[test]
fn the_intersections_of_both_files_run_their_roads_out_of_the_box() {
    for master in ["parking-roads.intersection", "parking-roads-classic.intersection"] {
        let mut cross = drop_on(master, 500.0);
        let pieces = cross.pieces();
        let [left, low, right, high] = reach(&pieces);
        assert!(near((left, low), (-0.82, -0.82), AT) && near((right, high), (1.82, 1.82), AT), "{master}: {left} {low} {right} {high}");
        let held = handle_mm(&mut cross, "Row_2");
        assert!(near(held, (-1968.0, 11096.0), 8.0), "{master}: {held:?}");
        assert!(on_ink(&pieces, (-0.323, 1.82)), "{master}: the handle stands on the curb");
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
        assert!(first.distance(last) > 1.0, "{master}: the path is open: {first:?} {last:?}");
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
