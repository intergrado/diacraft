//! The parts seen from above and from the end: their outlines, strokes and boxes. `J` is on the axis of the end that looks at the reader or
//! away. Such an end has no direction, and stands at `J`; the figure of each part gives its ends.
//!
//! The rows a figure reads are those of its side view, and for an arm two more ([`meeting`]): `Meet`, how far along the arm its side meets the circle of
//! the run's hub, and `Bulge`, the bow of each of the two arcs round the rest of that circle.

use super::figure::Look;
use super::path::{At, End, Length, Step, line, strokes};

/// The cosine and the sine of 20 degrees: how far a bolt slot of a flange goes up and down from the middle.
const COS_20: f64 = 0.939_692_620_785_908_4;
const SIN_20: f64 = 0.342_020_143_325_668_7;

/// The arm a view from above shows: the rows of how far the socket bottom of its end is, of its pipe's and its hub's outside, and of the depth of its
/// socket.
pub(super) struct Arm {
    pub reach: &'static str,
    pub pipe: &'static str,
    pub hub: &'static str,
    pub socket: &'static str,
}

/// The rows of an arm whose pipe's outside the row `pipe` holds: where it meets the run's hub, and the bow round the rest of the hub.
pub(super) fn meeting(pipe: &'static str) -> Vec<(&'static str, String)> {
    vec![("Meet", format!("SQRT((User.H*0.5)^2-(User.{pipe}*0.5)^2)")), ("Bulge", format!("User.H*0.5*(1-SIN(ASIN(User.{pipe}/User.H)*0.5))"))]
}

/// Half of the measure `row`.
fn half(row: &'static str) -> Length {
    Length::of(row) * 0.5
}

/// The circle of the radius `radius` about `J`, as two half turns.
fn circle(radius: Length) -> Vec<Step> {
    let right: At = (radius.clone(), Length::ZERO);
    let left: At = (-radius.clone(), Length::ZERO);
    vec![Step::Mv(right.clone()), Step::Arc { to: left, bow: radius.clone() }, Step::Arc { to: right, bow: radius }]
}

/// The places of an arm from where it leaves the hub below, round its socket, to where it meets the hub again above.
fn arm_places(arm: &Arm) -> [At; 7] {
    let (end, face) = (Length::of(arm.reach), Length::of(arm.reach) + Length::of(arm.socket));
    let (pipe, hub, meet) = (half(arm.pipe), half(arm.hub), Length::of("Meet"));
    [
        (end.clone(), -pipe.clone()),
        (end.clone(), -hub.clone()),
        (face.clone(), -hub.clone()),
        (face, hub.clone()),
        (end.clone(), hub),
        (end, pipe.clone()),
        (meet, pipe),
    ]
}

/// The stroke across the arm where its socket begins.
fn collar(arm: &Arm, way: f64) -> (At, At) {
    let across = Length::of(arm.reach) * way;
    ((across.clone(), -half(arm.hub)), (across, half(arm.hub)))
}

/// How far up and down a view with arms goes: the run's hub, or the arm's where that is wider.
fn tall(arm: &Arm) -> String {
    if arm.hub == "H" { half("H").alone() } else { format!("MAX({},{})", half("H").alone(), half(arm.hub).alone()) }
}

/// One arm and the rest of the run's hub, with the run's pipe in it.
pub(super) fn one_arm(arm: &Arm, ends: Vec<End>) -> Look {
    let hub = half("H");
    let start: At = (Length::of("Meet"), -half(arm.pipe));
    let mut outline = vec![Step::Mv(start.clone())];
    outline.extend(line(arm_places(arm)));
    outline.push(Step::Arc { to: (-hub.clone(), Length::ZERO), bow: Length::of("Bulge") });
    outline.push(Step::Arc { to: start, bow: Length::of("Bulge") });
    let mut across = strokes([collar(arm, 1.0)]);
    across.extend(circle(half("D")));
    Look { reach: [hub.alone(), tall(arm), (Length::of(arm.reach) + Length::of(arm.socket)).alone(), tall(arm)], outline, strokes: across, ends }
}

/// An arm on each side, with the run's pipe between them.
pub(super) fn two_arms(arm: &Arm, ends: Vec<End>) -> Look {
    let (pipe, meet) = (half(arm.pipe), Length::of("Meet"));
    // The bow of the arc over the two places where the arms meet the hub.
    let over = half("H") - pipe.clone();
    let start: At = (meet.clone(), -pipe.clone());
    let mut outline = vec![Step::Mv(start.clone())];
    outline.extend(line(arm_places(arm)));
    outline.push(Step::Arc { to: (-meet, pipe), bow: over.clone() });
    // The other arm is this one turned half round.
    outline.extend(line(arm_places(arm).map(|(x, y)| (-x, -y))));
    outline.push(Step::Arc { to: start, bow: over });
    let mut across = strokes([collar(arm, 1.0), collar(arm, -1.0)]);
    across.extend(circle(half("D")));
    let face = (Length::of(arm.reach) + Length::of(arm.socket)).alone();
    Look { reach: [face.clone(), tall(arm), face, tall(arm)], outline, strokes: across, ends }
}

