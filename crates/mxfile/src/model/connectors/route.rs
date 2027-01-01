//! The route of a connector (S-R28): **approximate**, and through every waypoint exactly, but for an elbow
//! connector with waypoints, whose route is draw.io's own bends ([`ends`](super::ends)), and an entity-relation one, whose waypoints draw.io never reads.
//!
//! draw.io stores a connector's waypoints and not the route its `edgeStyle` computes from them, and its routers are not documented.
//!
//! * **No `edgeStyle`** (or `none`, or a name no style has): straight segments through the waypoints in order.
//! * **A right-angle style** ([`is_right_angle`]): the points joined two by two by a level leg and an upright one. The side a fixed end is on says which comes
//!   first, else the turn after the leg before ("horizontal first when the preceding segment was vertical"), else level, or upright with `elbow=vertical`
//!   ([`lead_of`]). With no waypoint, the same rules make the provisional route that the engine replaces by its own.
//! * **`curved=1`**: the cubic, a `MoveTo` and one `NURBSTo` of degree 3.
//! * **`loopEdgeStyle`, and a connector whose two ends are one shape**: out of the shape's right side by [`LOOP_OUT`] px, along it and back in, but for one that draw.io draws
//!   with no line, straight between two fixed points or by its `orthogonalEdgeStyle` ([`kind_of`]).

use diacraft_doc::{Cell, Row, Value};
use diacraft_geom::cubic::{control_points, knots};

use super::points::Cp;
use crate::error::DrawioError;
use crate::model::passes::kit::Forms;
use crate::read::geom::Pt;
use crate::style::{Key, Style};

/// Two numbers are one when they are this near, in px.
const SAME: f64 = 1.0e-6;

/// How far a loop reaches out of the shape's side, in px.
pub(in crate::model) const LOOP_OUT: f64 = 20.0;

/// A leg's direction on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Axis {
    /// Level: along x.
    Level,
    /// Upright: along y.
    Upright,
}

/// What kind of route a connector's style asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Kind {
    /// Straight segments through the waypoints.
    Straight,
    /// Level and upright legs.
    RightAngle,
    /// A cubic spline over the control points gives the straight route or the right-angle one.
    Curved { right_angle: bool },
    /// A loop out of the shape's right side.
    Loop,
}

/// A point in the connector's own frame, in inches.
type Local = (f64, f64);

impl Axis {
    fn other(self) -> Axis {
        match self {
            Axis::Level => Axis::Upright,
            Axis::Upright => Axis::Level,
        }
    }
}

/// The `edgeStyle` names that route with right angles (S-R28).
fn is_right_angle(name: &str) -> bool {
    matches!(
        name,
        "orthogonalEdgeStyle"
            | "segmentEdgeStyle"
            | "elbowEdgeStyle"
            | "entityRelationEdgeStyle"
            | "isometricEdgeStyle"
            | "sideToSideEdgeStyle"
            | "topToBottomEdgeStyle"
    )
}

/// Whether the floating ends of a connector of `style` lie on the level or upright line from the bend next to them (S-R63 point 3): the right-angle edge styles that draw.io names,
/// and whatever `orthogonal` says when it says.
pub(in crate::model) fn ends_in_line(style: &Style) -> bool {
    if let Some(crate::style::Value::Flag(on)) = style.get(Key::Orthogonal) {
        return on;
    }
    let named = style.text(Key::EdgeStyle).is_some_and(|name| {
        matches!(
            name,
            "orthogonalEdgeStyle"
                | "segmentEdgeStyle"
                | "elbowEdgeStyle"
                | "sideToSideEdgeStyle"
                | "topToBottomEdgeStyle"
                | "entityRelationEdgeStyle"
        )
    });
    named && has_edge_style(style)
}

