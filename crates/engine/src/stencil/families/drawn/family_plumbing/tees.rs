//! The tees and the combination of a wye and a 1/8 bend: their outline, strokes, box and ends, and their view from above.

use std::f64::consts::FRAC_1_SQRT_2;

use super::figure::{Figure, Look, branch, hub, run};
use super::path::{At, End, Length, Step, line, mirrored, strokes};
use super::{sizes, views};
use crate::stencil::{Point, pt};

/// How the branch of a tee meets its run.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Meets {
    /// By a round corner below and a square one above: a sanitary tee.
    Swept,
    /// By square corners: a vent tee, whose run is twice its branch's distance.
    Square,
    /// By a round corner below and a long arc above: the combination.
    Long,
}

/// What makes a tee: the rows of its three distances, how its branch meets the run, and whether it has one on each side.
pub(super) struct Tee {
    /// Centre to the socket bottom of the branch.
    pub reach: &'static str,
    /// The run, from socket bottom to socket bottom; `None` for twice the branch's distance.
    pub run: Option<&'static str>,
    /// The lower socket bottom to the axis of the branch.
    pub lower: &'static str,
    pub meets: Meets,
    pub double: bool,
}

/// The box of a tee whose run and branches are of the place `at`, in inches: how far it goes from the crossing of the axes to the left, down, to the
/// right and up; and how far up the run's upper face is, which on a combination is below the top of the branch's socket.
const fn reach(tee: &Tee, at: usize) -> ([f64; 4], f64) {
    let (arm, lower, socket) = (sizes::inches(tee.reach, at), sizes::inches(tee.lower, at), sizes::inches("S", at));
    let half = sizes::inches("D", at) * 0.5 + sizes::inches("W", at);
    let run = match tee.run {
        Some(row) => sizes::inches(row, at),
        None => 2.0 * arm,
    };
    let head = run - lower + socket;
    ([if tee.double { arm + socket } else { half }, lower + socket, arm + socket, if head < half { half } else { head }], head)
}

/// The size of a tee whose run and branches are of the place `at`, in inches: what its box comes to.
pub(super) const fn size(tee: &Tee, at: usize) -> (f64, f64) {
    let ([left, down, right, up], _) = reach(tee, at);
    (left + right, down + up)
}

/// The ends of a tee at the place `at`, as shares of its box, the fourth being the left branch of a double one: what a listing and the window's
/// preview of a drop read.
pub(super) const fn places(tee: &Tee, at: usize) -> [Point; 4] {
    let ([left, down, right, up], head) = reach(tee, at);
    let (across, height) = (left / (left + right), down + up);
    let high = down / height;
    [pt(across, 0.0, 0.0, -1.0), pt(across, (down + head) / height, 0.0, 1.0), pt(1.0, high, 1.0, 0.0), pt(0.0, high, -1.0, 0.0)]
}

/// The way from the branch's upper side to the run's upper socket.
fn upper(tee: &Tee) -> Vec<Step> {
    let top = || Length::of("B") - Length::of("C");
    let corner = (Length::of("H") * 0.5, top());
    match tee.meets {
        Meets::Long => vec![Step::Arc { to: corner, bow: Length::of("Bow") }],
        Meets::Swept | Meets::Square => line([(Length::of("CornerX"), Length::of("CornerY")), (Length::of("CornerX"), top()), corner]),
    }
}

/// The right side, from the run's lower socket to its upper one.
fn right(tee: &Tee) -> Vec<Step> {
    let half_pipe = || Length::of("D") * 0.5;
    let (half_hub, half_branch, half_socket) = (|| Length::of("H") * 0.5, || Length::of("DM") * 0.5, || Length::of("HM") * 0.5);
    let bottom = || -Length::of("C");
    let (arm, face) = (|| Length::of("A"), || Length::of("A") + Length::of("SM"));
    let mut steps = line([(half_hub(), bottom()), (half_pipe(), bottom())]);
    if tee.meets == Meets::Square {
        steps.push(Step::Ln((half_pipe(), -half_branch())));
    } else {
        steps.push(Step::Ln((half_pipe(), -half_branch() - Length::of("R"))));
        steps.push(Step::Arc { to: (half_pipe() + Length::of("R"), -half_branch()), bow: -Length::of("R") * (1.0 - FRAC_1_SQRT_2) });
    }
    steps.extend(line([
        (arm(), -half_branch()),
        (arm(), -half_socket()),
        (face(), -half_socket()),
        (face(), half_socket()),
        (arm(), half_socket()),
        (arm(), half_branch()),
    ]));
    steps.extend(upper(tee));
    steps
}