/// A test tee from above: its arm ends in the head of the plug (rows `A`, `E` and `P`).
pub(super) fn plugged(ends: Vec<End>) -> Look {
    let (hub, pipe, meet, head) = (half("H"), half("D"), Length::of("Meet"), Length::of("P"));
    let (face, out) = (Length::of("A"), Length::of("A") + Length::of("E"));
    let start: At = (meet.clone(), -pipe.clone());
    let mut outline = vec![Step::Mv(start.clone())];
    outline.extend(line([
        (face.clone(), -pipe.clone()),
        (face.clone(), -head.clone()),
        (out.clone(), -head.clone()),
        (out.clone(), head.clone()),
        (face.clone(), head.clone()),
        (face.clone(), pipe.clone()),
        (meet, pipe.clone()),
    ]));
    outline.push(Step::Arc { to: (-hub.clone(), Length::ZERO), bow: Length::of("Bulge") });
    outline.push(Step::Arc { to: start, bow: Length::of("Bulge") });
    let mut across = strokes([((face.clone(), -head.clone()), (face, head))]);
    across.extend(circle(pipe));
    Look { reach: [hub.alone(), hub.alone(), out.alone(), hub.alone()], outline, strokes: across, ends }
}

/// A bend whose inlet looks away from the reader: the outlet's arm, and the round back of the bend (rows `A`, `D`, `H` and `S`).
pub(super) fn away(ends: Vec<End>) -> Look {
    let (hub, pipe) = (half("H"), half("D"));
    let (end, face) = (Length::of("A"), Length::of("A") + Length::of("S"));
    let start: At = (Length::ZERO, -pipe.clone());
    let mut outline = vec![Step::Mv(start.clone())];
    outline.extend(line([
        (end.clone(), -pipe.clone()),
        (end.clone(), -hub.clone()),
        (face.clone(), -hub.clone()),
        (face.clone(), hub.clone()),
        (end.clone(), hub.clone()),
        (end.clone(), pipe.clone()),
        (Length::ZERO, pipe.clone()),
    ]));
    outline.push(Step::Arc { to: start, bow: pipe.clone() });
    Look {
        reach: [pipe.alone(), hub.alone(), face.alone(), hub.alone()],
        outline,
        strokes: strokes([((end.clone(), -hub.clone()), (end, hub))]),
        ends,
    }
}

/// A bolt slot of a flange on the side `way`, between the radii the rows `SlotIn` and `SlotOut` hold.
fn slot(way: f64) -> Vec<Step> {
    let at = |row: &'static str, up: f64| -> At { (Length::of(row) * (way * COS_20), Length::of(row) * (up * SIN_20)) };
    // The bow of an arc of 40 degrees, out from the middle for the outer side and back in for the inner one.
    let bow = |row: &'static str| Length::of(row) * (way * (1.0 - COS_20));
    vec![
        Step::Mv(at("SlotIn", -1.0)),
        Step::Ln(at("SlotOut", -1.0)),
        Step::Arc { to: at("SlotOut", 1.0), bow: bow("SlotOut") },
        Step::Ln(at("SlotIn", 1.0)),
        Step::Arc { to: at("SlotIn", -1.0), bow: -bow("SlotIn") },
    ]
}

/// A closet flange from above (rows `Rim`, `Bore`, `SlotIn` and `SlotOut`): its plate, its bore and the two slots of the bolts.
pub(super) fn flange(ends: Vec<End>) -> Look {
    let rim = Length::of("Rim");
    let mut across = circle(Length::of("Bore"));
    across.extend(slot(1.0));
    across.extend(slot(-1.0));
    let reach = rim.alone();
    Look { reach: [reach.clone(), reach.clone(), reach.clone(), reach], outline: circle(rim), strokes: across, ends }
}

/// A cleanout from its end (rows `D`, `H` and `P`): the hub, the pipe in it and the square head of the plug.
pub(super) fn plug_end(ends: Vec<End>) -> Look {
    let (hub, head) = (half("H"), Length::of("P"));
    let corner = |x: f64, y: f64| -> At { (head.clone() * x, head.clone() * y) };
    let mut across = circle(half("D"));
    across.push(Step::Mv(corner(-1.0, -1.0)));
    across.extend(line([corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0), corner(-1.0, -1.0)]));
    let reach = hub.alone();
    Look { reach: [reach.clone(), reach.clone(), reach.clone(), reach], outline: circle(hub), strokes: across, ends }
}
