//! The order of inheritance: which sheets a cell is looked for on after the sheet's own. It is said here alone, for a cell and for a whole section.
//!
//! **A shape's own style goes before its master**. Where a shape that stands for a shape of a master holds a link of its own for a family, a cell of that family is looked for along that link
//! first, down to the root style, then on the master's shape, then along the link of the master's shape. The link is what counts, also where it names the style that the master's shape names. The
//! root holds nearly every cell of the three families, so such a shape takes hardly anything of that family from its master.

use super::{MasterLink, MasterStep, Resolved, Resolver, Source, Walk, Warnings};
use crate::catalogue::{CellClass, Family};
use crate::sheet::sheet_ref::{ShapeRef, SheetRef};
use crate::sheet::{CellAddr, Links, Lookup, Sheet};

/// Where a cell is looked for, in order, after the sheet's own: what R32 says for the class of the cell and the kind of sheet.
pub(super) struct Plan<'a> {
    /// The styles of the shape's own link, where they go before its master.
    pub(super) own: Option<StylePlan>,
    /// The master step and the sheet of the master shape.
    pub(super) master: Option<(MasterStep, &'a Sheet)>,
    /// The style chain.
    pub(super) styles: Option<StylePlan>,
    /// The root style.
    pub(super) root: bool,
}

/// A walk along the links of a family, from the style `start`.
#[derive(Clone, Copy)]
pub(super) struct StylePlan {
    pub(super) family: Family,
    pub(super) start: Option<u32>,
    /// Whether a style that leaves the family out is passed over.
    pub(super) check_flags: bool,
}

/// What a step of a walk found.
pub(super) enum Step {
    /// Nothing that ends the search.
    On,
    /// The cell that ends it.
    Found,
    /// The row or the section of the cell, deleted.
    Deleted,
}

/// The two walks along style links that a cell of a family takes on a shape: the one before its master, if any, and the one after it.
struct ShapeStyles {
    own: Option<StylePlan>,
    after: StylePlan,
}