/// The measures of a tee beside those of its run and branch.
fn measures(tee: &Tee) -> Vec<(&'static str, String)> {
    let own = hub("DM", "M");
    let mut rows = run(hub("D", "N"));
    rows.extend(branch(if tee.meets == Meets::Square { format!("MIN({own},2*User.C-0.08*User.K)") } else { own }));
    rows.push(("A", format!("{}+User.Delta", sizes::read(tee.reach, "M"))));
    rows.push(("B", tee.run.map_or_else(|| "2*User.C".to_owned(), |row| sizes::read(row, "M"))));
    rows.push(("C", sizes::read(tee.lower, "M")));
    if tee.meets != Meets::Square {
        rows.push(("R", "MIN(User.A-User.D*0.5,User.C-User.DM*0.5)".to_owned()));
    }
    if tee.meets == Meets::Long {
        // The arc from the branch's corner to the run's: how far it goes up and across, and its bow, which is q(1 - w / sqrt(w^2 + e^2)) with no
        // division by `e`.
        rows.push(("Rise", "User.DM*0.5-(User.B-User.C)".to_owned()));
        rows.push(("Span", "User.A-User.H*0.5".to_owned()));
        rows.push(("Bow", "User.Rise/(2+2/SQRT(1+(User.Rise/User.Span)^2))".to_owned()));
    } else {
        rows.push(("CornerX", "IF(User.B-User.C<User.DM*0.5,User.H*0.5,User.D*0.5)".to_owned()));
        rows.push(("CornerY", "MIN(User.DM*0.5,User.B-User.C)".to_owned()));
    }
    rows
}

/// The figure of a tee. The run stands upright with its outlet below, and the branch looks to the right.
pub(super) fn figure(tee: &Tee) -> Figure {
    let half_hub = || Length::of("H") * 0.5;
    let half_socket = || Length::of("HM") * 0.5;
    let (bottom, top) = (|| -Length::of("C"), || Length::of("B") - Length::of("C"));
    let (foot, head) = (|| -Length::of("C") - Length::of("S"), || Length::of("B") - Length::of("C") + Length::of("S"));
    let (arm, face) = (|| Length::of("A"), || Length::of("A") + Length::of("SM"));

    let right = right(tee);
    let left = if tee.double {
        mirrored(&right)
    } else {
        let half_pipe = || Length::of("D") * 0.5;
        line([(-half_hub(), top()), (-half_pipe(), top()), (-half_pipe(), bottom()), (-half_hub(), bottom())])
    };
    let mut outline = vec![Step::Mv((-half_hub(), foot())), Step::Ln((half_hub(), foot()))];
    outline.extend(right);
    outline.extend(line([(half_hub(), head()), (-half_hub(), head())]));
    outline.extend(left);
    outline.push(Step::Ln((-half_hub(), foot())));

    let mut across: Vec<(At, At)> = vec![
        ((-half_hub(), bottom()), (half_hub(), bottom())),
        ((-half_hub(), top()), (half_hub(), top())),
        ((arm(), -half_socket()), (arm(), half_socket())),
    ];
    let mut ends = vec![
        End { at: (Length::ZERO, foot()), dir: (0.0, -1.0) },
        End { at: (Length::ZERO, head()), dir: (0.0, 1.0) },
        End { at: (face(), Length::ZERO), dir: (1.0, 0.0) },
    ];
    if tee.double {
        across.push(((-arm(), -half_socket()), (-arm(), half_socket())));
        ends.push(End { at: (-face(), Length::ZERO), dir: (-1.0, 0.0) });
    }
    let side = Look {
        reach: [
            if tee.double { face() } else { half_hub() }.alone(),
            (-foot()).alone(),
            face().alone(),
            format!("MAX({},{})", head().alone(), half_socket().alone()),
        ],
        outline,
        strokes: strokes(across),
        ends,
    };
    let mut measures = measures(tee);
    measures.extend(views::meeting("DM"));
    let seen = from_above(tee, &side.ends);
    Figure { measures, side, views: vec![seen] }
}

/// The tee from above: the run's ends look at the reader and away, and stand at `J` with no direction; the branches stay on their faces.
fn from_above(tee: &Tee, side: &[End]) -> Look {
    let nowhere = End { at: (Length::ZERO, Length::ZERO), dir: (0.0, 0.0) };
    let ends: Vec<End> = [nowhere.clone(), nowhere].into_iter().chain(side.iter().skip(2).cloned()).collect();
    let arm = views::Arm { reach: "A", pipe: "DM", hub: "HM", socket: "SM" };
    if tee.double { views::two_arms(&arm, ends) } else { views::one_arm(&arm, ends) }
}
