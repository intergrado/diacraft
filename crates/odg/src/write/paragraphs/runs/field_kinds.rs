//! What kind of field each field of a shape's text is, by the formula of its row of the `Field` section: the element of the file that says it, or that none does.

use std::collections::HashMap;

use diacraft_doc::{FormulaSlot, Shape, Sheet, TextPart};

use crate::write::model::text_model::field_element;

/// The kind of a field: the local name of the element that says it, an empty name for a field that no element says, and none for a row whose formula is a master's
/// or a style's, which the save cannot tell and takes for any kind.
pub(crate) type Kind = Option<&'static str>;

/// The kind of each row of the `Field` section of `sheet`, by its `IX`. A step for each row.
pub(crate) fn kinds_of(sheet: &Sheet, steps: &mut u64) -> HashMap<u32, Kind> {
    let mut kinds = HashMap::new();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Field") {
        for row in section.rows.iter() {
            *steps = steps.saturating_add(1);
            let Some(ix) = row.ix else { continue };
            let kind = match row.cells.get("Value").map(|value| &value.formula) {
                Some(FormulaSlot::Inherit) => None,
                Some(formula) => Some(formula.text().and_then(field_element).unwrap_or_default()),
                None => Some(""),
            };
            kinds.entry(ix).or_insert(kind);
        }
    }
    kinds
}

/// Whether two kinds can be the same: they are the same, or one of them is not told.
pub(crate) fn agree(a: Kind, b: Kind) -> bool {
    a.zip(b).is_none_or(|(a, b)| a == b)
}

/// The kind of the element `name` of a field of the file that the reader maps to a field of the model: a date and a time are one.
pub(crate) fn of_element(name: &'static str) -> Kind {
    Some(if name == "time" { "date" } else { name })
}

/// Whether every field of the text of `new` is of the kind of the field of `old` in its place, for two texts of the same parts. A step for each part and row.
pub(crate) fn kinds_kept(old: &Shape, new: &Shape, steps: &mut u64) -> bool {
    let fields = |shape: &Shape, steps: &mut u64| -> Vec<Kind> {
        let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
        *steps = steps.saturating_add(parts.len() as u64);
        let mut fields = parts.iter().filter_map(|part| if let TextPart::Fld { ix, .. } = part { Some(*ix) } else { None }).peekable();
        if fields.peek().is_none() {
            return Vec::new();
        }
        let kinds = kinds_of(&shape.sheet, steps);
        fields.map(|ix| kinds.get(&ix).copied().flatten()).collect()
    };
    let (was, now) = (fields(old, steps), fields(new, steps));
    was.len() == now.len() && was.iter().zip(&now).all(|(a, b)| agree(*a, *b))
}
