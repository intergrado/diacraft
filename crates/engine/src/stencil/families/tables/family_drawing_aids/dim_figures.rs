//! The figure of each kind of dimension (M18 of each, our own): what a dimension measures, by where its lines and its arrowheads stand.
//!
//! Every place is a formula of the shape's cells and its handles (M8), so that a moved end or handle reshapes the figure. No formula divides: the ends and the handles may stand in one
//! place. An arrowhead and the tail behind it keep their size on paper. A radial figure is laid along the line of its ends in the box of their run ([`link_frame::on_line`]), an angular
//! one about its vertex, the begin. The two uneven dimensions have a frame of their own, on which `own_frames` draws them, and the
//! baselines and the multi-ordinates a module of their own ([`dim_sets`]).

use super::build::{Figure, formula, number};
use super::line_frame::LineFrame;
use super::{dim_sets, looks, ordinate_leaders};
use crate::stencil::family_general::figure::{E, Path, Z, f, h, mm, own_inches, w};
use crate::stencil::hooks::dims::extension_line;
use crate::stencil::hooks::dims::form::{Form, LEVEL_WORDS, before_the_begin, before_the_left_end, block_size};
use crate::stencil::link_frame::{self, LONG};

/// `TextBkgnd` of a white ground: the number of the colour in the table and 1.
pub(super) const WHITE: f64 = 2.0;

/// How long the tail behind an arrowhead is that stands outside what it measures, in millimetres.
const TAIL: f64 = 4.0;

/// How far beyond its arc the middle of the number of an angle stands, in inches: 16 pt.
const BEYOND_ARC: f64 = 16.0 / 72.0;

/// Where a dimension's line stands above what it measures: its first handle.
const LEVEL: &str = "Controls.Row_1.Y";

/// How far from the begin the curve of a radius or a diameter is: as far as its handle.
pub(super) const CURVE: &str = "SQRT(Controls.Row_1^2+Controls.Row_1.Y^2)";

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
pub(super) fn stroke(points: &[(&str, &str)]) -> Path {
    let mut points = points.iter();
    let (x, y) = points.next().copied().unwrap_or(("0", "0"));
    points.fold(Path::from(f(x), f(y)), |path, (x, y)| path.line(f(*x), f(*y))).open()
}

/// A length of `n` inches on paper, as a formula.
pub(super) fn inches(n: f64) -> String {
    own_inches(n).text()
}

/// Draws the dimension `short`, the master's id within its stencil, in its `form`.
pub(super) fn draw(short: &str, form: Form, fig: &mut Figure) {
    fig.line_frame = LineFrame::of(short);
    match short {
        "horizontal" | "vertical" | "aligned-even" => straight(form, fig),
        "horizontal-outside" | "vertical-outside" | "aligned-out-even" => outside(form, fig),
        // The frame, the figure and the number of an uneven one are `own_frames`'s.
        "aligned-uneven" | "aligned-out-uneven" => fig.pen.set("TextBkgnd", number(WHITE)),
        "horizontal-baseline" | "vertical-baseline" => dim_sets::baseline(fig, form),
        "ordinate-horizontal" | "ordinate-vertical" => ordinate(form, fig),
        "ordinate-multi-horizontal" | "ordinate-multi-vertical" => dim_sets::ordinates(fig),
        "radius" | "radius-outside" | "arc-radius" | "diameter" | "diameter-outside" => radial(short, form, fig),
        "angle-center" | "angle-even" | "angle-uneven" => {
            legs(short, fig);
            arc_between(fig);
            number_beyond_the_arc(fig);
        }
        "angle-outside" => {
            legs(short, fig);
            arcs_outside(fig);
            number_beside_the_leg(fig);
        }
        _ => {}
    }
}

