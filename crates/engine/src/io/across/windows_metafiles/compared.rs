//! Which pictures have the same bytes.

use std::collections::HashMap;
use std::sync::Arc;

/// Which bytes were found to be the same, by their allocations: two are compared once, however many shapes show them.
#[derive(Default)]
pub(super) struct Compared(HashMap<(usize, usize), bool>);

impl Compared {
    pub(super) fn are_the_same(&mut self, a: &Arc<[u8]>, b: &Arc<[u8]>) -> bool {
        Arc::ptr_eq(a, b) || *self.0.entry((Arc::as_ptr(a).addr(), Arc::as_ptr(b).addr())).or_insert_with(|| a == b)
    }
}
