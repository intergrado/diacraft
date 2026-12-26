//! Rows that a test puts into a sheet through the commands of the ShapeSheet window: `sheet.set_cell` writes no cell of a row that is not there, and `sheet.add_row` no row of a section
//! that is not there.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;

/// Adds the row `name` to the section `section` (`User`, `Prop`) of the sheet that `sheet` names (`{"id": 3}`, `{"page": 1}`), and the section before it where the sheet has none, with
/// `formula` as the row's value.
#[track_caller]
pub(crate) fn add_row_with(s: &mut Session, sheet: &Value, section: &str, name: &str, formula: &str) {
    let with = |more: Value| {
        let mut params = sheet.clone();
        params.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        params
    };
    let offered = run(s, "sheet.sections", sheet.clone());
    if offered["can_add"].as_array().unwrap().iter().any(|offer| offer["section"] == section) {
        run(s, "sheet.add_section", with(json!({"section": section})));
    }
    run(s, "sheet.add_row", with(json!({"section": section, "name": name})));
    run(s, "sheet.set_cell", with(json!({"cell": format!("{section}.{name}"), "formula": formula})));
}
