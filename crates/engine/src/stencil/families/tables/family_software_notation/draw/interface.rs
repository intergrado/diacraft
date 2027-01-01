//! The interface figure of UML Component and Deployment: a small square foot at the middle of the bottom edge, a stem from it and a ball (provided) or a socket (required) at
//! the stem's head. The Angle of Interface handle says which way the head lies: the figure turns about the foot toward the handle, and stands upright while the handle is on the foot, where the master
//! puts it.

use super::forms::rect;
use crate::stencil::family_general::figure::{E, Path, Pen, UserValue, f, mm, w};

/// The width and height of the foot, in millimetres of the master's paper.
const FOOT_MM: f64 = 2.0;

/// The `User` row that holds the turn of the figure, in radians anticlockwise from upright.
const TURN_ROW: &str = "StemTurn";

/// The turn toward the handle (`Controls.Row_1`) as seen from the foot. A handle on the foot points nowhere, so the turn is 0.
const TURN: &str = "IF(ABS(Width*0.5-Controls.Row_1)+ABS(Controls.Row_1.Y)<0.000001,0,ATAN2(Width*0.5-Controls.Row_1,Controls.Row_1.Y))";

/// The place `u` across and `v` up from the foot of the upright figure (formulas of the shape), where the turn puts it.
fn turned(u: &str, v: &str) -> (E, E) {
    let x = format!("Width*0.5+({u})*COS(User.{TURN_ROW})-({v})*SIN(User.{TURN_ROW})");
    let y = format!("({u})*SIN(User.{TURN_ROW})+({v})*COS(User.{TURN_ROW})");
    (f(x), f(y))
}

/// Draws the figure: `ball` for a provided interface, whose head is a ball, else the socket of a required one.
pub(super) fn draw(pen: &mut Pen, ball: bool) {
    pen.user(TURN_ROW, UserValue::Number(f(TURN)));
    // The unseen box is what an end glued to the whole shape meets. A turned figure leaves it, so it is left out and the end meets what is drawn.
    pen.path(rect().open().unlined().hidden_when(format!("ABS(User.{TURN_ROW})>0.000001")));
    let side = mm(FOOT_MM);
    let (left, right) = (format!("-{side}*0.5"), format!("{side}*0.5"));
    pen.path(Path::polygon(vec![turned(&left, "0"), turned(&right, "0"), turned(&right, &side), turned(&left, &side)]));
    let (foot_x, foot_y) = turned("0", &side);
    // The ball's low side is a ball's width under the top, the socket's only half of it.
    let (head_x, head_y) = turned("0", if ball { "Height-Width" } else { "Height-Width*0.5" });
    pen.path(Path::from(foot_x, foot_y).line(head_x, head_y).open());
    // The middle of the head: of the ball, and of the low side of the socket.
    let middle = turned("0", "Height-Width*0.5");
    if ball {
        pen.path(Path::ellipse(middle, w(0.5), w(0.5)).open());
    } else {
        let (from_x, from_y) = turned("-Width*0.5", "Height");
        pen.path(Path::from(from_x, from_y).arc(turned("Width*0.5", "Height"), middle, E::N(1.0)).open());
    }
}
