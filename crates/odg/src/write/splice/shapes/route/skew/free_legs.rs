//! Where the free legs of LibreOffice's own route stand in its [`Frame`].

use super::bounds::Bounds;
use super::frame::Frame;
use super::{Glue, Place, Way};

/// Two sums of heights nearer than this are a tie, which LibreOffice's rounding decides: 0.01 cm.
const TIE: f64 = 10.0;

/// Two points with one way out that are less than this out of line, and not in line, have no route to rely on: 0.002 cm.
const NEARLY_IN_LINE: f64 = 2.0;

/// The legs between the first and the last.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FreeLegs {
    /// The route is one straight line.
    Straight,
    /// The places of the free legs, an upright one's x and a level one's y in turn, the first of them upright.
    At(Vec<f64>),
}

/// Two glue points and their shapes in the frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct Joined {
    frame: Frame,
    /// The glue points of the start and the end.
    p: Place,
    q: Place,
    /// What the two shapes paint.
    inner: (Bounds, Bounds),
    /// The same with the room a route keeps from them.
    outer: (Bounds, Bounds),
}

impl Joined {
    /// The start and the end on the page, each with the shape it is glued to.
    pub(super) fn new(frame: Frame, start: (Place, &Glue), end: (Place, &Glue)) -> Joined {
        let inner = (frame.enter_box(start.1.painted), frame.enter_box(end.1.painted));
        let outer = (frame.enter_box(start.1.outer()), frame.enter_box(end.1.outer()));
        Joined { frame, p: frame.enter(start.0), q: frame.enter(end.0), inner, outer }
    }

    /// The free legs for the end's way out in the frame, where down is up mirrored; `None` where no rule tells them.
    pub(super) fn free_legs(&self, end: Way) -> Option<FreeLegs> {
        match end {
            Way::Left => self.facing(),
            Way::Right => self.same_way(),
            Way::Up | Way::Down => Some(self.across()),
        }
    }

    fn ahead(&self) -> bool {
        self.outer.1.left >= self.outer.0.right
    }

    fn behind(&self) -> bool {
        self.outer.1.right <= self.outer.0.left
    }

    fn under(&self) -> bool {
        self.outer.1.top >= self.outer.0.bottom
    }

    fn over(&self) -> bool {
        self.outer.1.bottom <= self.outer.0.top
    }

    /// The end faces the start.
    fn facing(&self) -> Option<FreeLegs> {
        self.between_facing().map_or_else(|| self.round_both(), Some)
    }

    /// The route of two ends that face each other, where one goes between the two shapes; `None` where it goes round both.
    fn between_facing(&self) -> Option<FreeLegs> {
        let ((a, b), (p, q)) = (self.outer, (self.p, self.q));
        let gap = f64::midpoint(a.right, b.left);
        if p.1 == q.1 && q.0 >= p.0 {
            Some(FreeLegs::Straight)
        } else if self.ahead() {
            Some(FreeLegs::At(vec![gap]))
        } else if self.under() {
            Some(FreeLegs::At(vec![a.right, f64::midpoint(a.bottom, b.top), b.left]))
        } else if self.over() {
            Some(FreeLegs::At(vec![a.right, f64::midpoint(a.top, b.bottom), b.left]))
        } else if self.inner.1.left >= self.inner.0.right && (b.spans(p.1) || a.spans(q.1)) {
            Some(FreeLegs::At(vec![gap]))
        } else {
            None
        }
    }

    /// Whether the route for the end's way out in the frame goes round both shapes.
    pub(super) fn goes_round(&self, end: Way) -> bool {
        end == Way::Left && self.between_facing().is_none()
    }

    /// Three legs round the shapes. `None` for a tie.
    fn round_both(&self) -> Option<FreeLegs> {
        let (a, b) = self.outer;
        let (lo, hi) = (a.top.min(b.top), a.bottom.max(b.bottom));
        let lower = self.inner.0.middle() + self.inner.1.middle() - (lo + hi);
        if lower.abs() < TIE {
            return None;
        }
        let y = if lower < 0.0 { lo } else { hi };
        let (x1, x3) = if self.behind() { (a.right, b.left) } else { self.beside_overlapping(y) };
        Some(FreeLegs::At(vec![x1, y, x3]))
    }

