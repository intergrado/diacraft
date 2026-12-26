//! The figure of each kind of dimension (M18 of each, our own): what a dimension measures, by where its lines and its arrowheads stand.
//!
//! Every place is a formula of the shape's cells and its handles (M8), so that a moved end or handle reshapes the figure. No formula divides: the ends and the handles may stand in one
//! place. An arrowhead and the tail behind it keep their size on paper. A radial figure is laid along the line of its ends in the box of their run ([`link_frame::on_line`]), an angular
//! one about its vertex, the begin. The two uneven dimensions have a frame of their own, on which `own_frames` draws them.

use super::build::Figure;
use super::looks;
use crate::stencil::family_general::figure::{E, Path, Z, f, h, mm};
use crate::stencil::link_frame::{self, LONG};

/// How long the tail behind an arrowhead is that stands outside what it measures, in millimetres.
const TAIL: f64 = 4.0;

/// Where a dimension's line stands above what it measures: its first handle.
const LEVEL: &str = "Controls.Row_1.Y";

/// The radius of an angle's arc: how far out its third handle stands.
const RADIUS: &str = "ABS(Controls.Row_3)";

/// The angle between the legs in radians, by the row that its value reads, so that the arc and the value agree.
const TURN: &str = "User.AngleValue*PI()/180";

/// Half of [`TURN`].
const HALF_TURN: &str = "User.AngleValue*PI()/360";

/// The angle of the arc that is as long as an arrowhead's tail, for any radius and for none.
fn tail_turn() -> String {
    format!("ATAN2({},{RADIUS})", mm(TAIL))
}

/// A stroke through `points`, formulas of the shape's own frame.
fn stroke(points: &[(&str, &str)]) -> Path {
    let mut points = points.iter();
    let (x, y) = points.next().copied().unwrap_or(("0", "0"));
    points.fold(Path::from(f(x), f(y)), |path, (x, y)| path.line(f(*x), f(*y))).open()
}

/// Draws the dimension `short`, the master's id within its stencil.
pub(super) fn draw(short: &str, fig: &mut Figure) {
    match short {
        "horizontal-outside" | "vertical-outside" | "aligned-out-even" | "aligned-out-uneven" => outside(fig),
        "horizontal-baseline" | "vertical-baseline" => baseline(fig),
        "ordinate-horizontal" | "ordinate-vertical" => ordinate(fig),
        "ordinate-multi-horizontal" => ordinates(fig, true),
        "ordinate-multi-vertical" => ordinates(fig, false),
        "radius" | "radius-outside" | "arc-radius" | "diameter-outside" => radial(short, fig),
        "angle-center" | "angle-even" | "angle-uneven" => {
            legs(short, fig);
            arc_between(fig);
        }
        "angle-outside" => {
            legs(short, fig);
            arcs_outside(fig);
        }
        "diameter" => looks::run_dimension_line(fig),
        _ if fig.pen.facts.one_d() => looks::dimension_line(fig),
        _ => {}
    }
}

/// Two extension lines, and an arrowhead outside each that points in, on its tail. Nothing stands between them but the value.
fn outside(fig: &mut Figure) {
    let tail = mm(TAIL);
    for end in ["0", "Width"] {
        fig.pen.path(stroke(&[(end, "0"), (end, LEVEL)]));
    }
    fig.pen.path(stroke(&[(&format!("-{tail}"), LEVEL), ("0", LEVEL)]));
    fig.pen.path(stroke(&[(&format!("Width+{tail}"), LEVEL), ("Width", LEVEL)]));
    looks::arrowhead(fig, "0", LEVEL, 1.0);
    looks::arrowhead(fig, "Width", LEVEL, -1.0);
}

