//! Whether the children of an element stand in the order of the schema, and as often as it lets them.

use super::Unfit;
use crate::schema::{Beside, Child, Element};

/// What was seen of the children of an element, which come one after the other. It remembers one place, so a child costs one look into the table however many there are.
pub(super) struct Order {
    element: &'static Element,
    /// How many places are behind: the last of them is the one that was taken last.
    behind: usize,
}

impl Order {
    /// The order of the children of `element`, before the first of them.
    pub(super) fn of(element: &'static Element) -> Order {
        Order { element, behind: 0 }
    }

    /// Takes the child called `local`, which stands after those that were taken. → its place.
    pub(super) fn take(&mut self, local: &str) -> Result<&'static Child, Unfit> {
        let (number, place) = self.element.child(local).ok_or(Unfit::Child)?;
        let next = number.saturating_add(1);
        if next < self.behind {
            return Err(Unfit::Order);
        }
        if next == self.behind {
            return if place.is_many { Ok(place) } else { Err(Unfit::Many) };
        }
        let may_stand = match place.beside {
            Beside::Nothing => true,
            Beside::After => number == self.behind,
            Beside::InsteadOf(places) => self.behind.saturating_add(places) <= number,
        };
        if !may_stand {
            return Err(Unfit::Child);
        }
        self.pass(number)?;
        self.behind = next;
        Ok(place)
    }

    /// Ends the children: what must be there and was not seen is missing.
    pub(super) fn end(&self) -> Result<(), Unfit> {
        self.pass(usize::MAX)
    }

    /// Passes the places from the last one that was taken up to `number`, of which none may be one that must be taken.
    fn pass(&self, number: usize) -> Result<(), Unfit> {
        let mut passed = self.element.children().enumerate().skip(self.behind).take_while(|(at, _)| *at < number);
        if passed.any(|(_, place)| place.is_required) { Err(Unfit::Missing) } else { Ok(()) }
    }
}
