//! One part of the stencil: its name, its sizes, and what draws it.

use super::bends::{self, Bend};
use super::figure::Figure;
use super::tees::{self, Tee};
use super::{couplings, ends, flange, test_tee, trap, wyes};
use crate::draw::plumbing::STENCIL;

/// How many branches a part has, or that it has a smaller end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Branches {
    None,
    One,
    Two,
    /// No branch, and a size of its own for the small end of a reducer.
    Small,
}

/// What draws a part.
pub(super) enum Draws {
    Pipe,
    Bend(Bend),
    Tee(Tee),
    Wye,
    TestTee,
    Coupling,
    Reducer,
    Cleanout,
    Cap,
    PTrap,
    ClosetFlange,
}

/// A size of a part that its data hold: the row, and the places in the whole list of the first and the last size of its list and of the
/// one it starts at.
pub(super) struct SizeRow {
    pub row: &'static str,
    pub from: usize,
    pub to: usize,
    pub start: usize,
}

/// One part of the stencil.
pub(super) struct Part {
    /// The ordinal of its identity.
    pub at: u16,
    /// The master's id.
    pub id: &'static str,
    pub name: &'static str,
    /// Its own search words.
    pub words: &'static str,
    /// The places of the first and the last size of its list, and of the one it starts at.
    pub from: usize,
    pub to: usize,
    pub start: usize,
    /// What it starts as in `Service`.
    pub service: &'static str,
    pub branches: Branches,
    pub draws: Draws,
}

impl Part {
    /// What `User.Kind` holds: the master's id within the stencil.
    pub(super) fn kind(&self) -> &'static str {
        self.id.strip_prefix(STENCIL).and_then(|rest| rest.strip_prefix('.')).unwrap_or(self.id)
    }

    pub(super) fn is_pipe(&self) -> bool {
        matches!(self.draws, Draws::Pipe)
    }

    /// The part's `Size` row.
    pub(super) fn size_row(&self) -> SizeRow {
        SizeRow { row: "Size", from: self.from, to: self.to, start: self.start }
    }

    /// The row of the part's second size, the branch's or the small end's; `None` for a part of one size.
    pub(super) fn second_row(&self) -> Option<SizeRow> {
        match self.branches {
            Branches::None => None,
            Branches::One | Branches::Two => Some(SizeRow { row: "Branch", ..self.size_row() }),
            Branches::Small => Some(SizeRow { row: "Small", from: couplings::SMALL_FROM, to: couplings::SMALL_TO, start: couplings::SMALL_START }),
        }
    }

    /// How many ends it has.
    pub(super) const fn ends(&self) -> usize {
        match (&self.draws, self.branches) {
            (Draws::Cleanout | Draws::Cap | Draws::ClosetFlange, _) => 1,
            (_, Branches::One) => 3,
            (_, Branches::Two) => 4,
            _ => 2,
        }
    }

    /// Whether its two sides differ, so that it has Swap Sides.
    pub(super) const fn swaps(&self) -> bool {
        !matches!(
            (&self.draws, self.branches),
            (Draws::Pipe | Draws::Coupling | Draws::Cleanout | Draws::Cap | Draws::ClosetFlange, _) | (_, Branches::Two)
        )
    }

    /// What its views from above or from an end are called in the menu, in the order of `User.View` from 1: the other parts lie flat in
    /// a plan and look as from the side.
    pub(super) fn views(&self) -> &'static [&'static str] {
        match &self.draws {
            Draws::Bend(bend) if bend.turn.from_above => &["Inlet Toward You", "Inlet Away From You"],
            Draws::Tee(_) | Draws::TestTee | Draws::PTrap | Draws::ClosetFlange => &["From Above"],
            Draws::Cleanout => &["From the End"],
            _ => &[],
        }
    }

    /// The figure of a fitting; `None` for a pipe, which the generic build draws between its ends.
    pub(super) fn figure(&self) -> Option<Figure> {
        Some(match &self.draws {
            Draws::Pipe => return None,
            Draws::Bend(bend) => bends::figure(bend),
            Draws::Tee(tee) => tees::figure(tee),
            Draws::Wye => wyes::figure(self.branches == Branches::Two),
            Draws::TestTee => test_tee::figure(),
            Draws::Coupling => couplings::figure(),
            Draws::Reducer => couplings::reducer(),
            Draws::Cleanout => ends::cleanout(),
            Draws::Cap => ends::cap(),
            Draws::PTrap => trap::figure(),
            Draws::ClosetFlange => flange::figure(),
        })
    }
}
