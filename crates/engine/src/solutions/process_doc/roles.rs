//! Who an activity names: the four rows of its roles.

use std::collections::HashSet;

use diacraft_doc::SheetRef;

use super::words::Label;
use crate::draw::Reader;
use crate::draw::subprocess::activity::text_of as shape_data;

/// The rows of the roles in their order, each with the word the report has for it.
pub(super) const ROLES: [(&str, Label); 4] = [
    ("BpmnResponsible", Label::Responsible),
    ("BpmnAccountable", Label::Accountable),
    ("BpmnConsulted", Label::Consulted),
    ("BpmnInformed", Label::Informed),
];

/// The most names that one row holds.
const MAX_NAMES: usize = 32;

/// The names the row `row` of the activity `sheet` holds, parted by semicolons, each once without regard to letter case.
pub(super) fn names(reader: &Reader<'_>, sheet: &SheetRef, row: &str) -> Vec<String> {
    let text = shape_data(reader, sheet, row).unwrap_or_default();
    let mut known = HashSet::new();
    let names = text.split(';').map(str::trim).filter(|name| !name.is_empty()).take(MAX_NAMES);
    names.filter(|name| known.insert(name.to_lowercase())).map(str::to_owned).collect()
}
