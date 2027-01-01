//! Kani proofs of which spline rows are written as the one cubic their constructor lists (`one_cubic`): the renderer makes that very cubic of each, whatever the sixteen numbers of the row
//! are, and every row the reader makes of a curve of a path is one.
//!
//! **Not proved here:** a quadratic row (`quadratic_controls` cuts a text) and the curves of any other row. The tests hold what is written of them against what the renderer draws.
use diacraft_geom::NurbsCurve;

use super::super::super::shapes::route::*;

/// For **every** constructor of twelve numbers and every four numbers of the cells `A` to `D`, NaN and the infinities too: where `one_cubic` gives control points, they are the constructor's, every weight of
/// the row is 1 and its knots are four 0s and a 1. The spline that the renderer makes of these, with any two finite control points between any finite ends, is the cubic of one Bezier piece on them: of
/// degree 3, clamped, of weights 1. And the row that the reader makes of any curve is such a one.
///
/// (The renderer is given the knots and the weights as the constants they were proved to be: with the numbers as they came, its rounding of each knot took more than 16 GB.)
#[kani::proof]
#[kani::unwind(10)]
fn a_row_that_is_written_as_one_cubic_is_the_cubic_that_the_renderer_makes_of_it() {
    let numbers: [f64; ONE_CUBIC] = kani::any();
    let ends: [f64; 4] = kani::any();
    let said = one_cubic(&numbers, ends);
    let [last_knot, degree, x_type, y_type, x1, y1, knot1, weight1, x2, y2, knot2, weight2] = numbers;
    let [last_but_one, end_weight, first_knot, pen_weight] = ends;
    // The caller gives finite numbers alone, and a point that is not finite makes no curve in the renderer.
    kani::assume(x1.is_finite() & y1.is_finite() & x2.is_finite() & y2.is_finite());
    assert!(one_cubic(&[1.0, 3.0, 1.0, 1.0, x1, y1, 0.0, 1.0, x2, y2, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]) == Some([x1, y1, x2, y2]));
    kani::cover!(said.is_some(), "a plain cubic");
    kani::cover!(said.is_none(), "another row");
    if let Some(points) = said {
        assert!(points == [x1, y1, x2, y2]);
        assert!((x_type == 1.0) & (y_type == 1.0) & (degree == 3.0));
        assert!((first_knot == 0.0) & (knot1 == 0.0) & (knot2 == 0.0) & (last_but_one == 0.0) & (last_knot == 1.0));
        assert!((pen_weight == 1.0) & (weight1 == 1.0) & (weight2 == 1.0) & (end_weight == 1.0));
    }
    let (from, to): ((f64, f64), (f64, f64)) = (kani::any(), kani::any());
    kani::assume(from.0.is_finite() & from.1.is_finite() & to.0.is_finite() & to.1.is_finite()); // the rows of a route hold finite numbers
    let points = vec![Point::new(from.0, from.1), Point::new(x1, y1), Point::new(x2, y2), Point::new(to.0, to.1)];
    let Ok(curve) = NurbsCurve::new(3.0, points, vec![1.0; 4], &[0.0, 0.0, 0.0, 0.0, 1.0]) else { panic!("the renderer makes a curve of it") };
    assert!((curve.degree() == 3) & curve.is_clamped() & (curve.domain() == (0.0, 1.0)));
    assert!(curve.points().len() == 4 && curve.points()[1] == Point::new(x1, y1) && curve.points()[2] == Point::new(x2, y2));
}
