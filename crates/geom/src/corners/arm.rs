//! One side of a corner, walked away from it: its points, its directions and its bends, and how far along it a length leads.

use kurbo::{CubicBez, Point, Vec2};

/// The most steps that a length along a curve may take to settle.
const STEPS: usize = 16;

/// A length along a piece is found when it is off by no more than this share of the piece.
const STILL: f64 = 1.0e-12;

/// A circle may come this share of its radius nearer to a side than it should: what the cubics of an arc are off by is far below it.
const CROSSED: f64 = 1.0e-3;

/// The nodes and weights of the 16 point Gauss rule on (-1, 1), for one half of it.
const GAUSS: [(f64, f64); 8] = [
    (0.095_012_509_837_637_44, 0.189_450_610_455_068_5),
    (0.281_603_550_779_258_9, 0.182_603_415_044_923_6),
    (0.458_016_777_657_227_4, 0.169_156_519_395_002_5),
    (0.617_876_244_402_643_7, 0.149_595_988_816_576_7),
    (0.755_404_408_355_003, 0.124_628_971_255_533_9),
    (0.865_631_202_387_831_7, 0.095_158_511_682_492_8),
    (0.944_575_023_073_232_6, 0.062_253_523_938_647_9),
    (0.989_400_934_991_649_9, 0.027_152_459_411_754_1),
];

/// Where a side is touched: which of its pieces, counted from the corner, and how far along that one, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub(super) piece: usize,
    pub(super) along: f64,
}

/// The point of a side at one place.
#[derive(Clone, Copy)]
pub(super) struct Spot {
    pub(super) at: Vec2,
    /// The direction away from the corner, of length 1, and how fast the point moves along it.
    pub(super) along: Vec2,
    pub(super) speed: f64,
    /// How the side bends there: positive to the left of the way away from the corner.
    pub(super) bend: f64,
    /// The direction to the middle of a circle that touches the side here from within, of length 1.
    pub(super) inward: Vec2,
}

/// One side of a corner, walked away from it: its pieces, the corner at the origin.
pub(super) struct Arm {
    pieces: Vec<(CubicBez, f64)>,
    /// 1 for a side whose inner face lies to the left of the walk, -1 for one to the right.
    pub(super) hand: f64,
    /// The furthest place of the walk that the corner may take, as a number: the piece and how far along it.
    pub(super) end: f64,
}

impl Arm {
    /// The side whose `pieces`, each with its length, lead away from the corner, of which the corner may take the length `most`. The pieces past that length are left out.
    pub(super) fn new(pieces: impl Iterator<Item = (CubicBez, f64)>, left: bool, most: f64) -> Arm {
        let mut arm = Arm { pieces: Vec::new(), hand: if left { 1.0 } else { -1.0 }, end: 0.0 };
        let mut walked = 0.0;
        for (piece, length) in pieces {
            arm.pieces.push((piece, length));
            if walked + length >= most {
                break;
            }
            walked += length;
        }
        arm.end = arm.at_length(most);
        arm
    }

    /// The place this far along the walk, each piece taken as walked evenly.
    pub(super) fn near_length(&self, length: f64) -> f64 {
        let mut left = length;
        for (i, (_, long)) in self.pieces.iter().enumerate() {
            if left <= *long || i + 1 == self.pieces.len() {
                let along = left / long;
                return number(i) + if along.is_finite() { along.clamp(0.0, 1.0) } else { 1.0 };
            }
            left -= long;
        }
        0.0
    }

    /// The place this far along the walk.
    fn at_length(&self, length: f64) -> f64 {
        let place = self.place(self.near_length(length));
        let Some((piece, long)) = self.pieces.get(place.piece) else { return 0.0 };
        let wanted = length - self.pieces.iter().take(place.piece).map(|(_, long)| long).sum::<f64>();
        let mut along = place.along;
        for _ in 0..STEPS {
            let off = length_to(piece, along) - wanted;
            if off.abs() <= STILL * long {
                break;
            }
            let next = along - off / derivative(piece, along).hypot();
            if !next.is_finite() {
                break;
            }
            along = next.clamp(0.0, 1.0);
        }
        number(place.piece) + along
    }

