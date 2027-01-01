//! The scenarios a value is looked for in: one, the one it inherits from, and so on.

/// The walk along `inherits`. It asks each scenario once, so a circle ends it.
pub(crate) struct Chain<'a> {
    parents: &'a [Option<usize>],
    next: Option<usize>,
    /// The scenarios it met, one bit each. There are at most 64.
    met: u64,
}

impl<'a> Chain<'a> {
    /// The walk that begins with the scenario `from`. `parents` has the place of the scenario that each inherits from.
    pub(crate) fn new(parents: &'a [Option<usize>], from: usize) -> Chain<'a> {
        Chain { parents, next: Some(from), met: 0 }
    }
}

impl Iterator for Chain<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        let at = self.next.take()?;
        let bit = 1_u64.checked_shl(u32::try_from(at).ok()?)?;
        if self.met & bit != 0 {
            return None;
        }
        self.met |= bit;
        self.next = self.parents.get(at).copied().flatten();
        Some(at)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpsim/src/simulation/chain/tests.rs"]
mod tests;