/// Whether draw.io draws no line for a connector of `style` from a shape to itself (`same_shape`) with no waypoint. It draws none where both ends are fixed at one place. With
/// `orthogonalLoop=1` and the source alone fixed it keeps the connector's own edge style in place of the loop: with no edge style the floating end lies on the fixed point, and with
/// `orthogonalEdgeStyle` only when that point is the middle of the bottom side on the page (`on_bottom`; [`routes_to_bottom`] has the others).
pub(in crate::model) fn draws_nothing(style: &Style, same_shape: bool, waypoints: usize, on_bottom: bool) -> bool {
    if !same_shape || waypoints != 0 || !is_fixed(style, Key::ExitX, Key::ExitY) {
        return false;
    }
    if is_fixed(style, Key::EntryX, Key::EntryY) {
        return at_one_place(style);
    }
    if style.own_value("orthogonalLoop") != Some("1") {
        return false;
    }
    match style.text(Key::EdgeStyle) {
        None | Some("none") => true,
        Some("orthogonalEdgeStyle") => on_bottom,
        _ => false,
    }
}

/// Whether draw.io routes a connector from a shape to itself, with no waypoint, by its `orthogonalEdgeStyle` in place of the loop: with `orthogonalLoop=1` and a fixed source.
/// Those of them that it draws with no line, [`draws_nothing`] takes first.
fn routed_by_style(style: &Style, same_shape: bool, waypoints: usize) -> bool {
    same_shape
        && waypoints == 0
        && is_fixed(style, Key::ExitX, Key::ExitY)
        && style.own_value("orthogonalLoop") == Some("1")
        && style.text(Key::EdgeStyle) == Some("orthogonalEdgeStyle")
}

/// Whether draw.io ends the floating end of such a connector at the middle of its shape's bottom side: the source alone is fixed, and not at that place.
pub(in crate::model) fn routes_to_bottom(style: &Style, same_shape: bool, waypoints: usize, on_bottom: bool) -> bool {
    routed_by_style(style, same_shape, waypoints) && !is_fixed(style, Key::EntryX, Key::EntryY) && !on_bottom
}

/// Whether `placed`, a fixed exit point in the shape's own frame as the ends place it after the shape's direction and flips, is the middle of the shape's bottom side on the page:
/// `flip_v` says that the shape's frame mirrors top and bottom onto the page.
pub(in crate::model) fn at_bottom_middle(placed: Cp, flip_v: bool) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < SAME;
    let bottom = if flip_v { 0.0 } else { 1.0 };
    near(placed.x, 0.5) && near(placed.y, bottom) && near(placed.dx, 0.0) && near(placed.dy, 0.0)
}

/// Whether the keys `x` and `y` of `style` fix an end at a point of its shape.
fn is_fixed(style: &Style, x: Key, y: Key) -> bool {
    style.num(x).is_some() && style.num(y).is_some()
}

/// Whether the keys of the two fixed ends give one place: the shares of the box, the offsets and whether the point is put on the outline.
fn at_one_place(style: &Style) -> bool {
    let pairs = [(Key::ExitX, Key::EntryX), (Key::ExitY, Key::EntryY), (Key::ExitDx, Key::EntryDx), (Key::ExitDy, Key::EntryDy)];
    pairs.into_iter().all(|(exit, entry)| matches!((style.num(exit), style.num(entry)), (Some(a), Some(b)) if (a - b).abs() < SAME))
        && style.flag(Key::ExitPerimeter) == style.flag(Key::EntryPerimeter)
}

/// Whether draw.io draws a connector from a shape to itself with no waypoint as a straight line between its two fixed points: no edge style, or `orthogonalEdgeStyle` without
/// `orthogonalLoop=1`.
pub(in crate::model) fn straight_between_fixed(style: &Style, same_shape: bool, waypoints: usize) -> bool {
    same_shape
        && waypoints == 0
        && is_fixed(style, Key::ExitX, Key::ExitY)
        && is_fixed(style, Key::EntryX, Key::EntryY)
        && match style.text(Key::EdgeStyle) {
            None | Some("none") => true,
            Some("orthogonalEdgeStyle") => style.own_value("orthogonalLoop") != Some("1"),
            _ => false,
        }
}

