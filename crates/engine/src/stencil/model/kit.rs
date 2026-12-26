//! The kit the families build from: connection point sets, and figures that more than one family draws.
//!
//! Everything here is plain geometry made by a function from the public notations' generic shapes (a dog-eared note, a cylinder);
//! nothing is traced or copied. A figure is a `Vec<OwnedPath>` for [`crate::stencil::Outline::Code`]: shares of the box, fixed lengths in inches and
//! one clamped corner radius ([`crate::stencil::Co`]), so a resize moves every vertex, and a fixed length or a corner radius follows the page's drop
//! scale (`Co` writes it times the factor a drop beyond the range of eight wrote). Every point set is on the outline it is made for and faces into
//! the shape, which this file's unit tests and the catalogue test hold; a point set is a `const` a master names (`points:
//! &GRID3`), and a diagonal point of [`RING8`] faces along the horizontal axis, since the router knows the four ways out and no more.

use crate::stencil::group_master::MemberFrame;
use crate::stencil::{Co, Flag, OwnedPath, Point, Seg, TextBox, fh, fr, fw, mix, pt};

/// The four middles of the sides of a box, top first and then anticlockwise.
pub(in crate::stencil) const SIDES: [Point; 4] = [pt(0.5, 1.0, 0.0, -1.0), pt(0.0, 0.5, 1.0, 0.0), pt(0.5, 0.0, 0.0, 1.0), pt(1.0, 0.5, -1.0, 0.0)];

/// Three points on each side, at a quarter, a half and three quarters: twelve, taken anticlockwise round the box from the top's right end.
pub(in crate::stencil) const GRID3: [Point; 12] = grid3();

/// Eight points on the ellipse that fills the box, every 45 degrees anticlockwise from the top. A diagonal one faces along the horizontal axis.
pub(in crate::stencil) const RING8: [Point; 8] = [
    pt(0.5, 1.0, 0.0, -1.0),
    pt(0.146_446_609_406_726_2, 0.853_553_390_593_273_8, 1.0, 0.0),
    pt(0.0, 0.5, 1.0, 0.0),
    pt(0.146_446_609_406_726_2, 0.146_446_609_406_726_2, 1.0, 0.0),
    pt(0.5, 0.0, 0.0, 1.0),
    pt(0.853_553_390_593_273_8, 0.146_446_609_406_726_2, -1.0, 0.0),
    pt(1.0, 0.5, -1.0, 0.0),
    pt(0.853_553_390_593_273_8, 0.853_553_390_593_273_8, -1.0, 0.0),
];

/// The text block of a label that sits under its figure: 1.6 times as wide as the box, and 0.35 of its height tall, from 0.4 of the height below it to 0.05 below. Its place is a formula of
/// `Width` and `Height`, so that it follows the figure.
pub(in crate::stencil) const LABEL_BELOW: TextBox = TextBox { x: -0.3, y: -0.4, w: 1.6, h: 0.35 };

// ---- figures ------------------------------------------------------------------------------------------------------------------------

const Z: Co = fw(0.0);
const W: Co = fw(1.0);
const H: Co = fh(1.0);

/// A quarter circle's midpoint is `1 - sqrt(0.5)` of the radius from its bounding corner.
const INSET: f64 = 0.292_893_218_813_452_4;

/// How far the corner of a dog-eared note is cut, in inches.
const NOTE_CUT: f64 = 0.15;

const fn grid3() -> [Point; 12] {
    let shares = [0.25, 0.5, 0.75];
    let mut out = [pt(0.0, 0.0, 0.0, 0.0); 12];
    let mut i = 0;
    while i < 3 {
        out[i] = pt(shares[2 - i], 1.0, 0.0, -1.0);
        out[3 + i] = pt(0.0, shares[2 - i], 1.0, 0.0);
        out[6 + i] = pt(shares[i], 0.0, 0.0, 1.0);
        out[9 + i] = pt(1.0, shares[i], -1.0, 0.0);
        i += 1;
    }
    out
}

// ---- compartments -------------------------------------------------------------------------------------------------------------------

/// The frames of `N` compartments from the top, with the least height of each in inches: `compartments([0.35, 0.5, 0.5])` is the ranks 0, 1 and 2. A master's table gives each member one, in a
/// `const`: `frame: FRAMES[1]`, in whatever order the members stand in the table.
#[expect(clippy::cast_possible_truncation, reason = "the rank is held to 255 before the cast")]
pub(in crate::stencil) const fn compartments<const N: usize>(min_in: [f64; N]) -> [MemberFrame; N] {
    let mut out = [MemberFrame::Compartment { rank: 0, min_in: 0.0 }; N];
    let mut i = 0;
    while i < N {
        let rank = if i > 255 { 255 } else { i as u8 };
        out[i] = MemberFrame::Compartment { rank, min_in: min_in[i] };
        i += 1;
    }
    out
}

