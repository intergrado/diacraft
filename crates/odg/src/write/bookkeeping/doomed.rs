//! What goes from the package with the shapes the model deleted, worked out from the references of the whole drawing.

use std::collections::HashMap;

use diacraft_container::xml_scan::is_utf16;

use super::objects::{Doomed, PartRefs, doomed};
use crate::limits::Limits;
use crate::package::Opened;
use crate::write::changes::compare::Diff;
use crate::write::markup::scan::{HrefAt, PartKind, scan_part};
use crate::write::{PartOut, WriteError, WriteWork};

/// The references of a part, and which elements of each of its pages are gone.
type Scanned = (Vec<HrefAt>, HashMap<u32, Vec<bool>>, Vec<(u32, u32)>);

/// What the save has written: what each part it wrote left, and the parts it made, by their names.
type Saved<'a> = (&'a [(PartKind, PartOut)], &'a HashMap<String, Vec<u8>>);

/// The entries and manifest rows that go with the shapes the model deleted, those whose picture was replaced among them. `made` are the parts the save has written, by their names: an
/// entry that a new element names stays, whatever the elements of the file named.
pub(in crate::write) fn doomed_entries(
    opened: &mut Opened<'_>,
    diff: &Diff,
    (outs, made): Saved<'_>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Doomed, WriteError> {
    let unpictured = outs.iter().any(|(_, out)| !out.unpictured.is_empty());
    if diff.pages.iter().all(|p| p.deleted.is_empty()) && diff.structure.deleted.is_empty() && !unpictured {
        return Ok(Doomed::default());
    }
    // What the whole drawing names, in both parts: a part the splice did not reach is scanned for its references alone.
    let mut scanned: Vec<Scanned> = Vec::new();
    for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
        match outs.iter().find(|(k, _)| *k == kind) {
            Some((_, out)) => scanned.push((out.hrefs.iter().map(clone_href).collect(), out.gone.clone(), out.unpictured.clone())),
            None => {
                let Some(at) = opened.archive.position(name) else { continue };
                let bytes = opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
                if is_utf16(&bytes) {
                    continue;
                }
                scanned.push((scan_part(&bytes, kind, limits, work)?.hrefs, HashMap::new(), Vec::new()));
            }
        }
    }
    let mut names: Vec<&str> = opened.archive.entries().iter().map(|e| e.name.as_str()).collect();
    names.sort_unstable();
    let found = doomed(&refs_of(&scanned), &names);
    if found.entries.is_empty() || (diff.pages.iter().all(|page| page.new.is_empty()) && diff.pages_plan.back.masters.is_empty()) {
        return Ok(found);
    }
    // The parts as they are written: every element in them stays.
    for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
        if let Some(bytes) = made.get(name) {
            scanned.push((scan_part(bytes, kind, limits, work)?.hrefs, HashMap::new(), Vec::new()));
        }
    }
    Ok(doomed(&refs_of(&scanned), &names))
}

fn refs_of(scanned: &[Scanned]) -> Vec<PartRefs<'_>> {
    scanned.iter().map(|(hrefs, gone, unpictured)| PartRefs { hrefs, gone, unpictured }).collect()
}

fn clone_href(h: &HrefAt) -> HrefAt {
    HrefAt { page: h.page, shape: h.shape, holder: h.holder, href: h.href.clone() }
}
