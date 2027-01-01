//! The clipart groups' members hold formulas of their group, and the masters changed by those ties have identities of their own.

use diacraft_doc::{FormulaSlot, Shape};

use super::{make, row_value, section, source, stencil, top};

/// Whether `shape` is a line: its four end cells are set.
fn is_line(shape: &Shape) -> bool {
    ["BeginX", "BeginY", "EndX", "EndY"].iter().all(|name| shape.sheet.cells.has_end(name))
}

/// The number a local cell of `shape` holds.
fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name)?.value.as_ref()?.number()
}

/// The factor of a tie `Sheet.<group>!<side>*<factor>`.
fn tie_factor(text: &str, group: u32, side: &str) -> Option<f64> {
    let prefix = format!("Sheet.{group}!{side}*");
    let rest = text.strip_prefix(prefix.as_str())?;
    rest.parse().ok()
}

/// Checks that every member of every group at every depth has its four ties and that each tie gives the downloaded master's number, and returns the members checked.
fn check_group(old: &Shape, new: &Shape, label: &str) -> usize {
    let Some(width) = number(new, "Width") else { return 0 };
    let Some(height) = number(new, "Height") else { return 0 };
    assert_eq!(old.children.len(), new.children.len(), "{label}: group {}: members", new.id);
    let mut checked = 0;
    for (old_member, new_member) in old.children.iter().zip(new.children.iter()) {
        assert_eq!(old_member.id, new_member.id, "{label}: group {}: member ids", new.id);
        checked += check_group(old_member, new_member, label);
        if is_line(new_member) {
            continue;
        }
        for (name, side) in [("Width", "Width"), ("Height", "Height"), ("PinX", "Width"), ("PinY", "Height")] {
            let cell = new_member.sheet.cell(name).unwrap_or_else(|| panic!("{label}: member {}: no {name}", new_member.id));
            let FormulaSlot::Local(formula) = &cell.formula else {
                panic!("{label}: group {}: member {}: {name} is no tie", new.id, new_member.id);
            };
            let text: &str = &formula.source;
            let factor = tie_factor(text, new.id, side).unwrap_or_else(|| panic!("{label}: member {}: {name} is {text:?}", new_member.id));
            let old_value = number(old_member, name).unwrap_or_else(|| panic!("{label}: member {}: old {name}", old_member.id));
            let extent = if side == "Width" { width } else { height };
            let gives = factor * extent;
            assert!(
                (gives - old_value).abs() <= 1.0e-9 * old_value.abs().max(1.0),
                "{label}: group {}: member {}: {name} gives {gives}, old {old_value}",
                new.id,
                new_member.id
            );
            let held = number(new_member, name).unwrap_or_else(|| panic!("{label}: member {}: new {name}", new_member.id));
            assert!(
                (held - old_value).abs() <= 1.0e-9 * old_value.abs().max(1.0),
                "{label}: group {}: member {}: {name} holds {held}, old {old_value}",
                new.id,
                new_member.id
            );
        }
        checked += 1;
    }
    checked
}

#[test]
fn clipart_groups_tie_their_members_and_keep_their_numbers() {
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let made = make::clipart(&source.clipart);
    assert_eq!(made.masters.len(), source.clipart.masters.len());
    let mut checked = 0;
    for (old_master, new_master) in source.clipart.masters.iter().zip(made.masters.iter()) {
        let label = old_master.name.as_deref().unwrap_or("");
        assert_eq!(old_master.name, new_master.name);
        assert_eq!(old_master.shapes.len(), new_master.shapes.len(), "{label}: top shapes");
        for (old_shape, new_shape) in old_master.shapes.iter().zip(new_master.shapes.iter()) {
            checked += check_group(old_shape, new_shape, label);
        }
    }
    assert!(checked > 0, "the clipart holds groups");
}

#[test]
fn the_clipart_keeps_its_credits() {
    let source = source::read().unwrap_or_else(|e| panic!("{e}"));
    let doc = stencil(make::CLIPART);
    assert_eq!(doc.masters.len(), 11);
    assert_eq!(source.clipart.masters.len(), 11);
    let mut cc_by = Vec::new();
    for (ours, theirs) in doc.masters.iter().zip(source.clipart.masters.iter()) {
        let name = ours.name.as_deref().unwrap_or("").to_owned();
        assert_eq!(ours.name, theirs.name);
        assert_eq!((ours.id, &ours.icon), (theirs.id, &theirs.icon), "{name}: the master's id and icon");
        let grouped = theirs.shapes.iter().any(|shape| !shape.children.is_empty());
        if grouped {
            assert_ne!(ours.unique_id, theirs.unique_id, "{name}: a changed master has its own identity");
            assert_ne!(ours.raw.get("BaseID"), theirs.raw.get("BaseID"), "{name}: a changed master has its own base");
            assert_ne!(ours.shapes, theirs.shapes, "{name}: the group's members are tied");
        } else {
            assert_eq!(ours.unique_id, theirs.unique_id, "{name}: the symbol keeps its identity");
            assert_eq!(ours.raw.get("BaseID"), theirs.raw.get("BaseID"), "{name}: the symbol keeps its base");
            assert_eq!(ours.shapes, theirs.shapes, "{name}: the symbol keeps its shapes");
        }
        let credits = top(ours);
        let data = section(credits, "Property");
        let value = |row: &str| {
            data.rows
                .iter()
                .find(|r| r.name.as_deref() == Some(row))
                .map(|r| row_value(r, "Value").to_owned())
                .unwrap_or_else(|| panic!("{name}: no {row} row"))
        };
        for row in ["Artist", "Licence", "Source", "Adaptation"] {
            assert!(!value(row).is_empty(), "{name}: {row}");
        }
        if value("Licence").contains("CC BY 4.0") {
            // The licence asks for its link; the public-domain pieces of the download hold none.
            assert_eq!(value("Artist"), "im_tau", "{name}");
            assert!(value("LicenceURL").contains("creativecommons.org/licenses/by/4.0"), "{name}");
            cc_by.push(name);
        } else {
            assert_eq!(value("Artist"), "MdeVicente", "{name}");
        }
    }
    assert_eq!(cc_by.len(), 3, "the three breaker symbols: {cc_by:?}");
    assert!(cc_by.iter().all(|n| n.contains("breaker symbol")), "{cc_by:?}");
}
