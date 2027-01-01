//! The circle that rounds a corner beside a curve: it touches both sides of the corner from within, a straight side or a curved one.
//!
//! Each side is walked away from the corner ([`Arm`]). The middle of a circle that touches a side stands the radius off it, along the side's normal, so the circle that touches both is where
//! those two points are one: two equations for the two places, which Newton's steps settle. Where the radius asks for more than a corner may take of a side ([`share`]), the place on that side is
//! the end of its share and the radius is the unknown. Where neither gives a circle, as in a curve that bends tighter than the radius, the largest one is searched for by halves.
//!
//! **Cost.** Every search has a fixed number of steps, and [`Searches`] bounds the halvings of a whole path. A corner with no circle stays sharp.

use kurbo::Vec2;

use super::arm::{Arm, Place};

/// The most steps that one circle may take to settle; a few do for an arc of a circle or an ellipse.
const STEPS: usize = 16;

/// How often the radius is halved between one that fits and one that does not.
const HALVINGS: usize = 24;

/// How far the two middles may stand apart and count as one: a share of what the corner may take, and of the radius.
const SETTLED: (f64, f64) = (1.0e-12, 1.0e-14);

/// A circle that grows out of a corner touches the sides at no less than the second share of the distance when its radius is the first share.
const SMALLER: (f64, f64) = (0.9, 0.25);

/// A share this small is none: of the way that the middle of a circle moves with its place on a side, and of a radius.
const LOOSE: f64 = 1.0e-12;

/// The furthest an arc turns round a corner, in radians: past three quarters of a circle and more the two sides nearly close on themselves.
const FURTHEST: f64 = 1.6 * std::f64::consts::PI;

/// How many searches by halves are left for a path.
pub(super) struct Searches(pub(super) usize);

/// The circle that touches both sides of a corner, its middle measured from the corner, and where it touches them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Touch {
    pub(super) radius: f64,
    pub(super) center: Vec2,
    /// How far the path turns along the arc between the two places, in radians.
    pub(super) turn: f64,
    pub(super) before: Place,
    pub(super) after: Place,
}

/// What is known of a circle, and what its steps look for.
#[derive(Clone, Copy)]
enum Sought {
    /// The radius is known: both places are sought.
    Places,
    /// The place on the side before the corner is known: the radius and the other place are sought.
    AfterAndRadius,
    /// The place on the side after the corner is known.
    BeforeAndRadius,
}

/// A circle under way: its radius and its places on the two sides.
#[derive(Clone, Copy)]
struct Guess {
    radius: f64,
    before: f64,
    after: f64,
}

/// A corner beside a curve: its two sides, and how far the path turns at it, in radians: positive to the left.
pub(super) struct Bend {
    pub(super) before: Arm,
    pub(super) after: Arm,
    pub(super) turn: f64,
    /// How much of each side the corner may take ([`share`]).
    pub(super) most: f64,
}

impl Bend {
    /// How the two sides part near the corner: at a small distance s from it they stand w s + k s² / 2 apart, w by their angle and k by their bends.
    fn opening(&self) -> (f64, f64) {
        let opens = |arm: &Arm| arm.spot(0.0).map_or(0.0, |spot| -arm.hand * spot.bend);
        (2.0 / (self.turn.abs() / 2.0).tan(), opens(&self.before) + opens(&self.after))
    }

    /// About where a circle of `radius` touches the two sides: where they stand as far apart as it is wide.
    fn guess(&self, radius: f64) -> Guess {
        let (width, bends) = self.opening();
        let far = 4.0 * radius / (width + (width * width + 4.0 * bends * radius).sqrt());
        let far = if far.is_finite() { far.min(self.most) } else { self.most };
        Guess { radius, before: self.before.near_length(far), after: self.after.near_length(far) }
    }

    /// The circle of `radius` that touches both sides within what the corner may take of them, or the largest one below it. `None` where none is found.
    pub(super) fn touch(&self, radius: f64, searches: &mut Searches) -> Option<Touch> {
        if !(self.most.is_finite() && self.most > 0.0) {
            return None;
        }
        let whole = |from: Guess| self.settle(from, Sought::Places).and_then(|found| self.checked(found, radius));
        if let Some(found) = whole(self.guess(radius)) {
            return Some(found);
        }
        let (width, bends) = self.opening();
        let widest = (width + bends * self.most / 2.0) * self.most / 2.0;
        let limit = self.guess(radius.min(if widest > 0.0 { widest } else { self.most / 1_000.0 }));
        let ends = [
            (Guess { before: self.before.end, ..limit }, Sought::AfterAndRadius),
            (Guess { after: self.after.end, ..limit }, Sought::BeforeAndRadius),
        ];
        if let Some(found) = ends.into_iter().find_map(|(from, sought)| self.settle(from, sought).and_then(|found| self.checked(found, radius))) {
            return Some(found);
        }
        searches.0 = searches.0.checked_sub(1)?;
        let (mut fits, mut too_large) = (0.0, radius.min(4.0 * widest.max(self.most)));
        let mut best = None;
        for _ in 0..HALVINGS {
            let middle = f64::midpoint(fits, too_large);
            match whole(self.guess(middle)) {
                Some(found) => (best, fits) = (Some(found), middle),
                None => too_large = middle,
            }
        }
        best
    }

