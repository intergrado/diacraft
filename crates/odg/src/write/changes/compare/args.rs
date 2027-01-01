//! The parameter struct of comparing a page with its baseline.

use diacraft_doc::Page;

use super::Fills;
use super::document::in_file::InFile;
use super::masters_changed::ChangedMasters;
use super::shadow_defaults::ShadowDefaults;
use crate::index::PageShapes;
use crate::limits::Limits;
use crate::write::elements::layers::{LayerWrites, NewLayer};
use crate::write::styling::stylemap::PageEdit;

/// The arguments of [`super::compare_page`].
pub(super) struct ComparePage<'a, 'd> {
    pub(super) fills: &'a Fills<'d>,
    pub(super) shadows: &'a ShadowDefaults<'d>,
    pub(super) at: usize,
    pub(super) doc: &'d Page,
    pub(super) base: &'d Page,
    /// The page as the file reads, where `base` is the model that a save made or changed the page with.
    pub(super) file: Option<&'d Page>,
    pub(super) indexes: (&'a PageShapes, &'a PageShapes),
    /// What the read of the file says of the shapes of `base`.
    pub(super) in_file: InFile<'a>,
    pub(super) size: Option<PageEdit>,
    pub(super) markup: Option<std::sync::Arc<diacraft_doc::Section>>,
    pub(super) added: &'a [NewLayer],
    /// What the save writes for the layers of the page that were renamed or removed; `None` for a page of new shapes.
    pub(super) writes: Option<&'a LayerWrites>,
    /// The shapes of the masters whose outline is not as the file has it; `None` for a page of new shapes.
    pub(super) masters: Option<&'a ChangedMasters>,
    pub(super) limits: &'a Limits,
}

impl<'a, 'd> ComparePage<'a, 'd> {
    /// The page `doc` that the file lacks, the `at`th of the model, compared with `blank`, a page of its own with no shapes, whose index is `none`: every shape of it is a new one. The fills and the
    /// shadows are the drawing's.
    pub(super) fn of_new(
        (fills, shadows): (&'a Fills<'d>, &'a ShadowDefaults<'d>),
        (at, doc, blank): (usize, &'d Page, &'d Page),
        none: &'a PageShapes,
        (markup, added): (Option<std::sync::Arc<diacraft_doc::Section>>, &'a [NewLayer]),
        limits: &'a Limits,
    ) -> ComparePage<'a, 'd> {
        ComparePage {
            fills,
            shadows,
            at,
            doc,
            base: blank,
            file: None,
            indexes: (none, none),
            in_file: InFile::as_read(none),
            size: None,
            markup,
            added,
            writes: None,
            masters: None,
            limits,
        }
    }
}
