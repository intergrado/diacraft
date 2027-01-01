//! What a walk does when it counts every place in full ([`save_figures_in_full`](crate::model::save_figures_in_full)): a sheet or a section that several places hold is counted in each.

use std::sync::Arc;

use super::Weigh;
use crate::model::gauge::Full;

impl Weigh {
    /// The walk, counting every place in full.
    pub(in crate::model) fn counting_in_full(mut self, full: Full) -> Weigh {
        if let Some(gauge) = &mut self.gauge {
            gauge.count_in_full(full);
        }
        self
    }

    pub(super) fn counts_in_full(&self) -> bool {
        self.gauge.as_ref().is_some_and(|gauge| gauge.counts_in_full())
    }

    /// Walks the sheet or section `a` by `walk`. **A walk in full walks one that several places hold once**, and counts for each further place what it counted then, so that its time does not
    /// grow with the places.
    pub(super) fn once_in_full<T>(&mut self, a: &Arc<T>, old: Option<&Arc<T>>, walk: impl FnOnce(&mut Weigh)) {
        if !(self.counts_in_full() && old.is_none() && Arc::strong_count(a) > 1) {
            return walk(self);
        }
        let at = Arc::as_ptr(a).cast::<u8>().addr();
        if self.say_kept_again(at) {
            return;
        }
        let before = self.counted();
        walk(self);
        self.remember_kept(at, before);
    }
}
