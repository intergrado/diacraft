//! What the measuring of the masters' figures may still cost one command: a file may hold a master of ours with as many paths as it likes.

/// The most steps that one command spends on the figures of its masters, a step being one look at a point or a side: more than twice what all the masters of the stencils cost together, and twenty
/// times what the largest does.
const MAX_STEPS: usize = 100_000_000;

/// The most points that one figure may hold: past them it is not measured.
const MAX_POINTS: usize = 500_000;

/// What the measuring of the masters' figures may still cost one command.
pub(super) struct WorkLeft {
    steps: usize,
    points: usize,
}

impl WorkLeft {
    /// What a command begins with.
    pub(super) fn new() -> WorkLeft {
        WorkLeft { steps: MAX_STEPS, points: MAX_POINTS }
    }

    /// Starts another figure, which may hold as many points as any.
    pub(super) fn next_figure(&mut self) {
        self.points = MAX_POINTS;
    }

    /// Takes `steps` from what is left; `None` where there are not as many.
    pub(super) fn charge(&mut self, steps: usize) -> Option<()> {
        self.steps = self.steps.checked_sub(steps)?;
        Some(())
    }

    /// Takes `points` from what the figure may still hold; `None` where there are not as many.
    pub(super) fn hold(&mut self, points: usize) -> Option<()> {
        self.points = self.points.checked_sub(points)?;
        Some(())
    }
}
