//! What the shapes of one page showed in the file, for the shapes that may show it otherwise now though their own cells are as they were: their shadows, and what else a cell of
//! their masters gives them.

use std::borrow::Cow;

use diacraft_doc::{Document, Page, Resolver, Shape, ShapeRef, Sheet, Value};

use super::Pair;
use super::args::ComparePage;
use super::shadow_defaults::ShadowDefaults;
use crate::write::WriteWork;
use crate::write::styling::shadow::{Places, shown_unless, shows_another};

/// What the shapes of one page are asked about the file by, their shadows above all.
pub(super) struct PageShadows<'a> {
    /// Something that gives the shapes of the page a shadow changed, so that each shape is asked. Else only one that names another master or style sheet than in the file is.
    changed: bool,
    defaults: &'a ShadowDefaults<'a>,
    /// The page of the file, where its shapes are, and what they show there. (A resolver makes nothing before it is asked.)
    page: &'a Page,
    places: Places,
    resolver: Resolver<'a>,
}

impl<'a> PageShadows<'a> {
    /// `file` is the drawing of the file with the page alone ([`ShadowDefaults::file_with`]).
    pub(super) fn new(ctx: &ComparePage<'a, 'a>, file: &'a Document, work: &mut WriteWork) -> PageShadows<'a> {
        // A page that the file lacks, or has with no shape, has nothing to ask.
        let changed = !ctx.base.shapes.is_empty() && ctx.shadows.changed_for(ctx.doc, ctx.base, &mut work.cells_compared);
        PageShadows { changed, defaults: ctx.shadows, page: ctx.base, places: Places::default(), resolver: Resolver::new(file) }
    }

    /// Whether the shape `now` of the model may show another shadow than `was`, the shape of the file it is, though its own shadow cells are the same.
    pub(super) fn asks(&self, was: &Shape, now: &Shape) -> bool {
        self.changed || was.master != now.master || was.master_shape != now.master_shape || was.sheet.links.fill != now.sheet.links.fill
    }

    /// The shadow the shape of `pair`, at `at` in the model, shows now, whatever says it: `None` where the file showed the same. The shape is counted.
    pub(super) fn followed<'s>(&self, pair: &Pair<'s>, at: &ShapeRef, work: &mut WriteWork) -> Option<Cow<'s, Sheet>> {
        work.shadows_compared = work.shadows_compared.saturating_add(1);
        let was_at = self.places.at(self.page, pair.base.id)?;
        let nobody = |_: u32, _: &str, _: &Value| false;
        let was = shown_unless(&self.resolver, &was_at, &pair.base.shape.sheet, &nobody);
        let now = shown_unless(pair.resolver, at, &pair.doc.shape.sheet, &nobody);
        shows_another(&was, &now).then_some(now)
    }

    /// What `ask` finds of the shape of the file with the `ID` `id`, by the cells the file gives it: `false` for one that is not on the file's page.
    pub(super) fn asks_the_file(&self, id: u32, ask: impl FnOnce(&Resolver<'a>, ShapeRef) -> bool) -> bool {
        self.places.at(self.page, id).is_some_and(|at| ask(&self.resolver, at))
    }

    /// The sheet the shadow of the shape of `pair`, at `at` in the model, is written from: its own, with what the markup of no style sheet says put over it.
    pub(super) fn written<'s>(&self, pair: &Pair<'s>, at: &ShapeRef, work: &WriteWork) -> Cow<'s, Sheet> {
        shown_unless(pair.resolver, at, &pair.doc.shape.sheet, &|style, name, value| self.defaults.said(&work.file_styles, (style, name), value))
    }
}