/// The block of a number: the place of its pin, its size, and where in it the pin is, each a formula; on a white ground.
pub(super) fn number_block(fig: &mut Figure, pin: [&str; 2], size: [String; 2], local: [&str; 2]) {
    let [wide, high] = size;
    let cells = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"];
    for (name, text) in cells.into_iter().zip([pin[0], pin[1], &wide, &high, local[0], local[1]]) {
        fig.pen.length(name, text);
    }
    fig.pen.set("TextBkgnd", number(WHITE));
}

/// Puts the first handle of a straight dimension at the end of its line, or at the begin where its place after a drop is there, and the second, which holds the number, on the line at `along`,
/// until a person drags it (M8, S-R12). `low` is the place of the handle in the height of the number's block.
fn number_at_its_handle(form: Form, fig: &mut Figure, along: E, low: &str) {
    let (out, up) = fig.places.first().copied().unwrap_or_default();
    fig.pen.handle_at(0, if out == 0.0 { Z } else { w(1.0) }, own_inches(up));
    fig.pen.handle_at(1, along, f(LEVEL));
    number_block(fig, ["Controls.Row_2", "Controls.Row_2.Y"], form.number_size(inches), ["TxtWidth*0.5", low]);
    if form.is_level() {
        fig.pen.set("TxtAngle", formula(LEVEL_WORDS));
    }
}

/// The two extension lines of a straight dimension, from its ends to the height of its line.
fn extension_lines(fig: &mut Figure) {
    let foot = fig.line_frame.map_or("0", LineFrame::foot_of_the_end);
    for (end, foot, other_alone) in [("0", "0", "End only"), ("Width", foot, "Begin only")] {
        fig.pen.path(extension_line(stroke(&[(end, foot), (end, LEVEL)]), other_alone));
    }
}

/// Two extension lines and the dimension line between them at the height of the first handle, with its ends inside, and the number at the middle of the line.
fn straight(form: Form, fig: &mut Figure) {
    number_at_its_handle(form, fig, w(0.5), &form.number_low("TxtHeight", inches));
    extension_lines(fig);
    fig.pen.path(stroke(&[("0", LEVEL), ("Width", LEVEL)]));
    fig.pen.path(form.line_end(["0", LEVEL], -1.0, mm));
    fig.pen.path(form.line_end(["Width", LEVEL], 1.0, mm));
}

/// Two extension lines, and a line end outside each that points in, on its tail. Nothing stands between them, and the number stands before the begin, or before the
/// left or the lower end of one that measures along the page.
fn outside(form: Form, fig: &mut Figure) {
    let turns = fig.line_frame.is_none_or(|frame| frame == LineFrame::Turns);
    number_at_its_handle(form, fig, f(if turns { before_the_begin(inches) } else { before_the_left_end(inches) }), "TxtHeight*0.5");
    let tail = mm(TAIL);
    extension_lines(fig);
    fig.pen.path(stroke(&[(&format!("-{tail}"), LEVEL), ("0", LEVEL)]));
    fig.pen.path(stroke(&[(&format!("Width+{tail}"), LEVEL), ("Width", LEVEL)]));
    fig.pen.path(form.line_end(["0", LEVEL], 1.0, mm));
    fig.pen.path(form.line_end(["Width", LEVEL], -1.0, mm));
}

/// A leader from the value, which stands at the first handle, to the end. It goes square to the height of the second handle, half way between the two, along to the end, and square again; while the
/// first handle stands over the end it is straight.
fn ordinate(form: Form, fig: &mut Figure) {
    const VALUE: &str = "Controls.Row_1";
    const BEND: &str = "Controls.Row_2.Y";
    let up = fig.places.first().map_or(0.0, |(_, up)| *up);
    let end = fig.line_frame.map_or("0", LineFrame::foot_of_the_end);
    let short = mm(ordinate_leaders::SHORT);
    fig.pen.handle_at(0, w(1.0), own_inches(up));
    fig.pen.handle_at(1, w(1.0), f(format!("({LEVEL}+{end})*0.5")));
    let edge = ordinate_leaders::edge_at_the_leader("", "TxtWidth", end, LEVEL);
    number_block(fig, [VALUE, LEVEL], form.number_size(inches), [&edge, "TxtHeight*0.5"]);
    fig.pen.path(ordinate_leaders::leader(&[(VALUE, LEVEL), (VALUE, BEND), ("Width", BEND)], ["Width", end], LEVEL, &short));
}

