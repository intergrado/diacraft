//! The figures that set a master apart from the one it would else be drawn as: the Start state's thick ring, the dashed outline of a view, the double line of a type and the two
//! linked boxes of a submachine state.
//!
//! What needs a fill or a line pattern of its own is a member of a group (the ring, the view's outline and band); what does not is the shape's own geometry.

use diacraft_doc::{Cell, Value};

use super::forms::{below_strip, below_top, level, rect, rounded};
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{E, Path, Pen, f, h, inked, mm, mm_member, painted, w};

/// The height of a state's name compartment, in millimetres of the master's paper (M18).
const NAME_MM: f64 = 7.9;

/// The band of a view and a type, in millimetres under the top edge.
const BAND_MM: f64 = 3.5;

/// How far under the band's line the second line of a type stands, in millimetres.
const SECOND_LINE_MM: f64 = 1.5;

/// Draws the master `id` where its figure is one of these; whether it did.
pub(super) fn draw(id: &str, pen: &mut Pen) -> bool {
    match id {
        "data-flow.start-state" => start_state(pen),
        "entity-relationship.view" | "object-relational.view" => view(pen),
        "object-relational.type" => type_box(pen),
        "uml-state.submachine-state" => submachine(pen),
        _ => return false,
    }
    true
}

/// The outer circle, and a ring of 0.12 of the width filled between two circles, its outer one a tenth in: the Change Thickness handle, at 0.1 of the width on drop, sets the
/// ring's width, held between 0.03 and 0.3.
fn start_state(pen: &mut Pen) {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let wide = format!("MIN(MAX({group}!Controls.Row_1/MAX({group}!Width,0.001)*1.2,0.03),0.3)");
    let circle = |share: &str| Path::ellipse((w(0.5), h(0.5)), f(format!("Width*{share}")), f(format!("Height*{share}"))).unlined();
    pen.member(painted("Circle", vec![Path::full_ellipse()]));
    pen.member(inked("Ring", vec![circle("0.4"), circle(&format!("(0.4-{wide})"))]));
}

/// A table with a dashed outline and its band under a solid line.
fn view(pen: &mut Pen) {
    let dashed = painted("Outline", vec![rect()]).cell("LinePattern", Cell::constant(Value::from_text("2")));
    pen.member(dashed);
    // A fixed length inside a member follows the group's drop scale.
    let under = f(format!("Height-{}", mm_member(BAND_MM)));
    pen.member(painted("Band", vec![level(E::N(0.0), w(1.0), under)]));
}

/// A box with two lines under its band.
fn type_box(pen: &mut Pen) {
    pen.path(rect());
    for under in [BAND_MM, BAND_MM + SECOND_LINE_MM] {
        pen.path(level(E::N(0.0), w(1.0), below_top(under)));
    }
}

/// A state whose body holds, at its lower right, two small rounded boxes joined by a line, 0.3 of the width together.
fn submachine(pen: &mut Pen) {
    // A state never draws a corner tighter than 3 mm.
    pen.path(rounded(&format!("MAX(Rounding,{})", mm(3.0))));
    pen.path(level(E::N(0.0), w(1.0), below_strip(NAME_MM)));
    let (low, high) = (0.08, 0.26);
    for left in [0.64, 0.82] {
        pen.path(small_box(left, left + 0.12, low, high));
    }
    pen.path(level(w(0.76), w(0.82), h((low + high) / 2.0)));
}

/// An open rounded box from share `x0` to `x1` of the width and `y0` to `y1` of the height, its corners quarter circles of a twentieth of the shorter side.
fn small_box(x0: f64, x1: f64, y0: f64, y1: f64) -> Path {
    const R: &str = "MIN(Width,Height)*0.05";
    let number = crate::stencil::number_text;
    let (left, right) = (format!("Width*{}", number(x0)), format!("Width*{}", number(x1)));
    let (low, high) = (format!("Height*{}", number(y0)), format!("Height*{}", number(y1)));
    // The middle of a quarter circle is (1 - sqrt(1/2)) radii in from its corner on each axis.
    let inset = format!("{R}*0.292893218813452");
    let at = |x: String, y: String| (f(x), f(y));
    let one = || E::N(1.0);
    Path::from(f(format!("{left}+{R}")), f(low.clone()))
        .line(f(format!("{right}-{R}")), f(low.clone()))
        .arc(at(right.clone(), format!("{low}+{R}")), at(format!("{right}-{inset}"), format!("{low}+{inset}")), one())
        .line(f(right.clone()), f(format!("{high}-{R}")))
        .arc(at(format!("{right}-{R}"), high.clone()), at(format!("{right}-{inset}"), format!("{high}-{inset}")), one())
        .line(f(format!("{left}+{R}")), f(high.clone()))
        .arc(at(left.clone(), format!("{high}-{R}")), at(format!("{left}+{inset}"), format!("{high}-{inset}")), one())
        .line(f(left.clone()), f(format!("{low}+{R}")))
        .arc(at(format!("{left}+{R}"), low.clone()), at(format!("{left}+{inset}"), format!("{low}+{inset}")), one())
        .open()
}