impl<'a> Resolver<'a> {
    /// What is looked for after the sheet's own, for a cell of this class on this kind of sheet: the one place the order of inheritance is written.
    pub(super) fn plan(&self, sheet: &SheetRef, local: &'a Sheet, class: CellClass, warnings: &mut Warnings) -> Plan<'a> {
        let along = |family, check_flags| StylePlan { family, start: local.links.get(family), check_flags };
        match sheet {
            SheetRef::Shape(at) => {
                // A class with no master step (`page-sheet`, `local-only`) takes none.
                let master = (!matches!(class, CellClass::PageSheet | CellClass::LocalOnly))
                    .then(|| match self.master_link(at) {
                        MasterLink::Found(step) => self.shape(&step.shape).map(|s| (step, &*s.sheet)),
                        MasterLink::Dangling(w) => {
                            warnings.add(w);
                            None
                        }
                        MasterLink::None => None,
                    })
                    .flatten();
                let styles = class.family().map(|family| match &master {
                    Some((_, theirs)) => self.styles_of_instance(family, local.links.get(family), theirs.links.get(family)),
                    None => ShapeStyles { own: None, after: along(family, true) },
                });
                let root = matches!(class, CellClass::StyleAny | CellClass::Unlisted | CellClass::PageSheet);
                let (own, styles) = styles.map_or((None, None), |styles| (styles.own, Some(styles.after)));
                Plan { own, master, styles, root }
            }
            SheetRef::Style(id) => {
                let styles = match class {
                    CellClass::FillFamily | CellClass::LineFamily | CellClass::TextFamily => class.family().map(|family| along(family, true)),
                    CellClass::StyleFlag(family) => Some(along(family, false)),
                    _ => None,
                };
                let root = *id != 0 && matches!(class, CellClass::StyleAny | CellClass::Unlisted | CellClass::PageSheet);
                Plan { own: None, master: None, styles, root }
            }
            // A page sheet, a master's page sheet and the document sheet: no master, and the links are not walked (
            // `page-sheet`, of the page batch; E6 leaves the document sheet open and it is read the same way).
            SheetRef::Page(_) | SheetRef::Master(_) | SheetRef::Document => Plan { own: None, master: None, styles: None, root: true },
        }
    }

    /// The walks along style links of a shape that stands for a shape of a master, from its own link and that shape's: the one condition for the shape's own style to go before its master.
    fn styles_of_instance(&self, family: Family, own: Option<u32>, theirs: Option<u32>) -> ShapeStyles {
        let along = |start| StylePlan { family, start, check_flags: true };
        let first = own.is_some_and(|style| !self.leaves_out(style, family));
        // A link that is none for the family is still the way to a style where the master's shape names none.
        ShapeStyles { own: first.then(|| along(own)), after: along(if first { theirs } else { theirs.or(own) }) }
    }

    /// The shape of the master that the shape at `at` takes the cell at `addr` from, where that master holds it and the shape does not; `None` where a style of the shape's own says the cell first.
    pub fn master_of_cell(&self, at: &ShapeRef, addr: &CellAddr) -> Option<MasterStep> {
        let step = self.master_step(at).ok()??;
        // A shape with no link of its own, as nearly every one is, takes what its master holds, and is not looked at.
        let has_a_link = self.shape(at)?.sheet.links != Links::default();
        let is_hidden = |found: Resolved<'_>| matches!(found.formula.source, Source::Style { .. });
        let hidden = has_a_link && self.resolve(&SheetRef::Shape(at.clone()), addr).is_some_and(is_hidden);
        (!hidden).then_some(step)
    }

    /// Whether the style `id` leaves `family` out, so that a link to it is no link. A style that is not there leaves nothing out: the walk along the link says that it is missing.
    pub fn leaves_out(&self, id: u32, family: Family) -> bool {
        self.style(id).is_some_and(|style| !self.style_enabled(style, family))
    }

    /// The sheets a cell of this class is looked for on, in order, nearest first: the sheet itself, the styles of a shape's own link where they go before its master, its master shape, the style
    /// chain and the root. What `effective_rows` and `effective_sections` merge.
    pub(super) fn layers(&self, sheet: &SheetRef, class: CellClass) -> Option<Vec<(Source, &'a Sheet)>> {
        let local = self.sheet(sheet)?;
        let mut warnings = Warnings::default();
        let plan = self.plan(sheet, local, class, &mut warnings);
        let mut layers = vec![(Source::Local, local)];
        let styles = |layers: &mut Vec<(Source, &'a Sheet)>, along: StylePlan| {
            layers.extend(self.style_chain(along).map(|style| (Source::Style { id: style.id, family: Some(along.family) }, &*style.sheet)));
        };
        if let Some(own) = plan.own {
            styles(&mut layers, own);
        }
        if let Some((step, master_sheet)) = plan.master {
            layers.push((Source::Master(step.shape), master_sheet));
        }
        if let Some(after) = plan.styles {
            styles(&mut layers, after);
        }
        if plan.root
            && let Some(root) = self.style(0)
        {
            layers.push((Source::Style { id: 0, family: None }, &*root.sheet));
        }
        Some(layers)
    }

    /// Looks for the cell at `addr` along the styles of `along`, noting on `walk` what it meets.
    pub(super) fn look_along(&self, along: StylePlan, addr: &CellAddr, walk: &mut Walk<'a>) -> Step {
        let mut chain = self.style_chain(along);
        for style in &mut chain {
            match self.lookup(&style.sheet, addr) {
                Lookup::Deleted => return Step::Deleted,
                Lookup::Found(cell) => {
                    if walk.visit(Source::Style { id: style.id, family: Some(along.family) }, cell) {
                        return Step::Found;
                    }
                }
                Lookup::Missing => {}
            }
        }
        walk.warnings.add(chain.warnings);
        Step::On
    }
}