/// A radius or a diameter, along the line from the begin, its center, to the end, which carries the number. The curve it measures to goes through the handle (our own look): what marks
/// the curve stands as far from the begin as the handle, on the line to the end.
fn radial(short: &str, form: Form, fig: &mut Figure) {
    number_beyond_the_corner(form, fig);
    // The line goes on to the end, or to the curve where that is farther out.
    let out = format!("MAX({LONG},{CURVE})");
    match short {
        "radius" => {
            center_cross(fig);
            fig.pen.path(looks::run_stroke(&[("0", "0"), (&out, "0")]));
            level_piece(form, fig);
            fig.pen.path(on_the_curve(1.0, 1.0));
        }
        "radius-outside" => {
            center_cross(fig);
            // From the curve outward, then level to the side the leader comes from: the shoulder at its outer end.
            let (tip_x, tip_y) = link_frame::on_line(CURVE, "0");
            let (x, y) = link_frame::on_line(&past_the_curve(2.0), "0");
            let shoulder = format!("{x}+IF(Width<0,-1,1)*{}", mm(TAIL));
            fig.pen.path(stroke(&[(&tip_x, &tip_y), (&x, &y), (&shoulder, &y)]));
            fig.pen.path(on_the_curve(1.0, -1.0));
        }
        "arc-radius" => {
            fig.pen.path(looks::run_stroke(&[("0", "0"), (&out, "0")]));
            fig.pen.path(on_the_curve(1.0, 1.0));
            // A piece of the arc, 15 degrees to each side of the arrowhead's point.
            let on_arc = |side: &str| link_frame::on_line(&format!("{CURVE}*COS(15 deg)"), &format!("{side}{CURVE}*SIN(15 deg)"));
            let [from, tip, to] = [on_arc("-"), link_frame::on_line(CURVE, "0"), on_arc("")].map(|(x, y)| (f(x), f(y)));
            fig.pen.path(Path::from(from.0, from.1).arc(to, tip, E::N(1.0)).open());
        }
        "diameter" => {
            center_cross(fig);
            fig.pen.path(looks::run_stroke(&[(&format!("-{CURVE}"), "0"), (&out, "0")]));
            level_piece(form, fig);
            fig.pen.path(on_the_curve(-1.0, 1.0));
            fig.pen.path(on_the_curve(1.0, 1.0));
        }
        _ => {
            fig.pen.path(looks::run_stroke(&[(&format!("-({CURVE}+{})", mm(TAIL)), "0"), (&format!("-{CURVE}"), "0")]));
            fig.pen.path(looks::run_stroke(&[(&past_the_curve(TAIL), "0"), (CURVE, "0")]));
            fig.pen.path(on_the_curve(-1.0, -1.0));
            fig.pen.path(on_the_curve(1.0, -1.0));
        }
    }
}

/// The place along the line of the end of a leader that comes from outside the curve: the shape's end, and at least `least` millimetres past the curve.
fn past_the_curve(least: f64) -> String {
    format!("MAX({LONG},{CURVE}+{})", mm(least))
}

/// The arrowhead whose point is on the curve that a radius or a diameter measures to: on the side of the end or on the other one (`side` 1 or -1), pointing out from the center or in from outside
/// (`way` 1 or -1).
fn on_the_curve(side: f64, way: f64) -> Path {
    let place = |out: &str| if side > 0.0 { out.to_owned() } else { format!("-({out})") };
    let back = format!("{CURVE}{}{}", if way > 0.0 { "-" } else { "+" }, mm(2.0));
    looks::run_arrowhead(&place(CURVE), &place(&back), "0")
}

/// The place across the box where the number of a radius or a diameter starts: 5 mm, or 0.25 in on a US page, past the end on the side that the line runs to.
fn start_of_the_number(form: Form) -> String {
    format!("Width+IF(Width<0,-1,1)*{}", form.pick(mm(5.0), inches(0.25)))
}

