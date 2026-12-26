//! A list whose free places are used again, so that a run holds what lives and not what ever lived.

use std::num::NonZeroU32;

/// Items at places that stay theirs. Each place counts its turns: one ends when its item goes or begins something new, and what was made for that
/// turn then finds nobody.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Slots<T> {
    slots: Vec<Slot<T>>,
    free: Vec<Place>,
}

/// One place. The count of its turns never comes round: each turn takes an event or a token, and a run has far fewer of both than the count holds.
#[derive(Clone, Debug, PartialEq)]
struct Slot<T> {
    turn: u32,
    item: Option<T>,
}

/// A place in the list, counted from 1, so that `Option<Place>` is no larger than a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place(pub(super) NonZeroU32);

/// One turn of a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Turn {
    pub(super) place: Place,
    number: u32,
}

impl<T> Slots<T> {
    /// Puts `item` in a free place, or in a new one. `None` when there are more items than places can be counted, which no limit of a run allows.
    pub(super) fn put(&mut self, item: T) -> Option<Place> {
        if let Some(place) = self.free.pop() {
            self.slots.get_mut(index(place))?.item = Some(item);
            return Some(place);
        }
        let place = Place(NonZeroU32::new(u32::try_from(self.slots.len()).ok()?.checked_add(1)?)?);
        self.slots.push(Slot { turn: 0, item: Some(item) });
        Some(place)
    }

    /// Takes the item at `place` out and ends its turn.
    pub(super) fn take(&mut self, place: Place) -> Option<T> {
        let slot = self.slots.get_mut(index(place))?;
        let item = slot.item.take()?;
        slot.turn = slot.turn.wrapping_add(1);
        self.free.push(place);
        Some(item)
    }

    pub(super) fn get(&self, place: Place) -> Option<&T> {
        self.slots.get(index(place))?.item.as_ref()
    }

    pub(super) fn get_mut(&mut self, place: Place) -> Option<&mut T> {
        self.slots.get_mut(index(place))?.item.as_mut()
    }

    /// Ends the turn of `place` and begins the next with the same item.
    pub(super) fn renew(&mut self, place: Place) {
        if let Some(slot) = self.slots.get_mut(index(place)) {
            slot.turn = slot.turn.wrapping_add(1);
        }
    }

    /// The turn that `place` is in, while an item is there.
    pub(super) fn turn(&self, place: Place) -> Option<Turn> {
        self.slots.get(index(place)).filter(|slot| slot.item.is_some()).map(|slot| Turn { place, number: slot.turn })
    }

    /// Every item, in the order of the places.
    pub(super) fn each(&self) -> impl Iterator<Item = &T> {
        self.slots.iter().filter_map(|slot| slot.item.as_ref())
    }
}

impl<T> Default for Slots<T> {
    fn default() -> Self {
        Self { slots: Vec::new(), free: Vec::new() }
    }
}

fn index(place: Place) -> usize {
    place.0.get() as usize - 1
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/slots/tests.rs"]
mod tests;