    /// The upright legs round two shapes that stand too near for a route between them, the level one at `y`.
    fn beside_overlapping(&self, y: f64) -> (f64, f64) {
        let ((a, b), (p, q)) = (self.outer, (self.p, self.q));
        let first = b.right > a.right && self.inner.1.meets(p.1, y);
        let third = a.left < b.left && self.inner.0.meets(y, q.1);
        let start_is_flatter = if p.1 == q.1 {
            self.frame.leaves_back()
        } else if a.height() == b.height() {
            let is_edge = |of: Bounds| y == of.top || y == of.bottom;
            is_edge(a) && !is_edge(b)
        } else {
            a.height() < b.height()
        };
        match (first, third) {
            (true, true) if start_is_flatter => (a.right, a.left),
            (true, true) => (b.right, b.left),
            (true, false) if start_is_flatter && self.inner.1.holds(p) => (a.right, b.left),
            (true, false) => (b.right, b.left),
            (false, true) if !start_is_flatter && self.inner.0.holds(q) => (a.right, b.left),
            (false, true) => (a.right, a.left),
            (false, false) => (a.right, b.left),
        }
    }

    /// Both ends leave the same way.
    fn same_way(&self) -> Option<FreeLegs> {
        let ((a, b), (p, q)) = (self.outer, (self.p, self.q));
        let apart = (p.1 - q.1).abs();
        if apart > 0.0 && apart < NEARLY_IN_LINE {
            return None;
        }
        if apart == 0.0 && !self.ahead() && !self.behind() {
            return Some(FreeLegs::Straight);
        }
        // The level leg passes the shape in the way on the side of the other point; of two points in line, on the lower or the right side of the page.
        let side = |of: Bounds, from: Place, to: Place| {
            let by_top = if apart == 0.0 { !self.frame.down_is_onward() } else { from.1 < to.1 };
            if by_top { of.top } else { of.bottom }
        };
        Some(FreeLegs::At(if self.ahead() && b.spans(p.1) {
            vec![f64::midpoint(a.right, b.left), side(b, p, q), b.right]
        } else if self.behind() && a.spans(q.1) {
            vec![a.right, side(a, q, p), f64::midpoint(a.left, b.right)]
        } else {
            vec![a.right.max(b.right)]
        }))
    }

    /// The end leaves up, across the start's way.
    fn across(&self) -> FreeLegs {
        let ((a, b), (p, q)) = (self.outer, (self.p, self.q));
        let right = if self.under() { a.right } else { self.inner.0.right };
        let top = if self.ahead() { b.top } else { self.inner.1.top };
        if q.0 >= right && p.1 <= top {
            return FreeLegs::At(Vec::new());
        }
        let x = if self.ahead() {
            f64::midpoint(a.right, b.left)
        } else if self.behind() || self.under() {
            a.right
        } else {
            a.right.max(b.right)
        };
        let y = if self.under() {
            f64::midpoint(a.bottom, b.top)
        } else if self.ahead() {
            b.top
        } else {
            a.top.min(b.top)
        };
        FreeLegs::At(vec![x, y])
    }
}

/// The free legs from the end `p`, glued to `glue`, to the free point `q`, on the page.
pub(super) fn to_free_point(frame: Frame, p: Place, glue: &Glue, q: Place) -> FreeLegs {
    let (p, q, a) = (frame.enter(p), frame.enter(q), frame.enter_box(glue.outer()));
    if q.1 == p.1 && q.0 >= p.0 {
        return FreeLegs::Straight;
    }
    FreeLegs::At(if q.0 >= a.right {
        vec![f64::midpoint(a.right, q.0)]
    } else if q.1 <= a.top || q.1 >= a.bottom || q.0 > a.left {
        vec![a.right]
    } else {
        let (up, down) = (q.1 - a.top, a.bottom - q.1);
        let by_top = if up == down { frame.down_is_onward() } else { up < down };
        vec![a.right, if by_top { a.top } else { a.bottom }]
    })
}
