//! DiaCraft's two elements put in a flat drawing: its own data, and right after it what a package keeps in DiaCraft's document file. They are the root's last children,
//! or stand where the document already has them.

use super::super::super::super::WriteError;
use super::super::super::super::bookkeeping::meta::{self, FlatMeta, Place};
use super::super::super::Splicer;
use super::{WriteWork, shape};
use crate::limits::Limits;

/// What a save does about one of the two.
pub(super) enum Change {
    /// It stays as the document has it, or is none.
    Stays,
    /// It is taken out.
    Goes,
    /// It is written: its text.
    Is(String),
}

/// What a save wrote of the element that holds what a package keeps in DiaCraft's document file, for the check of the document made.
#[derive(Clone, Copy)]
pub(super) enum Wrote {
    Nothing,
    /// The element, by the fingerprint of its text.
    Element((u32, u64)),
    /// The document without it.
    TakenOut,
}

/// Where the two are in a document, and where the end tag of its root starts.
pub(super) struct Places {
    pub(super) data: Option<Place>,
    pub(super) document: Option<Place>,
    pub(super) close: usize,
}

impl Change {
    /// The change that makes the element `text`, or takes it out for none.
    pub(super) fn of(text: Option<String>) -> Change {
        text.map_or(Change::Goes, Change::Is)
    }

    pub(super) fn wrote(&self) -> Wrote {
        match self {
            Change::Stays => Wrote::Nothing,
            Change::Goes => Wrote::TakenOut,
            Change::Is(text) => Wrote::Element(shape::fingerprint(text.as_bytes())),
        }
    }
}

/// Makes the two changes in `splicer`, which edits `bytes`: an element the document has is replaced where it is, and a new one stands beside the other or after the root's last child.
pub(super) fn put(splicer: &mut Splicer<'_>, bytes: &[u8], places: &Places, (data, document): (Change, Change)) {
    let gap = |at: Place| String::from_utf8_lossy(bytes.get(at.lead..at.start).unwrap_or_default()).into_owned();
    // On a line of its own when the document is laid out in lines.
    let lines = bytes.get(places.close.saturating_sub(1)) == Some(&b'\n');
    let as_last = |text: &str| if lines { format!(" {text}\n") } else { text.to_owned() };
    let mut last = String::new();
    // The new element that follows the data.
    let mut follows = None;
    match (places.document, document) {
        (Some(at), Change::Is(text)) => splicer.replace(at.start, at.end, text),
        (Some(at), Change::Goes) => splicer.remove(at.lead, at.end),
        (None, Change::Is(text)) => follows = Some(text),
        (None, Change::Goes) | (_, Change::Stays) => {}
    }
    match (places.data, data) {
        (Some(at), Change::Is(text)) => {
            let next = follows.take().map_or_else(String::new, |next| gap(at) + &next);
            splicer.replace(at.start, at.end, text + &next);
        }
        (Some(at), Change::Goes) => splicer.remove(at.lead, at.end),
        (Some(at), Change::Stays) => {
            if let Some(next) = follows.take() {
                splicer.insert(at.end, gap(at) + &next);
            }
        }
        (None, Change::Is(text)) => match places.document {
            Some(next) => splicer.insert(next.lead, gap(next) + &text),
            None => last.push_str(&as_last(&text)),
        },
        (None, Change::Goes | Change::Stays) => {}
    }
    if let Some(text) = follows {
        last.push_str(&as_last(&text));
    }
    if !last.is_empty() {
        splicer.insert(places.close, last);
    }
}

/// Checks that the document made holds the element as the save wrote it, whole, or has none when the save took it out.
pub(super) fn check(bytes: &[u8], wrote: Wrote, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    if matches!(wrote, Wrote::Nothing) {
        return Ok(());
    }
    let plan = meta::plan_flat(bytes, FlatMeta::default(), limits, work)?.ok_or_else(|| failed("the document made does not scan"))?;
    let held = plan.document.and_then(|at| bytes.get(at.start..at.end)).map(shape::fingerprint);
    match (wrote, held) {
        (Wrote::Element(wanted), Some(held)) if held == wanted => Ok(()),
        (Wrote::TakenOut, None) => Ok(()),
        (Wrote::TakenOut, Some(_)) => Err(failed("DiaCraft's document element was not taken out of the flat drawing")),
        _ => Err(failed("DiaCraft's document element is not in the flat drawing as it was written")),
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/package/flat/own_elements/tests.rs"]
mod tests;
