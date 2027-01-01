//! What a scene keeps for the one built after it.
//!
//! The scene is built again after every change of the drawing, and nearly all the cells a build reads are the ones the build before read (a
//! page of 400 crops holds 5,000 shapes). **A top-level shape, and everything below it, is read once for as long as it is the very shape the
//! document holds**: the document shares what an edit did not write (`SharedVec`, `Arc<Shape>`), so a shape whose `Arc` is the one the last
//! build read has the cells it had, and so have its members; a shape an edit wrote is another `Arc`, and is read again. A read also depends on
//! the masters, the styles and the page's unit ([`Stamp`](super::stamp::Stamp)). **A shape that asked for a cell that holds a formula and no
//! saved value is never kept**, since what such a cell gives depends on any cell of the document (`Worked`). Numbers shared by the whole page
//! run down as it is read ([`Room`]): what is kept takes from them what its read took, and is kept only where the room left does not change
//! what the read gives ([`Took::stands_with`]).

mod room;

use room::Room;

use super::curves::Budget;
use super::{Item, Reading, Shared};

/// What reading one top-level shape, or the members it holds, took of the [`Room`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Spent {
    vertices: usize,
    bytes: usize,
    visits: usize,
}

/// Where a read begins: the room there is, the constructors refused for want of room so far, and the cells with a formula and no saved value asked for so far.
pub(super) struct Mark {
    room: Room,
    curves: Budget,
    exact: Budget,
    refused: usize,
    asked: u64,
}

/// What a read took of what the shapes of a page share, and whether the scene built after this one may keep what it gave.
#[derive(Clone, Copy, Debug)]
pub(super) struct Took {
    spent: Spent,
    /// What it took of the room for curves.
    curves: Budget,
    /// What it took of the room for the paths that a click is measured against.
    exact: Budget,
    /// Whether it asked for nothing of what the page shares, so that no limit of the page can bind it.
    free: bool,
    /// Whether no limit of the page bound the read (`Room::is_ample` at its end), and it asked for no cell that holds a formula and no saved value.
    stands: bool,
    /// The members it gave, for the read of a group's, and the points of the outlines it gave.
    members: usize,
    points: usize,
}

impl Took {
    /// The mark of a read that begins now.
    pub(super) fn begin(reading: &Reading<'_>) -> Mark {
        let shared = reading.shared;
        let (curves, exact) = (shared.curves.left(), shared.exact.left());
        Mark { room: Room::of(shared), curves, exact, refused: shared.refused(), asked: reading.worked.consulted() }
    }

    /// What the read that began at `mark` and gave `items`, of which `members` are a group's, took.
    pub(super) fn since(reading: &Reading<'_>, mark: &Mark, items: &[Item], members: usize) -> Took {
        let end = Room::of(reading.shared);
        let spent = mark.room.spent_to(end);
        let curves = mark.curves.less(reading.shared.curves.left());
        let exact = mark.exact.less(reading.shared.exact.left());
        let free = spent == Spent::default() && curves == Budget::default() && exact == Budget::default() && reading.shared.refused() == mark.refused;
        let points = items.iter().flat_map(|item| &item.outline).map(Vec::len).sum();
        let ample = end.is_ample() && reading.shared.curves.is_ample() && reading.shared.exact.is_ample();
        Took { spent, curves, exact, free, stands: (free || ample) && reading.worked.consulted() == mark.asked, members, points }
    }

    /// Whether the read, made now with what `shared` has left, would give what it gave: no limit bound it, and none would.
    pub(super) fn stands_with(&self, shared: &Shared) -> bool {
        let held = || Room::of(shared).spares(&self.spent) && shared.curves.spares(self.curves) && shared.exact.spares(self.exact);
        self.stands && (self.free || held())
    }
}

impl Shared {
    /// How many reads of constructors and curves were refused for want of room so far.
    fn refused(&self) -> usize {
        self.polylines.refused.get().saturating_add(self.curves.refused()).saturating_add(self.exact.refused())
    }

    /// Takes from what the page shares what a read whose result is kept took when it was made, so that the shapes after it read as they did, and counts what it gave as held.
    pub(super) fn keep(&self, took: &Took) {
        let take = |cell: &std::cell::Cell<usize>, by: usize| cell.set(cell.get().saturating_sub(by));
        take(&self.polylines.vertices, took.spent.vertices);
        take(&self.polylines.bytes, took.spent.bytes);
        take(&self.visits, took.spent.visits);
        self.curves.take(took.curves);
        self.exact.take(took.exact);
        self.hold(took);
    }

    /// Counts what a read gave as held.
    pub(super) fn hold(&self, took: &Took) {
        self.members.set(self.members.get().saturating_add(took.members));
        self.points.set(self.points.get().saturating_add(took.points));
    }

    /// Gives back what a read took, when what it gave is let go.
    pub(super) fn let_go(&self, took: &Took) {
        let give = |cell: &std::cell::Cell<usize>, by: usize| cell.set(cell.get().saturating_add(by));
        give(&self.polylines.vertices, took.spent.vertices);
        give(&self.polylines.bytes, took.spent.bytes);
        give(&self.visits, took.spent.visits);
        self.curves.give(took.curves);
        self.exact.give(took.exact);
        self.members.set(self.members.get().saturating_sub(took.members));
        self.points.set(self.points.get().saturating_sub(took.points));
    }
}
