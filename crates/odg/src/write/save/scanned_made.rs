//! **One scan of each part of the file a save made** ([`ScannedMade`]), which the checks that look at its bytes share: a scan walks every tag of a part, and the part of a page of thousands of shapes is
//! a hundred megabytes and more.

use std::borrow::Cow;

use crate::limits::Limits;
use crate::write::markup::scan::{Ask, PartKind, Scan, scan_part_asking};
use crate::write::splice::package::parts::Made;
use crate::write::splice::styles::pages::PagesPlan;
use crate::write::{PartOut, WriteError, WriteWork};

/// The two parts of the file made that hold shapes, each scanned once for all that the checks look for in it.
pub(in crate::write) struct ScannedMade<'b> {
    /// `None` for a part that the package does not hold.
    pub(in crate::write) content: Option<ScannedPart<'b>>,
    pub(in crate::write) styles: Option<ScannedPart<'b>>,
}

/// A part of the file made, and where its elements are.
pub(in crate::write) struct ScannedPart<'b> {
    pub(in crate::write) bytes: Cow<'b, [u8]>,
    pub(in crate::write) scan: Scan,
}

impl<'b> ScannedMade<'b> {
    /// Opens the file made and scans its parts for what the splice of each wrote (`outs`): its styles and faces, and the shapes whose texts or outlines it wrote. Both are asked for the names of
    /// their pages, master pages and layouts too when a page was edited (`pages`), as [`check_pages`](crate::write::check_pages) asks.
    pub(in crate::write) fn of(
        bytes: &'b [u8],
        flat: bool,
        outs: &[(PartKind, PartOut)],
        pages: &PagesPlan,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<ScannedMade<'b>, WriteError> {
        let pages = !(pages.plans.is_empty() && pages.new_masters.is_empty());
        let mut made = Made::open(bytes, flat, limits, work)?;
        let mut scanned = |kind: PartKind, name: &str| -> Result<Option<ScannedPart<'b>>, WriteError> {
            let Some(bytes) = made.part(name, work)? else { return Ok(None) };
            let scan = scan_part_asking(&bytes, kind, &ask_of(kind, outs, pages), limits, work)
                .map_err(|e| WriteError::SelfCheck(format!("{name} does not scan: {e}")))?;
            Ok(Some(ScannedPart { bytes, scan }))
        };
        Ok(ScannedMade { content: scanned(PartKind::Content, "content.xml")?, styles: scanned(PartKind::Styles, "styles.xml")? })
    }

    /// The part of `kind`, or a failed check in `words` when the package does not hold it.
    pub(in crate::write) fn part(&mut self, kind: PartKind, words: &str) -> Result<&mut ScannedPart<'b>, WriteError> {
        let part = match kind {
            PartKind::Content => self.content.as_mut(),
            PartKind::Styles => self.styles.as_mut(),
        };
        part.ok_or_else(|| WriteError::SelfCheck(words.to_owned()))
    }
}

/// What the checks look for in the part of `kind`.
fn ask_of(kind: PartKind, outs: &[(PartKind, PartOut)], pages: bool) -> Ask {
    let mut ask = Ask { styles: pages, ..Ask::default() };
    for (_, out) in outs.iter().filter(|(of, _)| *of == kind) {
        ask.styles |= !(out.styles.is_empty() && out.faces.is_empty());
        ask.inside.extend(out.texts.iter().map(|(page, ordinal, _)| (*page, *ordinal)));
        ask.inside.extend(out.kid_edits.iter().map(|(page, ordinal, _)| (*page, *ordinal)));
    }
    ask
}
