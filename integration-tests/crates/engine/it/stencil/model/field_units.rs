//! A `Field` row whose picture asks for a unit shows a number with a unit and the number `Type`, on a US page and on a metric page.

use diacraft_doc::{Document, Shape};
use diacraft_engine::stencil::{Units, all_masters, ensure_master_in};

/// Whether a format picture asks for a unit: `u`, `uu` or `uuu` outside double quotes.
fn asks_for_unit(picture: &str) -> bool {
    let mut quoted = false;
    let mut escaped = false;
    for c in picture.chars() {
        if escaped {
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if !quoted && matches!(c, 'u' | 'U') {
            return true;
        }
    }
    false
}

/// The `Type` cell that belongs to a value with `unit`.
fn type_of_unit(unit: &str) -> u8 {
    match unit.trim().to_ascii_uppercase().as_str() {
        "DATE" => 5,
        "CY" => 7,
        "ED" | "EH" | "EM" | "ES" | "EW" | "DE" => 6,
        _ => 2,
    }
}

/// What is wrong with the `Field` rows of `shape`, if anything.
fn check_shape(shape: &Shape, id: &str, units: Units, wrong: &mut Vec<String>, checked: &mut usize) {
    let place = shape.name.as_deref().unwrap_or("");
    for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Field") {
        for row in &section.rows {
            let picture = row.cells.get("Format").and_then(|cell| cell.value.as_ref()).map(|value| value.text()).unwrap_or("");
            if !asks_for_unit(picture) {
                continue;
            }
            *checked += 1;
            let ix = row.ix.unwrap_or(0);
            let unit = row.cells.get("Value").and_then(|cell| cell.unit.as_deref()).map(str::trim).unwrap_or("");
            if unit.is_empty() || unit.eq_ignore_ascii_case("STR") {
                wrong.push(format!("{id} ({}): Field row {ix} of {place:?} has Value unit {unit:?}", units.word()));
                continue;
            }
            let want = f64::from(type_of_unit(unit));
            let kind = row.cells.get("Type").and_then(|cell| cell.value.as_ref()).and_then(|value| value.number());
            if kind != Some(want) {
                wrong.push(format!("{id} ({}): Field row {ix} of {place:?} has Type {kind:?} with unit {unit:?}, wants {want}", units.word()));
            }
        }
    }
}

#[test]
fn field_rows_whose_picture_asks_for_a_unit_hold_a_number_with_its_unit() {
    let mut wrong = Vec::new();
    let mut checked = 0_usize;
    for spec in all_masters() {
        for units in [Units::Us, Units::Metric] {
            let mut doc = Document::empty();
            let id = ensure_master_in(&mut doc, spec, units).unwrap_or_else(|error| panic!("{} ({}): {error:?}", spec.id, units.word()));
            let Some(master) = doc.master(id) else {
                wrong.push(format!("{} ({}): the master {id} is missing after its build", spec.id, units.word()));
                continue;
            };
            let mut work: Vec<&Shape> = master.shapes.iter().map(|shape| &**shape).collect();
            while let Some(shape) = work.pop() {
                check_shape(shape, spec.id, units, &mut wrong, &mut checked);
                work.extend(shape.children.iter().map(|child| &**child));
            }
        }
    }
    assert!(checked > 0, "the sweep looked at no Field row whose picture asks for a unit");
    assert!(wrong.is_empty(), "{} Field rows whose picture asks for a unit have no number with its unit:\n{}", wrong.len(), wrong.join("\n"));
}
