//! **A read that makes of each shape what the test says** (`crate::read::scope`): the drawing of the shapes kept, the index, and what was noted of the shapes let go of.

use diacraft_doc::{Connect, Document, Shape};

use crate::error::OdgError;
use crate::index::PageSource;
use crate::limits::Limits;
use crate::read::scope::{PageNotes, Scope, read_scoped};
use crate::report::ReadReport;

/// What the read makes of a shape at the top level of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Skip,
    Note,
    Bare,
    BareWithNoPlace,
    Keep,
}

/// What a read by scope gave.
pub struct InParts {
    pub doc: Document,
    pub report: ReadReport,
    notes: Vec<PageNotes>,
}

impl InParts {
    /// The groups noted on the page `source`, each before its members: the group round it, and the group without its members.
    pub fn groups(&self, source: PageSource) -> Vec<(Option<u32>, &Shape)> {
        self.of(source).flat_map(|page| page.groups.iter().map(|group| (group.within, &group.own))).collect()
    }

    /// The glued ends noted on the page `source`: the row of each, and the place of the end.
    pub fn glue(&self, source: PageSource) -> Vec<(&Connect, Option<(f64, f64)>)> {
        self.of(source).flat_map(|page| page.glue.iter().map(|end| (&end.row, end.at))).collect()
    }

    fn of(&self, source: PageSource) -> impl Iterator<Item = &PageNotes> {
        self.notes.iter().filter(move |page| page.source == source)
    }
}

/// Reads the drawing in `bytes` within `limits`, and makes of each shape at the top level of a page what `choose` says of the page and of the shape's ordinal. As an open does, it takes the shapes that
/// stand for members left to a master out of the drawing, and has the index hold each page as it is then.
pub fn read(bytes: &[u8], limits: &Limits, choose: impl Fn(PageSource, u32) -> Part) -> Result<InParts, OdgError> {
    let choose = |source, ordinal| match choose(source, ordinal) {
        Part::Skip => Scope::Skip,
        Part::Note => Scope::Note,
        Part::Bare => Scope::Bare { places: true },
        Part::BareWithNoPlace => Scope::Bare { places: false },
        Part::Keep => Scope::Keep,
    };
    let (doc, mut report, notes) = read_scoped(bytes, limits, &choose);
    let mut doc = doc?;
    crate::members::from_master::take_out(&mut doc, &mut report.index);
    report.index.hold_as_read(&doc);
    Ok(InParts { doc, report, notes })
}

/// `shape` with no more than a save asks of a shape whose page the save before made or changed, its place among it where `places` says so.
pub fn bare(shape: &Shape, places: bool) -> Shape {
    crate::write::save::bare_shape::bare(shape, places)
}