    /// Newton's steps from `guess` to the circle that touches both sides, as far as its curves let it.
    fn settle(&self, guess: Guess, sought: Sought) -> Option<Guess> {
        let mut now = guess;
        for _ in 0..STEPS {
            let (a, b) = (self.before.spot(now.before)?, self.after.spot(now.after)?);
            let off = (a.at + a.inward * now.radius) - (b.at + b.inward * now.radius);
            // How fast the middle moves with the place: not at all where the side bends as tight as the circle, and backward where it bends tighter.
            let (loose_a, loose_b) = (1.0 - self.before.hand * now.radius * a.bend, 1.0 - self.after.hand * now.radius * b.bend);
            if off.hypot() <= SETTLED.0 * self.most + SETTLED.1 * now.radius {
                return (loose_a > LOOSE && loose_b > LOOSE).then_some(now);
            }
            let by_radius = a.inward - b.inward;
            let by_a = if matches!(sought, Sought::AfterAndRadius) { by_radius } else { a.along * (a.speed * loose_a) };
            let by_b = if matches!(sought, Sought::BeforeAndRadius) { by_radius } else { b.along * (-b.speed * loose_b) };
            let both = by_a.cross(by_b);
            let (step_a, step_b) = (-off.cross(by_b) / both, -by_a.cross(off) / both);
            if !(step_a.is_finite() && step_b.is_finite()) {
                return None;
            }
            // No step is longer than a piece, and none leaves the side or takes more than three quarters of the radius away.
            let moved = |place: f64, by: f64, arm: &Arm| (place + by.clamp(-1.0, 1.0)).clamp(0.0, arm.reach());
            let sized = |by: f64| (now.radius + by).clamp(now.radius / 4.0, now.radius * 4.0);
            now = match sought {
                Sought::Places => Guess { before: moved(now.before, step_a, &self.before), after: moved(now.after, step_b, &self.after), ..now },
                Sought::AfterAndRadius => Guess { radius: sized(step_a), after: moved(now.after, step_b, &self.after), ..now },
                Sought::BeforeAndRadius => Guess { radius: sized(step_b), before: moved(now.before, step_a, &self.before), ..now },
            };
        }
        None
    }

    /// The settled circle, when it is no larger than `radius`, touches both sides within what the corner may take, turns the way the path does and crosses neither side.
    fn checked(&self, found: Guess, radius: f64) -> Option<Touch> {
        let within = |place: f64, arm: &Arm| place <= arm.end + 1.0e-9;
        if found.radius > radius * (1.0 + LOOSE) || !within(found.before, &self.before) || !within(found.after, &self.after) {
            return None;
        }
        let (a, b) = (self.before.spot(found.before)?, self.after.spot(found.after)?);
        let center = a.at + a.inward * found.radius;
        let (from, to) = (a.at - center, b.at - center);
        let turn = (from.cross(to).atan2(from.dot(to)) * self.turn.signum()).rem_euclid(std::f64::consts::TAU);
        let free = self.before.is_free_of(center, found.radius, found.before) && self.after.is_free_of(center, found.radius, found.after);
        let (before, after) = (self.before.place(found.before.min(self.before.end)), self.after.place(found.after.min(self.after.end)));
        (free && turn > 0.0 && turn < FURTHEST && self.grows_to(found, a.at.hypot(), b.at.hypot())).then_some(Touch {
            radius: found.radius,
            center,
            turn,
            before,
            after,
        })
    }

    /// Whether the settled circle, which touches the two sides this far from the corner, is one that grows out of the corner: one a little smaller touches them a little nearer. Sides that wind may
    /// hold other circles far from it.
    fn grows_to(&self, found: Guess, before: f64, after: f64) -> bool {
        let smaller = self.settle(self.guess(found.radius * SMALLER.0), Sought::Places);
        smaller
            .and_then(|near| Some((self.before.spot(near.before)?.at.hypot(), self.after.spot(near.after)?.at.hypot())))
            .is_some_and(|near| near.0 >= before * SMALLER.1 && near.1 >= after * SMALLER.1)
    }
}

/// How much of its two sides one corner may take, for sides of these lengths: half of the shorter one, so that two corners of one side never overlap.
pub(super) fn share(before: f64, after: f64) -> f64 {
    before.min(after) / 2.0
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/geom/src/corners/touching/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/geom/src/corners/touching/tests.rs"]
mod tests;
