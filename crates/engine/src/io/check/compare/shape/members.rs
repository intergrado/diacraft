//! The members of a group whose turn, flips or frame the file does not hold, each judged by where it stands on the page.

use std::cell::OnceCell;

use diacraft_doc::ShapeRef;

use super::super::super::class::Class;
use super::super::super::meter::Stop;
use super::super::place::Place;
use super::super::{Compare, RESOLVE_STEPS, page_of_owner};
use crate::draw::Reader;

/// How far a corner may stand from where the drawing has it, in inches: a file stores a length in a unit of its own (0.01 mm at the coarsest), and a corner of a turned member is worked out from six.
const SAME_CORNER: f64 = 2e-3;

/// The cells that say where a shape stands in its group and which way it is turned there.
const STANDS: [&str; 9] = ["PinX", "PinY", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// The readers of the two drawings, each made for the first member that is asked for, and what was found of the shape in hand.
#[derive(Default)]
pub(in super::super) struct Members<'d, 'p> {
    before: OnceCell<Reader<'d>>,
    /// That of the file, or of the part of it that is compared.
    after: OnceCell<Reader<'p>>,
    /// The shape in hand is a member of a group whose frame the save said it did not keep, and its four corners are on the page where the drawing has them.
    pub(in super::super) stands: bool,
}

impl<'d> Members<'d, '_> {
    /// These for another part of the file, whose shapes are read anew.
    pub(in super::super) fn of_a_part<'f>(self) -> Members<'d, 'f> {
        Members { before: self.before, after: OnceCell::new(), stands: false }
    }

    /// Whether the cell at `place` says where the shape in hand stands in its group, which the file says otherwise for a member that stands on the page where it stood.
    pub(in super::super) fn says_place(&self, place: &Place<'_>) -> bool {
        self.stands && place.section.is_none() && STANDS.contains(&place.name)
    }
}

impl Compare<'_, '_> {
    /// Whether the shape at `at` is a member, at any depth, of **a group whose frame the save said it did not keep**, and stands on the page where the drawing has it. The file holds such a group as its
    /// members, each turned and flipped as the page shows it, so the cells of a member say another place in another frame, which is the same place. One that stands elsewhere is compared cell by cell.
    pub(in super::super) fn stands_on_its_place(&mut self, at: &(ShapeRef, ShapeRef)) -> Result<bool, Stop> {
        let depth = at.0.path.len();
        let Some(page) = page_of_owner(at.0.owner).filter(|_| depth > 1) else { return Ok(false) };
        self.step(depth.saturating_mul(RESOLVE_STEPS))?;
        let unkept = (1..depth).any(|k| {
            let group = at.0.path.get(..k).map(|path| ShapeRef { owner: at.0.owner, path: path.to_vec() });
            group
                .and_then(|group| Some(self.resolver_before().shape(&group)?.id))
                .is_some_and(|id| self.said_of((page, id)) & Class::Geometry.bit() != 0)
        });
        if !unkept {
            return Ok(false);
        }
        self.step(depth.saturating_mul(RESOLVE_STEPS).saturating_mul(2))?;
        let before = self.members.before.get_or_init(|| Reader::new(self.before));
        let after = self.members.after.get_or_init(|| Reader::new(self.resolver_after().document()));
        let near = |(was, is): (&(f64, f64), &(f64, f64))| (was.0 - is.0).abs() <= SAME_CORNER && (was.1 - is.1).abs() <= SAME_CORNER;
        Ok(before.corners(&at.0).iter().zip(&after.corners(&at.1)).all(near))
    }

    /// The classes that the saves of the file said of a shape, by its page and its number ([`super::super::super::Said`]).
    pub(in super::super) fn said_of(&self, shape: (u32, u32)) -> u32 {
        let said = self.splice.as_ref().map_or(&self.told.muted, |splice| &splice.now.muted);
        said.get(&shape).copied().unwrap_or(0)
    }
}
