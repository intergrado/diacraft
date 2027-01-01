//! A position a run asks for, as far as it says.

/// A position a run asks for, as far as it says.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ask {
    pub(super) x: Option<f64>,
    pub(super) y: Option<f64>,
    /// A move of 0 is one an element asks for: it takes the place of one asked around it.
    pub(super) dx: Option<f64>,
    pub(super) dy: Option<f64>,
    /// The last of the `x` list, and whether it had more than one.
    pub(super) last: Option<(f64, bool)>,
}

impl Ask {
    /// Whether the run goes to a place of its own along the line: an `x` or a `y`, or a move to the side of half a letter's size or more.
    pub(super) fn jumps(&self, em: f64) -> bool {
        self.x.is_some() || self.y.is_some() || self.dx.is_some_and(|d| d != 0.0 && d.abs() >= em / 2.0)
    }

    /// `inner`'s positions over these.
    pub(super) fn then(self, inner: Ask) -> Ask {
        Ask { x: inner.x.or(self.x), y: inner.y.or(self.y), dx: inner.dx.or(self.dx), dy: inner.dy.or(self.dy), last: inner.last.or(self.last) }
    }
}