/// The kind of route of a connector of `style`: a loop for `loopEdgeStyle`, and for a connector whose ends are one shape (`same_shape`) that has one waypoint or none, but for those
/// that draw.io draws with no line or straight between two fixed points, and those that `orthogonalLoop=1` and a fixed end give their own style; else by `edgeStyle` and `curved`.
pub(in crate::model) fn kind_of(style: &Style, same_shape: bool, waypoints: usize, on_bottom: bool) -> Kind {
    let name = style.text(Key::EdgeStyle);
    if draws_nothing(style, same_shape, waypoints, on_bottom) || straight_between_fixed(style, same_shape, waypoints) {
        return Kind::Straight;
    }
    // A shape's connector to itself is a loop with one waypoint too, but where `orthogonalLoop=1` and a fixed end give it its own style (S-R65 point 2).
    let own_route =
        style.own_value("orthogonalLoop") == Some("1") && (is_fixed(style, Key::ExitX, Key::ExitY) || is_fixed(style, Key::EntryX, Key::EntryY));
    let looped = same_shape && waypoints < 2 && !own_route;
    if name == Some("loopEdgeStyle") || looped {
        return Kind::Loop;
    }
    // With `noEdgeStyle=1` the connector has no edge style, whatever it names (S-R65 point 2).
    let right_angle = name.is_some_and(is_right_angle) && has_edge_style(style);
    match (style.flag(Key::Curved), right_angle) {
        (true, ra) => Kind::Curved { right_angle: ra },
        (false, true) => Kind::RightAngle,
        (false, false) => Kind::Straight,
    }
}

/// Whether the edge style that `style` names is in force: with `noEdgeStyle=1` the connector has none.
pub(in crate::model) fn has_edge_style(style: &Style) -> bool {
    style.own_value("noEdgeStyle") != Some("1")
}

/// Whether draw.io reads the waypoints of a connector of `style`: never those of one whose entity-relation style is in force.
pub(in crate::model) fn reads_waypoints(style: &Style) -> bool {
    style.text(Key::EdgeStyle) != Some("entityRelationEdgeStyle") || !has_edge_style(style)
}

/// Whether the engine routes the connector at import: a right-angle route, or a curve over one, with no waypoint.
pub(in crate::model) fn is_routed_by_engine(kind: Kind, waypoints: usize) -> bool {
    waypoints == 0 && matches!(kind, Kind::RightAngle | Kind::Curved { right_angle: true })
}

/// The axis a pair that bends begins along: the way out of a fixed source when it is the first pair, else the way into a fixed target (the last leg is along `arrive`, so the first is
/// the other) when it is the last, else the turn after the leg before it, else level (or upright with `elbow=vertical`).
fn lead_of(first: bool, last: bool, depart: Option<Axis>, arrive: Option<Axis>, before: Option<Axis>, upright_first: bool) -> Axis {
    let by_rule = if first && depart.is_some() {
        depart
    } else if last && arrive.is_some() {
        arrive.map(Axis::other)
    } else {
        before.map(Axis::other)
    };
    by_rule.unwrap_or(if upright_first { Axis::Upright } else { Axis::Level })
}

/// The route through `points` (the begin, the waypoints and the end) by right angles: see the module's rules. `depart` is the axis the first leg must start along when the source is
/// fixed on a side, `arrive` the axis the last leg must end along when the target is, and `upright_first` is `elbow=vertical`.
pub(in crate::model) fn right_angle(points: &[Pt], depart: Option<Axis>, arrive: Option<Axis>, upright_first: bool) -> Vec<Pt> {
    let mut out = Vec::with_capacity(points.len().saturating_mul(2));
    let Some(first) = points.first() else { return out };
    out.push(*first);
    let pairs = points.len().saturating_sub(1);
    let mut before: Option<Axis> = None;
    for i in 0..pairs {
        let (Some(a), Some(b)) = (points.get(i), points.get(i + 1)) else { break };
        let level = (a.y - b.y).abs() < SAME;
        let upright = (a.x - b.x).abs() < SAME;
        match (level, upright) {
            (true, true) => {}
            (true, false) => before = Some(Axis::Level),
            (false, true) => before = Some(Axis::Upright),
            (false, false) => {
                let lead = lead_of(i == 0, i + 1 == pairs, depart, arrive, before, upright_first);
                out.push(match lead {
                    Axis::Level => Pt { x: b.x, y: a.y },
                    Axis::Upright => Pt { x: a.x, y: b.y },
                });
                before = Some(lead.other());
            }
        }
        out.push(*b);
    }
    out
}

