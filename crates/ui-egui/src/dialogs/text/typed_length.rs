//! A length typed in a box of the text dialog, on its way into the parameters of `text.format`.

use diacraft_engine::formatting::TextLength;
use diacraft_units::Unit;
use serde_json::{Map, Value, json};

/// A length typed in a box, as `text.format` takes it, and the unit it was typed in where the box shows another.
pub(super) struct TypedLength {
    pub(super) amount: f64,
    pub(super) unit: Option<Unit>,
}

impl TypedLength {
    /// Puts the length into `p`, the parameters of `text.format`, where it is another than `was` or in another unit.
    pub(super) fn put(self, p: &mut Map<String, Value>, length: TextLength, was: Option<f64>) {
        if self.unit.is_none() && was.is_some_and(|was| (self.amount - was).abs() < 1.0e-9) {
            return;
        }
        p.insert(length.key().to_owned(), json!(self.amount));
        if let Some(unit) = self.unit
            && let Some(units) = p.entry("unit").or_insert_with(|| json!({})).as_object_mut()
        {
            units.insert(length.key().to_owned(), json!(unit.code()));
        }
    }
}