fn owned(fill: bool, segs: Vec<Seg>) -> OwnedPath {
    OwnedPath { fill, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A dog-eared note: a rectangle whose top right corner is cut by 0.15 inch (less on a small box), and the fold as a stroke.
pub(in crate::stencil) fn note() -> Vec<OwnedPath> {
    let (across, up) = (W.plus(fr(NOTE_CUT, -1.0)), H.plus(fr(NOTE_CUT, -1.0)));
    vec![
        owned(true, vec![Seg::Move(Z, Z), Seg::Line(W, Z), Seg::Line(W, up), Seg::Line(across, H), Seg::Line(Z, H), Seg::Line(Z, Z)]),
        owned(false, vec![Seg::Move(across, H), Seg::Line(across, up), Seg::Line(W, up)]),
    ]
}

/// A document with a folded corner: the corner is cut by a quarter of the width, and the fold is a stroke.
pub(in crate::stencil) fn folded_document() -> Vec<OwnedPath> {
    let (across, up) = (fw(0.75), mix(-0.25, 1.0));
    vec![
        owned(true, vec![Seg::Move(Z, Z), Seg::Line(W, Z), Seg::Line(W, up), Seg::Line(across, H), Seg::Line(Z, H), Seg::Line(Z, Z)]),
        owned(false, vec![Seg::Move(across, H), Seg::Line(across, up), Seg::Line(W, up)]),
    ]
}

/// A rectangle with rounded corners of `r_in` inches, which follow the box when it is smaller than four of them (`MIN(r, MIN(Width,Height)*0.25)`). Generalised from Gane-Sarson's corner.
pub(in crate::stencil) fn rounded_box(r_in: f64) -> Vec<OwnedPath> {
    let (r, q) = (fr(r_in, 1.0), fr(r_in, INSET));
    let (wr, hr) = (W.plus(fr(r_in, -1.0)), H.plus(fr(r_in, -1.0)));
    let (wq, hq) = (W.plus(fr(r_in, -INSET)), H.plus(fr(r_in, -INSET)));
    vec![owned(
        true,
        vec![
            Seg::Move(r, Z),
            Seg::Line(wr, Z),
            Seg::Arc { to: (W, r), via: (wq, q) },
            Seg::Line(W, hr),
            Seg::Arc { to: (wr, H), via: (wq, hq) },
            Seg::Line(r, H),
            Seg::Arc { to: (Z, hr), via: (q, hq) },
            Seg::Line(Z, r),
            Seg::Arc { to: (r, Z), via: (q, q) },
        ],
    )]
}

/// A vertical cylinder: the body outlined with a half-ellipse at the bottom and one on top (each 0.12 of the height tall), and the front half of the top ellipse as a stroke.
pub(in crate::stencil) fn cylinder_v() -> Vec<OwnedPath> {
    let (rx, ry) = (fw(0.5), fh(0.12));
    vec![
        owned(
            true,
            vec![
                Seg::Move(Z, fh(0.88)),
                Seg::Line(Z, fh(0.12)),
                Seg::Half { to: (W, fh(0.12)), via: (fw(0.5), Z), rx, ry },
                Seg::Line(W, fh(0.88)),
                Seg::Half { to: (Z, fh(0.88)), via: (fw(0.5), H), rx, ry },
            ],
        ),
        owned(false, vec![Seg::Move(Z, fh(0.88)), Seg::Half { to: (W, fh(0.88)), via: (fw(0.5), fh(0.76)), rx, ry }]),
    ]
}

/// A horizontal cylinder (a queue): the body outlined with a half-ellipse at each end (each 0.12 of the width wide), and the inner half of the left end as a stroke.
pub(in crate::stencil) fn cylinder_h() -> Vec<OwnedPath> {
    let (rx, ry) = (fw(0.12), fh(0.5));
    vec![
        owned(
            true,
            vec![
                Seg::Move(fw(0.12), H),
                Seg::Line(fw(0.88), H),
                Seg::Half { to: (fw(0.88), Z), via: (W, fh(0.5)), rx, ry },
                Seg::Line(fw(0.12), Z),
                Seg::Half { to: (fw(0.12), H), via: (Z, fh(0.5)), rx, ry },
            ],
        ),
        owned(false, vec![Seg::Move(fw(0.12), H), Seg::Half { to: (fw(0.12), Z), via: (fw(0.24), fh(0.5)), rx, ry }]),
    ]
}

/// A diamond that fills the box.
pub(in crate::stencil) fn diamond() -> Vec<OwnedPath> {
    vec![owned(true, vec![Seg::Move(fw(0.5), Z), Seg::Line(W, fh(0.5)), Seg::Line(fw(0.5), H), Seg::Line(Z, fh(0.5)), Seg::Line(fw(0.5), Z)])]
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/kit/tests.rs"]
mod tests;
