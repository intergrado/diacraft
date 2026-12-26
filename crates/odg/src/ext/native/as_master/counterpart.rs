//! The shape of a master that a shape stands for, and the item that says what the two have in common.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{FormulaSlot, Resolver, Section, Shape, ShapeRef, Sheet};

use super::{MasterOutlines, SaidItem, by_number, is_outline};
use crate::ext::as_master::{AsMaster, SectionWay};
use crate::ext::names::Gone;
use crate::ext::native::Frame;
use crate::ext::native::frame_of_master::FrameOfMaster;
use crate::ext::payload::{MOST_ITEM_BYTES, Tier2};
use crate::ext::tier3::FRAME_TOLERANCE;
use crate::paper::of_paper;
use crate::write::LeftSections;
use crate::write::elements::own::{cell_number, section_same};
use crate::write::markup::lengths::rounded;

/// How far apart the frame written and the shape's own size may be, in inches, for the item's size to be both.
const SIZE_TOLERANCE: f64 = 1e-9;

/// The shape of a master that a shape stands for, with what the save knows of the sections of both.
pub(crate) struct Counterpart<'a> {
    pub(super) shape: &'a Arc<Shape>,
    /// The `ID` of the shape's page.
    pub(super) page: u32,
    pub(super) left: &'a LeftSections,
    pub(super) outlines: &'a mut MasterOutlines,
}

