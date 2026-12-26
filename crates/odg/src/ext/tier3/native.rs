//! What the markup says now of the output that a key's item rests on.

use super::{MarkupCell, Natives, OUTLINE_SECTION};
use crate::ext::fingerprint::{Fp, Key, is_fingerprinted_cell, is_shadow_cell, vsdx_fp};

/// The kind of judgement a key is given.
pub(super) enum Native {
    /// The fingerprint of the outputs now.
    Now(Fp),
    /// What the markup says of a cell now.
    Said(MarkupCell<Fp>),
    /// The outputs are gone (the element has no outline any more).
    Gone,
    /// This build does not judge the key.
    NotJudged,
}

impl Native {
    pub(super) fn of(key: &Key, natives: &Natives) -> Native {
        match key {
            Key::Text => natives.text.map_or(Native::NotJudged, Native::Now),
            Key::Format => natives.format.map_or(Native::NotJudged, Native::Now),
            Key::Vsdx => natives.name.map_or(Native::NotJudged, |name| Native::Now(vsdx_fp(name, natives.outline.map(|o| o.whole)))),
            Key::Foreign => natives.foreign.map_or(Native::NotJudged, Native::Now),
            Key::Name => natives.name.map_or(Native::NotJudged, Native::Now),
            Key::Master | Key::AsMaster => outline_native(natives),
            Key::Section(k) if k.name.as_str() == OUTLINE_SECTION => outline_native(natives),
            Key::Section(_) => Native::NotJudged,
            Key::Cell(name) if is_fingerprinted_cell(name) || is_shadow_cell(name) => {
                natives.cells.get(name).copied().map_or(Native::NotJudged, Native::Said)
            }
            Key::Cell(_) => Native::NotJudged,
        }
    }

    /// Whether the output is another one than that of the fingerprint `written`.
    pub(super) fn is_another(&self, written: Fp) -> bool {
        match self {
            Native::Now(now) => *now != written,
            Native::Said(said) => !said.holds(written),
            Native::Gone => true,
            Native::NotJudged => false,
        }
    }
}

/// The outline now: its fingerprint, or gone when the element has none (`natives` is made for the keys `super::needs` names, which asks for the outline when a key rests
/// on it).
fn outline_native(natives: &Natives) -> Native {
    match natives.outline {
        Some(parts) => Native::Now(parts.whole),
        None => Native::Gone,
    }
}
