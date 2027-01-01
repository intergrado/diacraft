//! The figures of the Arrow Shapes that are drawn after DiaCraft's own drawings (`assets/stencil-art/arrows/`): Flexible Arrow, Quad Arrow Block and Circular Arrow, as
//! formulas of the box and of the control handles, so that on a drop each is its drawing and a handle still shapes what its tip says.
//!
//! The tokens are those of `arrow_figures.rs`. A place of the drawing is a share of the box; a handle adds how far it has been moved, `{1x}-{1x0}`, to the places it shapes.
//! The Flexible Arrow has no height, so its lengths across are inches that follow the drop scale.

use super::controls::Outline as Rows;
use super::controls::Row::{A, E, L, M};

/// `inches` of paper on the drop, which follow the page's drop scale.
macro_rules! inch {
    ($inches:literal) => {
        concat!($inches, " in*IF(DropOnPageScale>0,DropOnPageScale,1)")
    };
}

// ---- Flexible Arrow ---------------------------------------------------------------------------------------------------------------------------
//
// Places along the line are from the begin (the tail) to the end (the head), which is where the arrow points; places across are positive toward the drawing's lower side.
// Handle 1 the head's length and half width, 2 the body's half width, 3 the tail: its half width (y) and the notch's depth (x).

/// Where the head's base stands along the line.
macro_rules! head_back {
    () => {
        concat!("(Width-", inch!("0.233"), "-({1x}-{1x0}))")
    };
}

/// A place between the tail, fixed by the begin, and the head's base: `share` of the way from the first to the second.
macro_rules! shaft {
    ($share:literal) => {
        concat!(inch!("0.051"), "+(", head_back!(), "-", inch!("0.051"), ")*", $share)
    };
}

/// A place across, on the upper side of the drawing: `ly` inches from the line, as far out as the first handle makes the head.
macro_rules! head_side {
    ($ly:literal) => {
        concat!("{c}-", inch!($ly), "-({1y}-{1y0})")
    };
}

/// A place of the upper side of the shaft, `ly` inches to the `sign` of the line, moved by the second handle.
macro_rules! over {
    ($sign:literal, $ly:literal) => {
        concat!("{c}", $sign, inch!($ly), "-({2y}-{2y0})")
    };
}

/// The same for the lower side.
macro_rules! under {
    ($ly:literal) => {
        concat!("{c}+", inch!($ly), "+({2y}-{2y0})")
    };
}

/// How deep the notch of the "with Tail" state is: a twentieth of the drawing's box at most, and as the third handle moves.
macro_rules! notch {
    () => {
        concat!("MAX(0,", inch!("0.035"), "+({3x}-{3x0}))")
    };
}

/// One head at the end of the line, and the shaft from it to the tail: the whole figure but the tail itself.
macro_rules! single {
    ($($tail:expr),+) => {
        &[
            M(concat!("Width-", inch!("0.0065")), "{c}"),
            L(head_back!(), head_side!("0.160")),
            L(head_back!(), over!("-", "0.068")),
            A(shaft!("0.5"), over!("+", "0.111"), shaft!("0.763"), over!("+", "0.059")),
            A(inch!("0.051"), TAIL_UP, shaft!("0.237"), over!("+", "0.084")),
            $($tail,)+
            L(inch!("0.007"), TAIL_DOWN),
            A(shaft!("0.434"), under!("0.2765"), shaft!("0.166"), under!("0.208")),
            A(head_back!(), under!("0.102"), shaft!("0.72"), under!("0.2457")),
            L(head_back!(), concat!("{c}+", inch!("0.194"), "+({1y}-{1y0})")),
            L(concat!("Width-", inch!("0.0065")), "{c}"),
        ]
    };
}

/// Where the second head's base stands: as far from the begin as the first one's from the end.
macro_rules! back_head {
    () => {
        concat!("(", inch!("0.233"), "+({1x}-{1x0}))")
    };
}

