//! **The body of a drawing that an old writer made is `office:graphics`** (LibreOffice 3.4): the reader takes it as `office:drawing`, and a save writes
//! `office:drawing`. A save renames the two tags of the element in the file's own bytes before it looks at them, so that what follows knows one name.

mod bindings;

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::limits::XmlLimits;
use diacraft_container::xml_scan::{AttrSpan, Tag, TagKind, scan_tags, tag_attributes};

use self::bindings::Bindings;
use super::Package;
use crate::Limits;
use crate::ns::OFFICE;

/// The local name of the body element that the old writer gave it.
pub(crate) const OLD: &str = "graphics";
/// The local name of the element that says what the body of a drawing holds.
const NEW: &str = "drawing";

/// What a scan has found of the elements to rename.
#[derive(Default)]
struct Found<'a> {
    bindings: Bindings<'a>,
    spans: Vec<AttrSpan>,
    in_body: bool,
    /// An element to rename is open: its end tag is the next one at its depth.
    open: bool,
    /// Where the local names to rename start.
    at: Vec<usize>,
}

impl<'a> Found<'a> {
    fn look(&mut self, xml: &'a [u8], tag: &Tag<'_>) {
        // The root is at depth 0, the body at 1 and the body's children at 2.
        match tag.kind {
            TagKind::Close if tag.depth == 2 && self.open => {
                self.open = false;
                self.note(tag, 2);
            }
            TagKind::Close => {}
            TagKind::Open | TagKind::Empty if tag.depth <= 2 => {
                self.declare(xml, tag);
                let (prefix, local) = tag.name.split_once(':').unwrap_or(("", tag.name));
                match tag.depth {
                    1 => self.in_body = local == "body" && self.bindings.is_office(prefix),
                    2 if self.in_body && local == OLD && self.bindings.is_office(prefix) => {
                        self.open = tag.kind == TagKind::Open;
                        self.note(tag, 1);
                    }
                    _ => {}
                }
            }
            TagKind::Open | TagKind::Empty => {}
        }
    }

    /// Notes where the local name of the tag starts, `lead` bytes (`<` or `</`) after its start.
    fn note(&mut self, tag: &Tag<'_>, lead: usize) {
        self.at.push((tag.start + lead + tag.name.len()).saturating_sub(OLD.len()));
    }

    /// The declarations that are in force in the element of `tag`: those of the elements round it, and its own.
    fn declare(&mut self, xml: &'a [u8], tag: &Tag<'_>) {
        self.bindings.close(tag.depth);
        self.spans.clear();
        if tag_attributes(xml, tag.start, tag.end, &mut self.spans).is_none() {
            return;
        }
        for span in &self.spans {
            let name = xml.get(span.name.0..span.name.1).unwrap_or_default();
            let prefix = match name.strip_prefix(b"xmlns") {
                Some([]) => &[][..],
                Some([b':', prefix @ ..]) => prefix,
                _ => continue,
            };
            let office = xml.get(span.value.0..span.value.1) == Some(OFFICE.as_bytes());
            self.bindings.declare(tag.depth, prefix, office);
        }
    }

    /// `xml` with each local name that was found replaced, or `None` when none was.
    fn splice(&self, xml: &[u8]) -> Option<Vec<u8>> {
        if self.at.is_empty() {
            return None;
        }
        let mut out = Vec::new();
        out.try_reserve_exact(xml.len()).ok()?;
        let mut from = 0;
        for &at in &self.at {
            out.extend_from_slice(xml.get(from..at)?);
            out.extend_from_slice(NEW.as_bytes());
            from = at.saturating_add(OLD.len());
        }
        out.extend_from_slice(xml.get(from..)?);
        Some(out)
    }
}

impl Package {
    /// The content part with the name of its body mended, when it is the old one: a comparison takes the two names for one, so that a file and what a save made of it
    /// are the same drawing.
    pub(crate) fn mend_old_body(&mut self, limits: &Limits, work: &mut Work) {
        let Some(part) = self.index.get("content.xml").and_then(|&at| self.parts.get_mut(at)) else { return };
        if let Some(made) = renamed(&part.data, &limits.container.xml, work) {
            part.data = Arc::from(made);
        }
    }
}

/// `name`, the body element's name as written, as a save writes it: `drawing` under the same prefix.
pub(crate) fn as_written(name: &str) -> Cow<'_, str> {
    match name.strip_suffix(OLD) {
        Some(lead) if lead.is_empty() || lead.ends_with(':') => Cow::Owned(format!("{lead}{NEW}")),
        _ => Cow::Borrowed(name),
    }
}

/// `xml`, a `content.xml` or a flat drawing, with each `office:graphics` in `office:body` named `office:drawing`, under the prefix it has. `None` for a text with none, and for one
/// that cannot be looked through: a read says what is wrong with it.
pub(crate) fn renamed(xml: &[u8], limits: &XmlLimits, work: &mut Work) -> Option<Vec<u8>> {
    // A name of the element is `graphics` after `:` or `<`: most drawings have neither, and are not looked through.
    if !xml.windows(OLD.len() + 1).any(|w| w.ends_with(OLD.as_bytes()) && matches!(w.first(), Some(b':' | b'<'))) {
        return None;
    }
    let mut found = Found::default();
    scan_tags(xml, limits, work, |tag| {
        found.look(xml, tag);
        Ok::<(), ()>(())
    })
    .ok()?;
    found.splice(xml)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/package/old_body/tests.rs"]
mod tests;
