//! The sizes that a listing of a built-in master says: the size a drop on a page of one unit system has, and the observed sizes.

use super::{Size, Sizes, Units};

/// Makes the entry `value` of a built-in master, as `stencil.list`, `stencil.quick` and `stencil.search` list one, say the size a drop on a page of `units` has: only a master
/// with a US and a metric size changes, which its entry says (`variants`, both sizes: [`master_json`](super::master_json)), so that sizing a list looks no master up.
pub(crate) fn size_for(value: &mut serde_json::Value, units: Units) {
    let Some(map) = value.as_object_mut() else { return };
    let Some(size) = map.get("variants").and_then(|v| v.get(units.word())) else { return };
    let (Some(width), Some(height)) = (size.get("width").cloned(), size.get("height").cloned()) else { return };
    map.insert("width".into(), width);
    map.insert("height".into(), height);
    map.insert("units".into(), serde_json::json!(units.word()));
}

/// The sizes a source gives that make no variant: `{us?: {width, height}, metric?: {..}}`; `None` for none and for variants, which a listing says as `variants`.
pub(super) fn observed_json(sizes: Sizes) -> Option<serde_json::Value> {
    let Sizes::Observed { us, metric } = sizes else { return None };
    let size = |s: Size| serde_json::json!({ "width": s.width, "height": s.height });
    let mut map = serde_json::Map::new();
    for (word, held) in [(Units::Us.word(), us), (Units::Metric.word(), metric)] {
        if let Some(held) = held {
            map.insert(word.to_owned(), size(held));
        }
    }
    (!map.is_empty()).then_some(serde_json::Value::Object(map))
}