/// A place of the shaft between the two heads' bases.
macro_rules! between {
    ($share:literal) => {
        concat!(back_head!(), "+(", head_back!(), "-", back_head!(), ")*", $share)
    };
}

// ---- Quad Arrow Block -------------------------------------------------------------------------------------------------------------------------
//
// Four broad arrows about a square, in one outline from the upper tip clockwise. Handle 1 a head's half width and depth, 2 an arm's half width, 3 the square's half side,
// which is never less than the arms'.

macro_rules! arm {
    () => {
        "MAX(0.01,0.105+({2x0}-{2x})/Width)"
    };
}

macro_rules! head {
    () => {
        concat!("MAX(", arm!(), ",0.2+({1x0}-{1x})/Width)")
    };
}

macro_rules! depth {
    () => {
        "MAX(0.01,MIN(0.48,0.199+({1y0}-{1y})/Height))"
    };
}

macro_rules! square {
    () => {
        concat!("MAX(", arm!(), ",0.105+({3x}-{3x0})/Width)")
    };
}

/// A place along the box's x, the share `sign` `term` of the width off the middle, and likewise along its y.
macro_rules! across {
    ($sign:literal, $term:expr) => {
        concat!("Width*(0.5", $sign, $term, ")")
    };
}

macro_rules! up {
    ($sign:literal, $term:expr) => {
        concat!("Height*(0.5", $sign, $term, ")")
    };
}

// ---- Circular Arrow ---------------------------------------------------------------------------------------------------------------------------
//
// A band round a circle from the left to the head's base, and the head. Handle 1 the head's point, 2 the band's width, 3 the angle of the head's base.

/// The angle of the head's base, which the third handle turns: 30 degrees under the level on a drop.
macro_rules! turn {
    () => {
        "(ATAN2({3y}/Height-0.46,{3x}/Width-0.48)-ATAN2(0.04,0.27)-30 deg)"
    };
}

/// The inner radius of the band as a share of the box, which the second handle moves.
macro_rules! inner {
    () => {
        "MAX(0.02,MIN(0.45,0.28-({2x}-{2x0})/Width))"
    };
}

/// The point of the circle of radius `share` of the box about the band's middle at the head's base.
macro_rules! x_at {
    ($share:expr) => {
        concat!("Width*(0.48+", $share, "*COS(", turn!(), "))")
    };
}

macro_rules! y_at {
    ($share:expr) => {
        concat!("Height*(0.46+", $share, "*SIN(", turn!(), "))")
    };
}

/// The inner corner of the head, past the band's inner edge by what the outer corner is past the outer one.
macro_rules! inner_corner {
    () => {
        concat!("MAX(0.01,", inner!(), "-0.09)")
    };
}

/// The tail's upper and lower ends.
const TAIL_UP: &str = concat!("{c}-", inch!("0.027"), "-({2y}-{2y0})-({3y}-{3y0})");
const TAIL_DOWN: &str = concat!("{c}+", inch!("0.055"), "+({2y}-{2y0})+({3y}-{3y0})");

const DOUBLE: &[super::controls::Row] = &[
    M(concat!("Width-", inch!("0.0065")), "{c}"),
    L(head_back!(), head_side!("0.160")),
    L(head_back!(), over!("-", "0.068")),
    A(between!("0.5"), over!("+", "0.111"), between!("0.75"), over!("+", "0.062")),
    A(back_head!(), over!("-", "0.068"), between!("0.25"), over!("+", "0.062")),
    L(back_head!(), head_side!("0.160")),
    L(inch!("0.0065"), "{c}"),
    L(back_head!(), concat!("{c}+", inch!("0.194"), "+({1y}-{1y0})")),
    L(back_head!(), under!("0.102")),
    A(between!("0.5"), under!("0.2765"), between!("0.25"), under!("0.23")),
    A(head_back!(), under!("0.102"), between!("0.75"), under!("0.23")),
    L(head_back!(), concat!("{c}+", inch!("0.194"), "+({1y}-{1y0})")),
    L(concat!("Width-", inch!("0.0065")), "{c}"),
];