impl<'a> Counterpart<'a> {
    /// The counterpart of the shape at `at`, on the page `page`; `None` for a shape that stands for none.
    pub(crate) fn of(
        resolver: &Resolver<'a>,
        (at, page): (&ShapeRef, u32),
        left: &'a LeftSections,
        outlines: &'a mut MasterOutlines,
    ) -> Option<Counterpart<'a>> {
        let step = resolver.master_step(at).ok()??;
        Some(Counterpart::found(resolver.shape(&step.shape)?, page, left, outlines))
    }

    /// The counterpart `shape` of a shape on the page `page`, which the comparison of the drawing with its file found.
    pub(crate) fn found(shape: &'a Arc<Shape>, page: u32, left: &'a LeftSections, outlines: &'a mut MasterOutlines) -> Counterpart<'a> {
        Counterpart { shape, page, left, outlines }
    }

    /// The cells of the frame of `shape` that have their formulas from the counterpart.
    pub(crate) fn frame(&mut self, shape: &Shape) -> Option<FrameOfMaster> {
        FrameOfMaster::of(&shape.sheet, self.shape, self.outlines)
    }

    /// Puts the item into the tier 2 of the new shape `shape`, written with the frame `frame`, and takes out of it the sections the item says and what of the outline `gone` says is gone. **Nothing
    /// changes** for a shape whose markup says its outline, one that is no box of its own size, and one with no section of the master's.
    pub(in crate::ext::native) fn put_item(mut self, t: &mut Tier2, shape: &Shape, frame: &Frame, gone: &mut Vec<Gone>) {
        let Frame::TwoD { w, h, .. } = *frame else { return };
        let of_size = |name: &str, written: f64| {
            shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|own| (own - written).abs() <= SIZE_TOLERANCE)
        };
        if !t.sections.iter().any(is_outline) || !of_size("Width", w) || !of_size("Height", h) {
            return;
        }
        // An outline that a new shape does not hold is in its markup neither, and nothing says it.
        if let Some(said) = self.said(shape, (w, h), |_, own| own.is_some()) {
            said.put(t, shape, gone);
        }
    }

    /// What an item says of `shape`, a shape of the file whose data there says `was`: the size and the values the shape has now, and the outlines that are its master's now (
    /// item 8). **An outline that the file carries whole, or says by its path alone, stays so** while the shape holds it as the file does (item 11). `None` where no outline is to be said, and where no
    /// item can be written: every outline is then carried whole.
    pub(crate) fn said_again(mut self, shape: &Shape, was: &Tier2) -> Option<SaidItem> {
        let size = size_of(&shape.sheet)?;
        let mut carried: HashMap<Option<u32>, &Arc<Section>> = HashMap::new();
        for section in was.sections.iter().filter(|section| is_outline(section)) {
            carried.entry(section.ix).or_insert(section);
        }
        if was.as_master.is_none() && carried.is_empty() {
            return None;
        }
        let mut steps: u64 = 0;
        let said = self.said(shape, size, |ix, own| match carried.get(&ix) {
            Some(whole) => holds_inherited(whole, &mut steps) || own.is_none_or(|own| !section_same(whole, own, &mut steps)),
            None => was.as_master.is_some(),
        });
        self.outlines.steps = self.outlines.steps.saturating_add(usize::try_from(steps).unwrap_or(usize::MAX));
        let mut said = said?;
        // A size that the markup gives back within the rounding of another program is the one the file says.
        if let Some(before) = was.as_master.as_ref().filter(|before| is_near(before.size, said.item.size)) {
            said.item.size = before.size;
        }
        Some(said)
    }

    /// What an item of the size `size` says of `shape`: of the master's outlines that `asks` names, by the number and what the shape holds with it, those that the shape has from its master. `None`
    /// where there is none, and for an item past the bound. The size is said as a length ([`rounded`]): one that the program worked out by another sum is the same item.
    fn said(&mut self, shape: &Shape, size: (f64, f64), mut asks: impl FnMut(Option<u32>, Option<&Arc<Section>>) -> bool) -> Option<SaidItem> {
        let master = self.shape;
        let (own, theirs) = (by_number(shape), by_number(master));
        let (mut sections, mut held) = (Vec::new(), Vec::new());
        for section in master.sheet.sections.iter().filter(|section| is_outline(section)) {
            let Some(Some(theirs)) = theirs.get(&section.ix) else { continue };
            // (A number that two sections have says neither of them.)
            let own = match own.get(&section.ix) {
                Some(None) => continue,
                held => held.copied().flatten(),
            };
            if !asks(section.ix, own) {
                continue;
            }
            let Some(own) = own else {
                sections.push(SectionWay::Inherits(section.ix));
                continue;
            };
            let Some(values) = self.outlines.values(own, theirs) else { continue };
            if self.left.contains(&(self.page, shape.id, section.ix)) {
                sections.push(SectionWay::Inherits(section.ix));
            } else {
                sections.push(SectionWay::Copy(section.ix, values));
                held.push(Arc::clone(own));
            }
        }
        if sections.is_empty() {
            return None;
        }
        let item = AsMaster { stamp: self.outlines.stamp(master), size: (rounded(size.0), rounded(size.1)), sections };
        item.text().is_some_and(|text| text.len() <= MOST_ITEM_BYTES).then_some(SaidItem { item, held })
    }
}

/// The width and the height of a shape that is a box of its own size: finite numbers, neither below 0.
fn size_of(sheet: &Sheet) -> Option<(f64, f64)> {
    let side = |name: &str| cell_number(sheet, name).filter(|side| side.is_finite() && *side >= 0.0);
    Some((side("Width")?, side("Height")?))
}

/// Whether two sizes are one to a reader: half of what it allows a frame, so that the rounding of a program that writes the file beside it leaves them one still.
fn is_near(was: (f64, f64), now: (f64, f64)) -> bool {
    let near = |was: f64, now: f64| (was - now).abs() <= of_paper(FRAME_TOLERANCE) / 2.0;
    near(was.0, now.0) && near(was.1, now.1)
}

/// Whether a cell of the section inherits its formula, as none does of a section that a file made before the item carries. A step for each cell looked at.
fn holds_inherited(section: &Section, steps: &mut u64) -> bool {
    section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())).any(|cell| {
        *steps = steps.saturating_add(1);
        cell.formula == FormulaSlot::Inherit
    })
}
