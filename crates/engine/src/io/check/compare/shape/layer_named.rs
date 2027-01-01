//! The layer that the element of a shape named when it was read, for a shape that a person has put on another since.

use diacraft_doc::{Held, HeldGroup, Kept, RawAttrs, Sheet};

/// The attribute of an element that names its layer.
const LAYER: &str = "draw:layer";

/// Whether the cells of a shape name a layer. **They then say the layer, and are compared**: what the element said of it is that of an earlier file, the name of the layer that no cell says among it (`layout`, on which
/// a shape of no layer lies).
pub(super) fn is_on_a_layer(sheet: &Sheet) -> bool {
    let named = sheet.cell("LayerMember").and_then(|cell| cell.value.as_ref());
    named.is_some_and(|value| value.text().split(';').any(|number| !number.trim().is_empty()))
}

/// Whether `held` says a layer and nothing else.
pub(super) fn is_a_layer(held: &Held) -> bool {
    held.group == HeldGroup::Frame && held.kept.is_empty() && !held.attrs.is_empty() && held.attrs.iter().all(|(name, _)| name == LAYER)
}

/// `kept` without the name of a layer.
pub(super) fn without_the_layer(kept: Kept) -> Kept {
    if kept.raw.get(LAYER).is_none() {
        return kept;
    }
    Kept { raw: RawAttrs::from_pairs(kept.raw.iter().filter(|(name, _)| *name != LAYER)), kept: kept.kept }
}