/// One extension line at the begin, and over it four dimension lines, each to its own end: the shape's end, and the first three handles. The fourth handle lifts the stack; the fifth
/// stands one step of it above the box. The extension line of a handle starts at the first line and not at the handle, since the value stands there on a drop.
fn baseline(fig: &mut Figure) {
    let first = "Controls.Row_4.Y";
    let level = |line: usize| if line == 0 { first.to_owned() } else { format!("{first}+(Controls.Row_5.Y-Height)*{line}") };
    let ends = ["Width", "Controls.Row_1", "Controls.Row_2", "Controls.Row_3"];
    fig.pen.path(stroke(&[("0", "0"), ("0", &level(3))]));
    fig.pen.path(stroke(&[("Width", "0"), ("Width", first)]));
    for (line, end) in ends.iter().enumerate().skip(1) {
        fig.pen.path(stroke(&[(end, first), (end, &level(line))]));
    }
    for (line, end) in ends.iter().enumerate() {
        let at = level(line);
        fig.pen.path(stroke(&[("0", &at), (end, &at)]));
        // A handle may stand on the other side of the begin, and the arrowheads turn with it.
        let back = if line == 0 { mm(2.0) } else { format!("IF({end}<0,-1,1)*{}", mm(2.0)) };
        let (up, down) = (format!("{at}+{}", mm(0.6)), format!("{at}-{}", mm(0.6)));
        fig.pen.path(stroke(&[(&back, &up), ("0", &at), (&back, &down)]));
        let back = format!("{end}-{back}");
        fig.pen.path(stroke(&[(&back, &up), (end, &at), (&back, &down)]));
    }
}

/// A leader from the begin to the value over the end, with one bend: the first handle is the value's height and the second the bend's.
fn ordinate(fig: &mut Figure) {
    fig.pen.path(stroke(&[("0", "0"), ("Width", "Controls.Row_2.Y"), ("Width", LEVEL)]));
}

/// Four leaders from one baseline, each along it to its own point and there with one bend up to the values, whose height is the fourth handle's. The points are the end and the first
/// three handles. Where the values stand over the middle of the line (`over`), a leader under them stops short of them.
fn ordinates(fig: &mut Figure, over: bool) {
    let values = "Controls.Row_4.Y";
    let short = mm(1.5);
    for (x, y) in
        [("Width", "0"), ("Controls.Row_1", "Controls.Row_1.Y"), ("Controls.Row_2", "Controls.Row_2.Y"), ("Controls.Row_3", "Controls.Row_3.Y")]
    {
        let top =
            if over { format!("IF(AND(ABS({x}-Width*0.5)<TxtWidth*0.5+{},{values}>{short}),{short},{values})", mm(0.5)) } else { values.to_owned() };
        fig.pen.path(stroke(&[("0", "0"), (x, y), (x, &top)]));
    }
}

/// A radius or the arrowheads of a diameter, along the line from the begin to the end. The handle moves the line aside, as it does the line of a diameter, and two extension lines follow it.
fn radial(short: &str, fig: &mut Figure) {
    for end in ["0", LONG] {
        fig.pen.path(looks::run_stroke(&[(end, "0"), (end, LEVEL)]));
    }
    let (inside, outside) = (format!("{LONG}-{}", mm(2.0)), format!("{LONG}+{}", mm(2.0)));
    match short {
        "radius" => {
            center_cross(fig);
            fig.pen.path(looks::run_stroke(&[("0", LEVEL), (LONG, LEVEL)]));
            fig.pen.path(looks::run_arrowhead(LONG, &inside, LEVEL));
        }
        "radius-outside" => {
            center_cross(fig);
            // From the curve outward, then level to the side the leader comes from: the shoulder at its outer end.
            let (tip_x, tip_y) = link_frame::on_line(LONG, LEVEL);
            let (x, y) = link_frame::on_line(&format!("{LONG}+{}", mm(6.0)), LEVEL);
            let shoulder = format!("{x}+IF(Width<0,-1,1)*{}", mm(TAIL));
            fig.pen.path(stroke(&[(&tip_x, &tip_y), (&x, &y), (&shoulder, &y)]));
            fig.pen.path(looks::run_arrowhead(LONG, &outside, LEVEL));
        }
        "arc-radius" => {
            fig.pen.path(looks::run_stroke(&[("0", LEVEL), (LONG, LEVEL)]));
            fig.pen.path(looks::run_arrowhead(LONG, &inside, LEVEL));
            // A piece of the arc, 15 degrees to each side of the arrowhead's point.
            let on_arc = |side: &str| link_frame::on_line(&format!("{LONG}*COS(15 deg)"), &format!("{LEVEL}{side}{LONG}*SIN(15 deg)"));
            let [from, tip, to] = [on_arc("-"), link_frame::on_line(LONG, LEVEL), on_arc("+")].map(|(x, y)| (f(x), f(y)));
            fig.pen.path(Path::from(from.0, from.1).arc(to, tip, E::N(1.0)).open());
        }
        _ => {
            let (near, far) = (format!("-{}", mm(TAIL)), format!("{LONG}+{}", mm(TAIL)));
            fig.pen.path(looks::run_stroke(&[(&near, LEVEL), ("0", LEVEL)]));
            fig.pen.path(looks::run_stroke(&[(&far, LEVEL), (LONG, LEVEL)]));
            fig.pen.path(looks::run_arrowhead("0", &format!("-{}", mm(2.0)), LEVEL));
            fig.pen.path(looks::run_arrowhead(LONG, &outside, LEVEL));
        }
    }
}