/// Flexible Arrow: a bowed shaft from the tail to a head at the end. `User.ArrowType` 1 (the drop's, Single Headed with Tail) has a shallow notch in the tail, 2 a straight tail
/// (without Tail), 3 a head at each end.
pub(super) static FLEXIBLE: [Rows; 3] = [
    when("User.ArrowType<>2", single!(L(inch!("0.051"), TAIL_UP))),
    when("User.ArrowType<>1", single!(L(concat!(inch!("0.029"), "+0.7*", notch!()), concat!("{c}+", inch!("0.014"), "+0.7*", notch!())))),
    when("User.ArrowType<>3", DOUBLE),
];

/// The bases of the heads: the upper and lower ones along y, the left and right ones along x.
const TOP: &str = concat!("Height*(0.994-", depth!(), ")");
const BOTTOM: &str = concat!("Height*(0.006+", depth!(), ")");
const RIGHT: &str = concat!("Width*(0.994-", depth!(), ")");
const LEFT: &str = concat!("Width*(0.006+", depth!(), ")");

/// Quad Arrow Block: a square in the middle and a broad arrow on each side.
pub(super) static QUAD_BLOCK: [Rows; 1] = [when(
    "",
    &[
        M("Width*0.5", "Height*0.994"),
        L(across!("+", head!()), TOP),
        L(across!("+", arm!()), TOP),
        L(across!("+", arm!()), up!("+", square!())),
        L(across!("+", square!()), up!("+", square!())),
        L(across!("+", square!()), up!("+", arm!())),
        L(RIGHT, up!("+", arm!())),
        L(RIGHT, up!("+", head!())),
        L("Width*0.994", "Height*0.5"),
        L(RIGHT, up!("-", head!())),
        L(RIGHT, up!("-", arm!())),
        L(across!("+", square!()), up!("-", arm!())),
        L(across!("+", square!()), up!("-", square!())),
        L(across!("+", arm!()), up!("-", square!())),
        L(across!("+", arm!()), BOTTOM),
        L(across!("+", head!()), BOTTOM),
        L("Width*0.5", "Height*0.006"),
        L(across!("-", head!()), BOTTOM),
        L(across!("-", arm!()), BOTTOM),
        L(across!("-", arm!()), up!("-", square!())),
        L(across!("-", square!()), up!("-", square!())),
        L(across!("-", square!()), up!("-", arm!())),
        L(LEFT, up!("-", arm!())),
        L(LEFT, up!("-", head!())),
        L("Width*0.006", "Height*0.5"),
        L(LEFT, up!("+", head!())),
        L(LEFT, up!("+", arm!())),
        L(across!("-", square!()), up!("+", arm!())),
        L(across!("-", square!()), up!("+", square!())),
        L(across!("-", arm!()), up!("+", square!())),
        L(across!("-", arm!()), TOP),
        L(across!("-", head!()), TOP),
        L("Width*0.5", "Height*0.994"),
    ],
)];

/// Circular Arrow: a band round a circle with a triangular head at one end.
pub(super) static CIRCULAR: [Rows; 1] = [when(
    "",
    &[
        M("Width*0.01", "Height*0.46"),
        E(x_at!("0.47"), y_at!("0.47"), "Width*0.48", "Height*0.93", "Width/Height"),
        L(x_at!("0.56"), y_at!("0.56")),
        L("Width*0.665+{1x}-{1x0}", "Height*0.016+{1y}-{1y0}"),
        L(x_at!(inner_corner!()), y_at!(inner_corner!())),
        L(x_at!(inner!()), y_at!(inner!())),
        E(concat!("Width*(0.48-", inner!(), ")"), "Height*0.46", "Width*0.48", concat!("Height*(0.46+", inner!(), ")"), "Width/Height"),
        L("Width*0.01", "Height*0.46"),
    ],
)];

/// A filled figure through `points`, hidden where `no_show` says.
const fn when(no_show: &'static str, points: &'static [super::controls::Row]) -> Rows {
    Rows { fill: true, no_show, rows: points }
}
