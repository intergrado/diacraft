use diacraft_doc::RowKey;
use diacraft_engine::doc::Document;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::edit::geom::distance;
use crate::edit::scene::Scene;

const CUBIC: RowOf<'static> = ("RelCubBezTo", &[("X", "1"), ("Y", "0"), ("A", "0.25"), ("B", "1"), ("C", "0.75"), ("D", "1")]);

const NURBS: RowOf<'static> =
    ("NURBSTo", &[("X", "1"), ("Y", "0"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", "NURBS(1,3,0,0,0.25,1,0,1,0.75,1,0,1)")]);

/// A row: its type and its cells.
type RowOf<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// A drawing whose page 1 holds shape 1, a square of 1 inch with its lower left corner at the page's, whose path begins at (0, 0) and goes on with `rows`.
fn drawing_of(rows: &[RowOf<'_>]) -> Document {
    let sides = [("PinX", "0.5"), ("PinY", "0.5"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5"), ("LinePattern", "1")];
    let mut shape = sides.into_iter().fold(ShapeBuilder::new(1), |shape, (name, value)| shape.cell(name, value));
    let start: RowOf<'_> = ("MoveTo", &[("X", "0"), ("Y", "0")]);
    for (at, (kind, cells)) in std::iter::once(&start).chain(rows).enumerate() {
        let key = RowKey::Ix(u32::try_from(at + 1).unwrap());
        shape = shape.row_type("Geometry", Some(0), key.clone(), kind);
        for (name, value) in *cells {
            shape = shape.row_cell("Geometry", Some(0), key.clone(), name, value);
        }
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

/// The one path of shape 1 as a tile reads it.
fn tile_path(doc: &Document) -> Vec<P> {
    let scene = Scene::build_all(doc, 1, 0).unwrap();
    let [path] = &scene.get(1).unwrap().outline[..] else { panic!("one path") };
    path.clone()
}

/// **A tile follows every kind of curve that the page draws**, from the pen to where the row ends, and goes on from there. A page's own scene follows cubic and quadratic rows, splines and `NURBS`
/// rows in fewer pieces, and takes an arc as a straight piece.
#[test]
fn a_tile_follows_each_kind_of_curve_and_the_pointers_scene_all_but_arcs() {
    let quarter = std::f64::consts::FRAC_PI_2.to_string();
    let turned = [("X", "1"), ("Y", "0"), ("A", "0.5"), ("B", "0.25"), ("C", quarter.as_str()), ("D", "1")];
    let kinds: [(&[RowOf<'_>], P); 7] = [
        (&[CUBIC], (0.5, 0.75)),
        (&[("RelQuadBezTo", &[("X", "1"), ("Y", "0"), ("A", "0.5"), ("B", "1")])], (0.5, 0.5)),
        // The bow of an arc is positive to the right of the way it is drawn.
        (&[("ArcTo", &[("X", "1"), ("Y", "0"), ("A", "-0.25")])], (0.5, 0.25)),
        (&[("EllipticalArcTo", &turned)], (0.5, 0.25)),
        (&[("RelEllipticalArcTo", &turned)], (0.5, 0.25)),
        (&[NURBS], (0.5, 0.75)),
        (
            &[
                ("SplineStart", &[("X", "0.5"), ("Y", "1"), ("A", "0"), ("B", "0"), ("C", "1"), ("D", "2")]),
                ("SplineKnot", &[("X", "1"), ("Y", "0"), ("A", "0")]),
            ],
            (0.5, 0.5),
        ),
    ];
    for (rows, middle) in kinds {
        let kind = rows[0].0;
        let mut rows = rows.to_vec();
        rows.push(("LineTo", &[("X", "1"), ("Y", "-1")]));
        let doc = drawing_of(&rows);
        let path = tile_path(&doc);
        assert!(path.len() > 8, "{kind}: {path:?}");
        assert_eq!(
            (path[0], path[path.len() - 2], path[path.len() - 1]),
            ((0.0, 0.0), (1.0, 0.0), (1.0, -1.0)),
            "{kind}: from the pen to the row's end, and on"
        );
        let off = path.windows(2).map(|pair| crate::edit::geom::distance_to_segment(middle, pair[0], pair[1])).fold(f64::INFINITY, f64::min);
        assert!(off < 1.0e-3, "{kind}: the curve goes through {middle:?}, {off} from the path");
        let pointer = Scene::build(&doc, 1, 0).unwrap().get(1).unwrap().outline[0].clone();
        if kind.ends_with("ArcTo") {
            assert!(pointer.len() <= 4, "{kind}: {pointer:?}");
        } else {
            assert!((5..=18).contains(&pointer.len()), "{kind}: {pointer:?}");
            let off = pointer.windows(2).map(|pair| crate::edit::geom::distance_to_segment(middle, pair[0], pair[1])).fold(f64::INFINITY, f64::min);
            assert!(off < 1.0e-2, "{kind}: the curve goes through {middle:?}, {off} from the path");
        }
    }
}

/// An arc of an ellipse that lies along the axes is walked in the same pieces for a tile as for the pointer.
#[test]
fn an_arc_along_the_axes_is_the_same_in_a_tile_and_under_the_pointer() {
    let doc = drawing_of(&[("EllipticalArcTo", &[("X", "1"), ("Y", "0"), ("A", "0.5"), ("B", "0.25"), ("C", "0"), ("D", "1")])]);
    assert_eq!(Scene::build(&doc, 1, 0).unwrap().get(1).unwrap().outline, [tile_path(&doc)]);
}

/// The curves of one scene add no more points, spend no more work and read no more text than it has room for: a curve past it is a straight piece to where it ends, and the path goes on.
#[test]
fn a_curve_past_the_room_of_its_scene_is_a_straight_piece() {
    let doc = drawing_of(&[CUBIC, NURBS]);
    let path_with = |set: &dyn Fn(&Curves)| {
        let scene = Scene::begin_all(&doc, 1, 0).unwrap();
        set(&scene.shared.curves);
        scene.get(1).unwrap().outline[0].len()
    };
    let whole = path_with(&|_| {});
    assert!(whole > 20, "{whole}");
    assert_eq!(path_with(&|curves| curves.points.set(3)), 3, "no point left: the ends of the two rows");
    let one = path_with(&|curves| curves.work.set(1));
    assert!(one > 8 && one < whole, "no work left for the spline, and the cubic curve needs none: {one} of {whole}");
    assert_eq!(path_with(&|curves| curves.text.set(5)), one, "no text left for the constructor");
}

/// Every straight piece is within its share of the shape's side of the curve, and a curve is cut into few pieces where it is small on its shape.
#[test]
fn the_pieces_of_a_curve_stand_within_their_share_of_the_side_from_it() {
    let quarter = CubicBez::new((1.0, 0.0), (1.0, 0.552_285), (0.552_285, 1.0), (0.0, 1.0));
    let steps = [DrawStep::Cubic(quarter.p1, quarter.p2, quarter.p3)];
    let mut counts = Vec::new();
    for side in [2.0, 20.0] {
        let mut path = vec![(1.0, 0.0)];
        path.extend(walked(quarter.p0, &steps, side, 1_000, TILE).unwrap());
        for pair in path.windows(2) {
            let middle = ((pair[0].0 + pair[1].0) / 2.0, (pair[0].1 + pair[1].1) / 2.0);
            // The curve is a quarter of the unit circle, to three parts in ten thousand.
            assert!((distance(middle, (0.0, 0.0)) - 1.0).abs() < SAG * side + 3.0e-4, "side {side}: {middle:?}");
        }
        counts.push(path.len());
    }
    assert!(counts[1] < counts[0] && counts[1] > 3, "{counts:?}");
}

/// Numbers of any size cost no more than the most pieces. A curve whose points are no numbers is not followed, and nor is one that the page breaks.
#[test]
fn a_curve_of_huge_numbers_is_cut_into_no_more_than_the_most_pieces_and_a_broken_one_is_left() {
    let pen = Point::new(0.0, 0.0);
    let out_to = |far: f64| walked(pen, &[DrawStep::Cubic(Point::new(far, far), Point::new(-far, far), Point::new(1.0, 0.0))], 1.0, 1_000, TILE);
    for far in [1.0e30, 1.0e300] {
        let points = out_to(far).unwrap();
        assert_eq!((points.len(), points.last()), (MOST_PIECES as usize, Some(&(1.0, 0.0))), "{far}");
    }
    assert_eq!(out_to(f64::MAX), None, "past what a number holds");
    let broken = [DrawStep::Line(Point::new(1.0, 0.0)), DrawStep::Jump(Point::new(2.0, 0.0))];
    assert_eq!(walked(pen, &broken, 1.0, 1_000, TILE), None);
    assert_eq!(walked(pen, &[DrawStep::Line(Point::new(1.0, 0.0))], 1.0, 0, TILE), None, "past the room");
}

/// Under the pointer a segment is cut into 8 pieces at most, and one that is nearly straight stays one piece.
#[test]
fn the_pointers_scene_cuts_a_segment_into_eight_pieces_at_most_and_a_nearly_straight_one_into_one() {
    let nearly: RowOf<'_> = ("RelCubBezTo", &[("X", "1"), ("Y", "0"), ("A", "0.333"), ("B", "0.001"), ("C", "0.667"), ("D", "0.001")]);
    let pointer = |rows: &[RowOf<'_>]| Scene::build(&drawing_of(rows), 1, 0).unwrap().get(1).unwrap().outline[0].clone();
    assert_eq!(pointer(&[CUBIC]).len(), 1 + PAGE_PIECES as usize);
    assert_eq!(pointer(&[nearly]), [(0.0, 0.0), (1.0, 0.0)]);
}

/// The pointer's scene keeps the read of a curve only while its room holds any curve: the room it left is enough for one, and the curves it took are given back with it.
#[test]
fn the_room_for_curves_is_ample_while_it_holds_any_one_curve() {
    let curves = Curves::of(false);
    let taken = Budget { points: 100, work: 10, text: 20 };
    assert!(curves.is_ample() && curves.spares(taken));
    curves.take(taken);
    curves.points.set(MOST_OF_A_CURVE.points - 1);
    assert!(!curves.is_ample());
    curves.give(taken);
    assert!(curves.is_ample() && !curves.spares(Budget { points: 1_000_000, ..taken }));
}