/// A small upright cross at the begin, the center of a radius.
fn center_cross(fig: &mut Figure) {
    let (arm, back) = (mm(1.5), format!("-{}", mm(1.5)));
    fig.pen.path(stroke(&[(&back, "0"), (&arm, "0")]));
    fig.pen.path(stroke(&[("0", &back), ("0", &arm)]));
}

/// The place `out` from the vertex of an angle in the direction `turn` (radians).
fn polar(out: &str, turn: &str) -> (E, E) {
    (f(format!("({out})*COS({turn})")), f(format!("Height*0.5+({out})*SIN({turn})")))
}

/// The two legs of an angle from its vertex, the first along the line of the ends and the second to the first handle. Of the center form they reach the arc and what they measure; of the
/// even and the outside form a tenth past the arc; of the uneven form the second is half as long again, and longer where its handle stands farther out.
fn legs(short: &str, fig: &mut Figure) {
    let handle = "SQRT(Controls.Row_1^2+(Controls.Row_1.Y-Height*0.5)^2)";
    let past = format!("{RADIUS}*1.1");
    let (first, second) = match short {
        "angle-center" => (format!("MAX({RADIUS},Width)"), format!("MAX({RADIUS},{handle})")),
        "angle-uneven" => (past, format!("MAX({RADIUS}*1.5,{handle})")),
        _ => (past.clone(), past),
    };
    for (long, turn) in [(first, "0"), (second, TURN)] {
        let (x, y) = polar(&long, turn);
        fig.pen.path(Path::from(Z, h(0.5)).line(x, y).open());
    }
}

/// Adds a mark of an angle's arc, which has no room between legs that nearly meet.
fn on_the_arc(fig: &mut Figure, path: Path) {
    fig.pen.path(path.hidden_when("User.AngleValue<5"));
}

/// The arc of an angle from the direction `from` through `via` to `to`.
fn arc(from: &str, via: &str, to: &str) -> Path {
    let (x, y) = polar(RADIUS, from);
    Path::from(x, y).arc(polar(RADIUS, to), polar(RADIUS, via), E::N(1.0)).open()
}

/// An open arrowhead on an angle's arc with its point in the direction `turn`, pointing along the arc: `way` 1 anticlockwise, -1 clockwise.
fn arc_arrowhead(turn: &str, way: f64) -> Path {
    let (ahead, behind) = if way > 0.0 { ("+", "-") } else { ("-", "+") };
    let wing = |side: &str| {
        let ((x, y), back) = (polar(&format!("{RADIUS}{side}{}", mm(0.6)), turn), mm(2.0));
        (f(format!("{}{ahead}{back}*SIN({turn})", x.text())), f(format!("{}{behind}{back}*COS({turn})", y.text())))
    };
    let ((from_x, from_y), (tip_x, tip_y), (to_x, to_y)) = (wing("+"), polar(RADIUS, turn), wing("-"));
    Path::from(from_x, from_y).line(tip_x, tip_y).line(to_x, to_y).open()
}

/// The arc between the legs of an angle, with an arrowhead at each end.
fn arc_between(fig: &mut Figure) {
    on_the_arc(fig, arc("0", HALF_TURN, TURN));
    on_the_arc(fig, arc_arrowhead("0", -1.0));
    on_the_arc(fig, arc_arrowhead(TURN, 1.0));
}

/// The arc of an angle outside its legs: an arrowhead at each that points in along the arc, on its tail.
fn arcs_outside(fig: &mut Figure) {
    let tail = tail_turn();
    on_the_arc(fig, arc(&format!("-{tail}"), &format!("-{tail}/2"), "0"));
    on_the_arc(fig, arc(&format!("{TURN}+{tail}"), &format!("{TURN}+{tail}/2"), TURN));
    on_the_arc(fig, arc_arrowhead("0", 1.0));
    on_the_arc(fig, arc_arrowhead(TURN, -1.0));
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_drawing_aids/dim_figures/tests.rs"]
mod tests;
