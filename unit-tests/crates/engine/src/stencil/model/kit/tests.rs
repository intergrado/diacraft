use super::*;
use crate::stencil::fk;
use crate::stencil::group_master::Factor;
use crate::stencil::maths::SameMaths;

/// Where the point `k` of `n` of the ellipse that fills a box is, as shares of it, anticlockwise from the top: what [`RING8`] writes out as constants.
#[expect(clippy::cast_precision_loss, reason = "the ring has eight points, exact in f64")]
fn ring_point(k: usize, n: usize) -> (f64, f64) {
    let angle = std::f64::consts::FRAC_PI_2 + k as f64 / n as f64 * std::f64::consts::TAU;
    (0.5 + 0.5 * angle.same_cos(), 0.5 + 0.5 * angle.same_sin())
}

/// A point of a set at the default size of a box of `w` by `h` inches.
fn at(p: &Point, w: f64, h: f64) -> (f64, f64) {
    (p.x.value(w, h), p.y.value(w, h))
}

#[test]
fn the_sides_are_the_four_middles_and_grid3_has_three_on_each_side_facing_into_the_box() {
    let middles: Vec<(f64, f64)> = SIDES.iter().map(|p| at(p, 1.0, 1.0)).collect();
    assert_eq!(middles, [(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)]);
    let mut per_side = [0; 4];
    for p in &GRID3 {
        let (x, y) = at(p, 1.0, 1.0);
        let side = match (p.dx, p.dy) {
            (dx, dy) if dx == 0.0 && dy == -1.0 => 0,
            (dx, dy) if dx == 1.0 && dy == 0.0 => 1,
            (dx, dy) if dx == 0.0 && dy == 1.0 => 2,
            _ => 3,
        };
        per_side[side] += 1;
        // On the side it faces away from, at a quarter, a half or three quarters.
        let (on, along) = match side {
            0 => (y == 1.0, x),
            1 => (x == 0.0, y),
            2 => (y == 0.0, x),
            _ => (x == 1.0, y),
        };
        assert!(on && [0.25, 0.5, 0.75].contains(&along), "{p:?}");
    }
    assert_eq!(per_side, [3, 3, 3, 3]);
    let mut seen: Vec<String> = GRID3.iter().map(|p| format!("{:?}", at(p, 1.0, 1.0))).collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 12, "twelve different places");
}

#[test]
fn the_ring_is_on_the_ellipse_and_every_point_faces_along_an_axis_toward_the_centre() {
    assert_eq!(RING8.len(), 8);
    for (k, p) in RING8.iter().enumerate() {
        let (x, y) = at(p, 1.0, 1.0);
        let (rx, ry) = ring_point(k, 8);
        assert!((x - rx).abs() < 1e-9 && (y - ry).abs() < 1e-9, "point {k}: ({x}, {y}) against ({rx}, {ry})");
        assert!(((x - 0.5).powi(2) + (y - 0.5).powi(2) - 0.25).abs() < 1e-9, "point {k} is on the ellipse");
        assert_eq!(p.dx.abs() + p.dy.abs(), 1.0, "point {k} faces along an axis");
        assert!((x - 0.5) * p.dx + (y - 0.5) * p.dy <= 1e-9, "point {k} faces toward the centre");
    }
    // On a box that is not a square the points are shares of it.
    let (x, y) = at(&RING8[2], 2.0, 1.0);
    assert_eq!((x, y), (0.0, 0.5));
}

#[test]
fn the_label_box_is_below_the_figure_and_wider_than_it() {
    let b = LABEL_BELOW;
    assert!(b.y + b.h <= 0.0, "it ends at or below the figure's bottom");
    assert!(b.x < 0.0 && b.x + b.w > 1.0, "it is wider than the figure, centred");
    assert!((b.x + b.w / 2.0 - 0.5).abs() < 1e-12);
}

#[test]
fn a_corner_radius_gives_way_on_a_small_box_and_a_coordinate_with_a_length_writes_it() {
    // The value is the one at the master's own scale, whatever factor the formula names.
    let corner = fr(0.15, 1.0);
    assert!((corner.value(1.6, 1.2) - 0.15).abs() < 1e-12);
    assert!((corner.value(0.4, 0.4) - 0.1).abs() < 1e-12, "a quarter of the shorter side when that is less");
    assert!((W.plus(fk(-0.2)).value(1.0, 1.0) - 0.8).abs() < 1e-12);
    assert!((fk(0.2).value(5.0, 5.0) - 0.2).abs() < 1e-12);
    // A fixed length and a corner radius are written times the factor of the page's drop scale: a shape reads its own, a member of a group the group's. A share of the box is not.
    let own = "IF(DropOnPageScale>0,DropOnPageScale,1)";
    let group = "IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)";
    assert_eq!(corner.formula(Factor::Shape), Some(format!("MIN(0.15*{own},MIN(Width,Height)*0.25)")));
    assert_eq!(W.plus(fr(0.15, -1.0)).formula(Factor::Shape), Some(format!("Width-MIN(0.15*{own},MIN(Width,Height)*0.25)")));
    assert_eq!(fr(0.15, -0.5).formula(Factor::Shape), Some(format!("-0.5*MIN(0.15*{own},MIN(Width,Height)*0.25)")));
    assert_eq!(W.plus(fk(-0.2)).formula(Factor::Shape), Some(format!("Width-0.2*{own}")));
    assert_eq!(W.plus(fk(-0.2)).formula(Factor::Group), Some(format!("Width-0.2*{group}")));
    assert_eq!(fk(0.2).formula(Factor::Shape), Some(format!("0.2*{own}")), "a fixed length alone is a length times the factor");
    assert_eq!(fk(-0.1).formula(Factor::Group), Some(format!("-0.1*{group}")));
    assert_eq!(fk(0.0).formula(Factor::Shape), None, "no length is the constant 0");
    assert_eq!(mix(0.5, -0.12).formula(Factor::Shape).as_deref(), Some("Width*0.5-Height*0.12"), "a share of the box follows the box");
    assert_eq!(fw(0.0).formula(Factor::Group), None);
    // The cell holds the value at the master's own scale.
    assert_eq!(fk(0.2).cell(1.0, 1.0, Factor::Shape).value.as_ref().and_then(|v| v.number()), Some(0.2));
    assert_eq!(fw(0.0).cell(1.0, 1.0, Factor::Shape).formula.text(), None, "0 is a plain constant");
}