/// The number of a radius or a diameter, its middle as high as the end.
fn number_beyond_the_corner(form: Form, fig: &mut Figure) {
    let start = start_of_the_number(form);
    number_block(fig, [&start, "Height"], block_size(0.3254, inches), ["IF(Width<0,TxtWidth,0)", "TxtHeight*0.5"]);
}

/// The level piece that leads from the end of the line of a radius or a diameter to its number.
fn level_piece(form: Form, fig: &mut Figure) {
    fig.pen.path(stroke(&[("Width", "Height"), (&start_of_the_number(form), "Height")]));
}

/// A small upright cross at the begin, the center of a radius or a diameter.
fn center_cross(fig: &mut Figure) {
    let (arm, back) = (mm(1.5), format!("-{}", mm(1.5)));
    fig.pen.path(stroke(&[(&back, "0"), (&arm, "0")]));
    fig.pen.path(stroke(&[("0", &back), ("0", &arm)]));
}

/// The place `out` from the vertex of an angle in the direction `turn` (radians).
fn polar(out: &str, turn: &str) -> (E, E) {
    (f(format!("({out})*COS({turn})")), f(format!("Height*0.5+({out})*SIN({turn})")))
}

/// The two legs of an angle from its vertex, its extension lines: the first along the line of the ends and the second to the first handle. Of the center form they reach the arc and what they
/// measure; of the even and the outside form a tenth past the arc; of the uneven form the second is half as long again, and longer where its handle stands farther out.
fn legs(short: &str, fig: &mut Figure) {
    let handle = "SQRT(Controls.Row_1^2+(Controls.Row_1.Y-Height*0.5)^2)";
    let past = format!("{RADIUS}*1.1");
    let (first, second) = match short {
        "angle-center" => (format!("MAX({RADIUS},Width)"), format!("MAX({RADIUS},{handle})")),
        "angle-uneven" => (past, format!("MAX({RADIUS}*1.5,{handle})")),
        _ => (past.clone(), past),
    };
    for (long, turn, other_alone) in [(first, "0", "2nd extension only"), (second, TURN, "1st extension only")] {
        let (x, y) = polar(&long, turn);
        fig.pen.path(extension_line(Path::from(Z, h(0.5)).line(x, y).open(), other_alone));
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

/// The number of an angle at its second handle: on the line that halves the angle, beyond the arc, until a person drags it. The connection point is there too, and stays.
fn number_beyond_the_arc(fig: &mut Figure) {
    let (x, y) = polar(&format!("{RADIUS}+{}", inches(BEYOND_ARC)), HALF_TURN);
    fig.pen.point_at(0, x.clone(), y.clone());
    number_of_an_angle(fig, x, y);
}

/// The number of an angle outside its legs at its second handle: beside the second leg, past the tail of its arc, as high as the end of the arc. The connection point is between the legs, on the
/// line that halves the angle, as far out as the arc.
fn number_beside_the_leg(fig: &mut Figure) {
    let (x, y) = polar(RADIUS, HALF_TURN);
    fig.pen.point_at(0, x, y);
    let (out, aside) = (format!("({RADIUS}-{})", inches(0.0062)), format!("(TxtWidth+{})", inches(0.1109)));
    let x = format!("{out}*COS({TURN})-{aside}*SIN({TURN})");
    let y = format!("Height*0.5+{out}*SIN({TURN})+{aside}*COS({TURN})");
    number_of_an_angle(fig, f(x), f(y));
}

fn number_of_an_angle(fig: &mut Figure, x: E, y: E) {
    fig.pen.handle_at(1, x, y);
    number_block(fig, ["Controls.Row_2", "Controls.Row_2.Y"], block_size(0.2736, inches), ["TxtWidth*0.5", "TxtHeight*0.5"]);
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_drawing_aids/dim_figures/tests.rs"]
mod tests;