/// The loop from `begin` to `end`: out to the right of both by [`LOOP_OUT`] px, along, and back.
pub(in crate::model) fn loop_route(begin: Pt, end: Pt) -> Vec<Pt> {
    let x = begin.x.max(end.x) + LOOP_OUT;
    vec![begin, Pt { x, y: begin.y }, Pt { x, y: end.y }, end]
}

/// A route of points in the connector's own frame (inches), as the rows of its `Geometry` section, numbered from 1. `Straight` and `RightAngle` routes are a `MoveTo` and a `LineTo` for
/// each point after the first; a curve is the cubic, a `MoveTo` and one `NURBSTo` of degree 3; a route that gives fewer than three control points is a line either way.
/// `follow_width` makes the last row's `X` the formula `Width*1`, as a route set by hand has it, so that its end stays on the connector's end when the ends move.
pub(in crate::model) fn rows(
    forms: &mut Forms<'_>,
    local: &[Local],
    curved: bool,
    follow_width: bool,
) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    if curved {
        let control = control_points(local);
        return if control.len() >= 3 { spline_rows(forms, &control, follow_width) } else { line_rows(forms, &control, follow_width) };
    }
    line_rows(forms, local, follow_width)
}

/// The rows of a straight route, numbered from 1: a `MoveTo` and a `LineTo` for each point after the first.
fn line_rows(forms: &mut Forms<'_>, points: &[Local], follow_width: bool) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    let mut out = Vec::with_capacity(points.len());
    let last = points.len().saturating_sub(1);
    for (i, p) in points.iter().enumerate() {
        let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let x = if follow_width && i == last && i > 0 { forms.length("Width*1", p.0)? } else { Cell::inches(p.0) };
        out.push(Row::indexed(ix, Some(if i == 0 { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", Cell::inches(p.1))]));
    }
    Ok(out)
}

/// The rows of a cubic spline along `control`, numbered from 1: a `MoveTo` to the first control point and one `NURBSTo` of degree 3 to the last, with the control points between
/// in its constructor.
fn spline_rows(forms: &mut Forms<'_>, control: &[Local], follow_width: bool) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    let mut out = Vec::with_capacity(2);
    let (Some(first), Some(to)) = (control.first(), control.last()) else { return Ok(out) };
    out.push(Row::indexed(1, Some("MoveTo"), vec![("X", Cell::inches(first.0)), ("Y", Cell::inches(first.1))]));
    let knots = knots(control);
    let knot = |place: usize| knots.get(place).copied().unwrap_or(0.0);
    let n = control.len();
    let mut text = format!("NURBS({},3,1,1", Value::number9(knot(n)).text());
    for (place, p) in control.iter().enumerate().skip(1).take(n.saturating_sub(2)) {
        text.push_str(&format!(",{},{},{},1", Value::number9(p.0).text(), Value::number9(p.1).text(), Value::number9(knot(place)).text()));
    }
    text.push(')');
    let e = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&text)).with_unit("NURBS");
    let x = if follow_width { forms.length("Width*1", to.0)? } else { Cell::inches(to.0) };
    out.push(Row::indexed(
        2,
        Some("NURBSTo"),
        vec![
            ("X", x),
            ("Y", Cell::inches(to.1)),
            ("A", Cell::number(knot(n.saturating_sub(1)))),
            ("B", Cell::number(1.0)),
            ("C", Cell::number(knot(0))),
            ("D", Cell::number(1.0)),
            ("E", e),
        ],
    ));
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/route/tests.rs"]
mod tests;
