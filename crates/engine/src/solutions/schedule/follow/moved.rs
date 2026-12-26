//! How an edit moved what other shapes go along with, and where each of those then belongs.

use diacraft_doc::ShapeRef;

use super::lie::Lie;
use super::mark::Mark;
use super::part;
use super::stand::{Goal, Stand};
use crate::draw::Reader;
use crate::draw::route::P;

/// How the edit moved a leader.
pub(super) enum Moved {
    /// How a timeline lay and how it lies, and its dates.
    Timeline { was: Lie, is: Lie, dates: Option<(f64, f64)> },
    /// How far a frame went on the page.
    Frame(P),
}

impl Moved {
    /// Where a shape that goes along belongs, `None` when it is left where the edit put it. The shape is told as it was before the edit and as it is.
    pub(super) fn goal(&self, (old, was): (&Reader<'_>, &ShapeRef), (new, is): (&Reader<'_>, &ShapeRef), grew: bool, near: f64) -> Option<Goal> {
        let stands = (Stand::read(old, was), Stand::read(new, is));
        match self {
            Moved::Timeline { was: lay, is: lies, dates } => Some(Mark::read(new, is, *dates).goal((lay, lies), (&stands.0, &stands.1), grew, near)),
            Moved::Frame(by) => part::goal((&stands.0, &stands.1), *by, grew, near),
        }
    }
}
