//! The pointer on curves: a shape drawn with cubic, quadratic, spline or NURBS rows is met where it is filled and along its line, not at the straight piece to where a row ends.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, cell, shape, shape_with};
use diacraft_ui_egui::edit::scene::Scene;
use egui::Modifiers;
use serde_json::json;

use crate::edit::text::editing::{drag_with, edit_window_on};
use crate::files::fixture::{group, page_with, placed, posed, write};
use crate::support::{TempDir, Window};

/// How near a line the pointer must be to meet it, in inches.
pub(super) const TOL: f64 = 0.01;

pub(super) const MOVE: Row<'static> = ("MoveTo", &[("X", "0"), ("Y", "0")]);
pub(super) const BACK: Row<'static> = ("LineTo", &[("X", "0"), ("Y", "0")]);
/// A cubic curve from the pen to the lower right corner, as high as the shape at its middle.
const DOME: Row<'static> = ("RelCubBezTo", &[("X", "1"), ("Y", "0"), ("A", "0"), ("B", "1.333333333"), ("C", "1"), ("D", "1.333333333")]);

/// A row of a path: its type and its cells.
pub(super) type Row<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// Section 0 of a shape's geometry: `rows`, painted and, with `filled`, filled.
pub(super) fn path(filled: bool, rows: &[Row<'_>]) -> String {
    let body: String = rows
        .iter()
        .enumerate()
        .map(|(at, (kind, cells))| {
            let cells: String = cells.iter().map(|(name, value)| cell(name, value)).collect();
            format!(r#"<Row T="{kind}" IX="{}">{cells}</Row>"#, at + 1)
        })
        .collect();
    let flags = [cell("NoFill", if filled { "0" } else { "1" }), cell("NoLine", "0"), cell("NoShow", "0")].concat();
    format!(r#"<Section N="Geometry" IX="0">{flags}{body}</Section>"#)
}

/// The filled dome.
fn dome() -> String {
    path(true, &[MOVE, DOME, BACK])
}

fn session_of(dir: &TempDir, shapes: &str) -> Session {
    let file = write(dir.path(), "curves.vsdx", &page_with(shapes));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    session
}

pub(super) fn scene_of(shapes: &str) -> Scene {
    let dir = TempDir::new("curves");
    let session = session_of(&dir, shapes);
    let doc = session.document().unwrap();
    Scene::build(doc, doc.pages.get(0).unwrap().id, session.revision()).unwrap()
}

/// Asserts that a click at each of `inside` takes the shape `id`, and at each of `outside` takes nothing.
pub(super) fn assert_meets(scene: &Scene, id: u32, inside: &[(f64, f64)], outside: &[(f64, f64)]) {
    for &p in inside {
        assert_eq!(scene.hit(p, TOL).map(|item| item.id), Some(id), "{p:?} is in the shape");
    }
    for &p in outside {
        assert_eq!(scene.hit(p, TOL).map(|item| item.id), None, "{p:?} is beside the shape");
    }
}

/// The dome 2 inches wide and 1 high, its chord along y = 1 from x = 1: a click in the middle of the bulge takes it, one just over its top or in a corner of its frame does not.
#[test]
fn a_click_in_the_bulge_of_a_closed_curve_takes_the_shape_and_one_just_outside_does_not() {
    let scene = scene_of(&shape(1, &[placed(1.0, 1.0, 2.0, 1.0), dome()].concat()));
    assert_meets(&scene, 1, &[(2.0, 1.5), (2.0, 1.95)], &[(2.0, 2.08), (1.1, 1.9), (2.9, 1.9)]);
}

/// The dome with its pin at the middle of its chord at (5, 3), turned a quarter and mirrored: the bulge points right.
#[test]
fn a_click_on_a_turned_and_flipped_curve_follows_the_curve() {
    let pose = [posed(5.0, 3.0, 2.0, 1.0, (1.0, 0.0), std::f64::consts::FRAC_PI_2), cell("FlipY", "1")].concat();
    let scene = scene_of(&shape(1, &[pose, dome()].concat()));
    assert_meets(&scene, 1, &[(5.5, 3.0), (5.95, 3.0)], &[(6.08, 3.0), (5.9, 2.1), (5.9, 3.9)]);
}

/// The dome mirrored in a group that is turned a quarter: the member is met in its bulge, on the other side of the group's middle.
#[test]
fn a_click_in_the_bulge_of_a_curve_in_a_group_takes_the_group_and_its_member() {
    let member = shape(2, &[posed(1.0, 0.5, 2.0, 1.0, (1.0, 0.5), 0.0), cell("FlipX", "1"), dome()].concat());
    let turned = posed(4.0, 6.0, 2.0, 2.0, (1.0, 1.0), std::f64::consts::FRAC_PI_2);
    let scene = scene_of(&group(1, &turned, "", &member));
    let bulge = (4.5, 6.0);
    assert_meets(&scene, 1, &[bulge, (4.05, 6.0)], &[(3.92, 6.0), (4.1, 6.9)]);
    assert_eq!(scene.hit_child(1, bulge, TOL).map(|item| item.id), Some(2));
}

/// A quadratic curve as high as the shape at its middle, and a NURBS row that rises to three quarters of it: each is met under its curve and not above it.
#[test]
fn a_click_follows_a_quadratic_curve_and_a_nurbs_row() {
    let quadratic: Row<'_> = ("RelQuadBezTo", &[("X", "1"), ("Y", "0"), ("A", "0.5"), ("B", "2")]);
    let nurbs: Row<'_> =
        ("NURBSTo", &[("X", "1"), ("Y", "0"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", "NURBS(1,3,0,0,0.25,1,0,1,0.75,1,0,1)")]);
    let shapes = [
        shape(1, &[placed(1.0, 1.0, 1.0, 1.0), path(true, &[MOVE, quadratic, BACK])].concat()),
        shape(2, &[placed(4.0, 1.0, 1.0, 1.0), path(true, &[MOVE, nurbs, BACK])].concat()),
    ]
    .concat();
    let scene = scene_of(&shapes);
    assert_meets(&scene, 1, &[(1.5, 1.5), (1.5, 1.95)], &[(1.5, 2.08), (1.05, 1.9)]);
    assert_meets(&scene, 2, &[(4.5, 1.4), (4.5, 1.7)], &[(4.5, 1.83), (4.05, 1.7)]);
}

/// A spline with a knot over its middle: the pointer meets what is under the curve, not the triangle of the points it is drawn through.
#[test]
fn a_click_follows_a_spline_not_the_points_that_control_it() {
    let start: Row<'_> = ("SplineStart", &[("X", "0.5"), ("Y", "1"), ("A", "0"), ("B", "0"), ("C", "1"), ("D", "2")]);
    let knot: Row<'_> = ("SplineKnot", &[("X", "1"), ("Y", "0"), ("A", "0")]);
    let scene = scene_of(&shape(1, &[placed(1.0, 1.0, 1.0, 1.0), path(true, &[MOVE, start, knot, BACK])].concat()));
    assert_meets(&scene, 1, &[(1.5, 1.25), (1.5, 1.45)], &[(1.5, 1.58), (1.5, 1.75)]);
}

/// An open curve, whose farthest point from the straight line between its ends is its top: a click there takes it, one on the straight line does not.
#[test]
fn a_click_on_the_top_of_an_open_curve_takes_it_and_one_on_its_chord_does_not() {
    let scene = scene_of(&shape(1, &[placed(1.0, 1.0, 2.0, 1.0), path(false, &[MOVE, DOME])].concat()));
    assert_meets(&scene, 1, &[(2.0, 2.0)], &[(2.0, 1.0), (2.0, 1.5)]);
}

fn window_on(dir: &TempDir, shapes: &str) -> Window {
    edit_window_on(session_of(dir, shapes), [1280.0, 900.0])
}

fn lower_left(w: &Window) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    shape_corners(doc, doc.pages.get(0).unwrap().id, 1).unwrap()[0]
}

/// A drag that begins in the bulge takes the shape along, and a net drawn round it takes it: the curve is in the window as it is on the page.
#[test]
fn a_drag_from_the_bulge_moves_the_shape_and_a_net_round_it_takes_it() {
    let dir = TempDir::new("curve-window");
    let mut w = window_on(&dir, &shape(1, &[placed(2.0, 2.0, 2.0, 1.0), dome()].concat()));
    drag_with(&mut w, (3.0, 2.5), (3.0, 3.5), Modifiers::NONE);
    let moved = lower_left(&w);
    assert!((moved.0 - 2.0).abs() < 0.2 && (moved.1 - 3.0).abs() < 0.2, "moved by the drag: {moved:?}");
    drag_with(&mut w, (6.0, 2.5), (6.1, 2.6), Modifiers::NONE);
    assert!(w.state().selection().is_empty(), "a net that holds nothing clears the selection");
    drag_with(&mut w, (1.5, 4.5), (4.5, 2.5), Modifiers::NONE);
    assert_eq!(w.state().selection(), [1]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// A plant of 13 leaves, each a cubic curve from the pen.
fn plant() -> String {
    let rows: Vec<Row<'_>> = std::iter::once(MOVE).chain(std::iter::repeat_n(DOME, 13)).chain([BACK]).collect();
    shape(5, &[placed(0.0, 0.0, 1.0, 1.0), path(true, &rows)].concat())
}

/// A file of one page holding 10,000 instances of the plant.
fn field_of_plants() -> Vec<u8> {
    let sheet = [cell("PageWidth", "11"), cell("PageHeight", "8.5"), cell("PageScale", "1"), cell("DrawingScale", "1")].concat();
    let plants: String = (0..10_000_u32)
        .map(|i| shape_with(i + 1, r#" Master="1""#, &placed(f64::from(i % 100) * 0.1, f64::from(i / 100) * 0.08, 0.1, 0.08)))
        .collect();
    VsdxBuilder::new().master(MasterSpec::new(1, "Plant").shapes(&plant())).page(PageSpec::new(1, "Field").sheet(&sheet).shapes(&plants)).build()
}

fn points_of(scene: &Scene) -> usize {
    scene.items.iter().flat_map(|item| &item.outline).map(Vec::len).sum()
}

/// Curves add to a page no more points than its room holds, in pieces that fill it; past it a curve is a straight piece and the page is still read whole. The scene built after a move reads again what
/// the room bound and gives what a scene built from nothing does.
#[test]
fn a_page_of_10_000_plants_stays_within_the_room_for_curves() {
    let dir = TempDir::new("plants");
    let file = write(dir.path(), "plants.vsdx", &field_of_plants());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let before = Scene::build(doc, page, session.revision()).unwrap();
    let points = points_of(&before);
    assert!((900_000..=1_000_000 + 10_000 * 16).contains(&points), "{points} points");
    session.execute("shape.move", &json!({"ids": [1], "dx": 0.25, "dy": 0, "page": page})).unwrap();
    let doc = session.document().unwrap();
    let next = Scene::build_after(Some(&before), doc, page, session.revision()).unwrap();
    let fresh = Scene::build(doc, page, session.revision()).unwrap();
    let outlines = |scene: &Scene| scene.items.iter().map(|item| (item.id, item.outline.clone())).collect::<Vec<_>>();
    assert_eq!(outlines(&next), outlines(&fresh));
    assert!(next.reads.kept > 8_000, "{:?}", next.reads);
}
