//! The shapes of a page that follow the `Theme` style already, and the repair of the masters they stand for when a theme is chosen again (`docs/commands/themes.md`).

use std::collections::BTreeSet;

use diacraft_doc::{Document, Links, Owner, Shape, ShapeRef, SheetRef};

use super::super::masters::{Figures, MasterShape, meets_another, plain_shades, square_instance, square_master};
use super::{MAX_THEMED_SHAPES, PagePlan};
use crate::draw::Problem;
use crate::draw::layers::Locks;
use crate::draw::worked::Worked;

/// What the shapes of a page that follow the `Theme` style already stand for.
#[derive(Default)]
pub(super) struct Standing {
    /// The masters through which they follow it.
    masters: BTreeSet<u32>,
    /// The shapes that link it themselves and hold no `Rounding`: their places on the page, and the shapes of masters they stand for.
    itself: Vec<(Vec<u32>, MasterShape)>,
}

impl Standing {
    /// Notes the shape at `path`, which stands for the shape `stood` of a master, where it follows the style `theme` for its line.
    pub(super) fn note(&mut self, path: &[u32], shape: &Shape, stood: Option<&(MasterShape, Links)>, theme: u32) {
        let Some((at, theirs)) = stood else { return };
        let own = shape.sheet.links.line;
        if own == Some(theme) {
            // As many as a theme is applied to at a time.
            if shape.sheet.cell("Rounding").is_none() && self.itself.len() < MAX_THEMED_SHAPES {
                self.itself.push((path.to_vec(), at.clone()));
            }
        } else if theirs.line == Some(theme) && own.is_none() {
            self.masters.insert(at.master);
        }
    }
}

/// Squares the parts that meet of the built-in masters that the shapes of `plans` follow the style through already, and of the shapes that link it themselves, and keeps the shades of the masters
/// plain: what a theme chosen again repairs in a drawing whose masters were linked and hold no 0. A shape on a locked layer is not written into. → the pages whose shapes changed.
pub(super) fn mend(doc: &mut Document, plans: &[PagePlan], figures: &mut Figures) -> Result<Vec<u32>, Problem> {
    let linked: BTreeSet<u32> = plans.iter().flat_map(|plan| plan.standing.masters.iter().copied()).collect();
    let mut mended = BTreeSet::new();
    for master in linked {
        let (squared, plain) = (square_master(doc, master, figures)?, plain_shades(doc, master, figures)?);
        if squared || plain {
            mended.insert(master);
        }
    }
    let mut pages = Vec::new();
    for plan in plans {
        let alone = mend_alone(doc, plan, figures)?;
        if alone || !plan.standing.masters.is_disjoint(&mended) {
            pages.push(plan.page);
        }
    }
    Ok(pages)
}

/// Squares the shapes of `plan` that link the style themselves and meet another part. → whether any was.
fn mend_alone(doc: &mut Document, plan: &PagePlan, figures: &mut Figures) -> Result<bool, Problem> {
    let mut open = Vec::new();
    {
        let (worked, mut locks) = (Worked::new(doc), Locks::default());
        for (path, at) in &plan.standing.itself {
            if !meets_another(doc, at, figures) {
                continue;
            }
            let place = ShapeRef { owner: Owner::Page(plan.page), path: path.clone() };
            let Some(shape) = doc.shape(&place) else { continue };
            if locks.of(&worked, plan.page, shape, || SheetRef::Shape(place.clone()))?.is_none() {
                open.push((path, at));
            }
        }
    }
    let mut any = false;
    for (path, at) in open {
        any |= square_instance(doc, plan.page, path, at, figures)?;
    }
    Ok(any)
}