    /// How many pieces the walk has, as a number: the place at its very end.
    pub(super) fn reach(&self) -> f64 {
        number(self.pieces.len())
    }

    /// The place that the number `u` stands for.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a place is from 0 to the number of the pieces")]
    pub(super) fn place(&self, u: f64) -> Place {
        let u = u.max(0.0);
        let piece = (u as usize).min(self.pieces.len().saturating_sub(1));
        Place { piece, along: (u - number(piece)).clamp(0.0, 1.0) }
    }

    /// The point of the side at the place that `u` stands for; `None` where the side does not move on.
    pub(super) fn spot(&self, u: f64) -> Option<Spot> {
        let Place { piece, along: t } = self.place(u);
        let (cubic, _) = self.pieces.get(piece)?;
        let way = derivative(cubic, t);
        let speed = way.hypot();
        if !(speed.is_finite() && speed > 0.0) {
            return None;
        }
        let along = way / speed;
        Some(Spot { at: point(cubic, t), along, speed, bend: bend_at(cubic, t)?, inward: Vec2::new(-along.y, along.x) * self.hand })
    }

    /// Whether the circle leaves the side free: no point of the stretch that the corner may take lies within it. The stretch round the place it touches is looked at closer.
    pub(super) fn is_free_of(&self, center: Vec2, radius: f64, touched: f64) -> bool {
        let near = (1..=8).map(|k| (touched * f64::from(k) / 4.0).min(self.end));
        let far = (1..=8).map(|k| self.end * f64::from(k) / 8.0);
        near.chain(far).all(|u| self.spot(u).is_none_or(|spot| (spot.at - center).hypot() >= radius * (1.0 - CROSSED)))
    }
}

/// A count of segments as a number.
#[expect(clippy::cast_precision_loss, reason = "a path holds far fewer segments than such a number tells apart")]
pub(super) fn number(count: usize) -> f64 {
    count as f64
}

fn point(c: &CubicBez, t: f64) -> Vec2 {
    let s = 1.0 - t;
    c.p0.to_vec2() * (s * s * s) + c.p1.to_vec2() * (3.0 * s * s * t) + c.p2.to_vec2() * (3.0 * s * t * t) + c.p3.to_vec2() * (t * t * t)
}

fn derivative(c: &CubicBez, t: f64) -> Vec2 {
    let s = 1.0 - t;
    ((c.p1 - c.p0) * (s * s) + (c.p2 - c.p1) * (2.0 * s * t) + (c.p3 - c.p2) * (t * t)) * 3.0
}

fn second_derivative(c: &CubicBez, t: f64) -> Vec2 {
    let middle = |a: Point, b: Point, c: Point| (c - b) - (b - a);
    (middle(c.p0, c.p1, c.p2) * (1.0 - t) + middle(c.p1, c.p2, c.p3) * t) * 6.0
}

/// How the cubic bends at `t`, one over the radius of the circle that follows it there: positive to the left. `None` where it does not move on.
pub(super) fn bend_at(c: &CubicBez, t: f64) -> Option<f64> {
    let way = derivative(c, t);
    let speed = way.hypot();
    let bend = way.cross(second_derivative(c, t)) / (speed * speed * speed);
    bend.is_finite().then_some(bend)
}

/// The length of the cubic from its start to `t`, by the Gauss rule.
pub(super) fn length_to(c: &CubicBez, t: f64) -> f64 {
    let half = t / 2.0;
    GAUSS.iter().map(|(node, weight)| weight * (derivative(c, half * (1.0 - node)).hypot() + derivative(c, half * (1.0 + node)).hypot())).sum::<f64>()
        * half
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/geom/src/corners/arm/kani_proofs.rs"]
mod kani_proofs;
#[cfg(test)]
#[path = "../../../../unit-tests/crates/geom/src/corners/arm/tests.rs"]
mod tests;
