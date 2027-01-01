//! The order of the columns of a table.

/// The order of the columns of a table, which `FIRST` and `AFTER` change without moving the others.
#[derive(Debug, Default)]
pub(crate) struct Order {
    first: Option<usize>,
    last: Option<usize>,
    /// The column after each.
    next: Vec<Option<usize>>,
}

/// Where a new column goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Position {
    #[default]
    Last,
    First,
    After(usize),
}

impl Order {
    /// Puts the next column, whose place is the number of those before it, at `position`.
    pub(crate) fn add(&mut self, position: Position) {
        let place = self.next.len();
        let before = match position {
            Position::Last => self.last,
            Position::First => None,
            Position::After(before) => Some(before).filter(|before| *before < place),
        };
        let link = before.and_then(|before| self.next.get_mut(before)).unwrap_or(&mut self.first);
        let after = link.replace(place);
        self.next.push(after);
        if after.is_none() {
            self.last = Some(place);
        }
    }

    /// The places of the columns, in order.
    pub(crate) fn places(&self) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.first, |place| self.next.get(*place).copied().flatten()).take(self.next.len())
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sql/src/draft/order/tests.rs"]
mod tests;
