//! How many routings of reached pages may run one inside another.

/// **The most commits of reached pages one inside another**: the routing of the pages a commit reached may place a glued end or refresh a field, which is a commit that reaches
/// pages in its turn. A chain of pages that change one another through more than this many commits, one after the other, is refused in words with nothing changed, as a budget that runs out is.
pub(super) const MAX_REACH_DEPTH: u32 = 8;

thread_local! {
    /// How many routings of reached pages are running one inside another on this thread.
    static REACH_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// For as long as it lives, one more routing of reached pages is running: `None` when that is more than [`MAX_REACH_DEPTH`].
pub(super) struct ReachDepth;

impl ReachDepth {
    pub(super) fn enter() -> Option<ReachDepth> {
        let depth = REACH_DEPTH.with(std::cell::Cell::get);
        if depth >= MAX_REACH_DEPTH {
            return None;
        }
        REACH_DEPTH.with(|d| d.set(depth.saturating_add(1)));
        Some(ReachDepth)
    }
}

impl Drop for ReachDepth {
    fn drop(&mut self) {
        REACH_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/sheet/settle/reach_depth/tests.rs"]
mod tests;
