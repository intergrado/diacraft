//! Which member of a shape draws which item of its data graphic: first the field it reads decides, then its place among the members.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, RowKey, SectionKey, Shape};

use super::{Slot, formula_of, look_of, source_of};
use crate::draw::data_graphic::definition::{Definition, ItemType};
use crate::draw::data_graphic::page;
use crate::draw::data_graphic::place::squeezed;
use crate::draw::data_graphic::{saved, style_master, value_row};
use crate::draw::shapedata::Field;

/// The members of the shape `host`, by their places among its shapes, each with the slot it draws, as far as its master is the one the slot asks for. A member whose
/// formula reads the field of a slot takes the first free one of those slots, so that it stays with its field wherever it stands among the members; two items on one field and style are
/// told apart by order. What is left is tied by order: a shape that holds as many members as the definition has draws every one; else it draws those that draw on it.
pub(super) fn tie(doc: &Document, host: &Shape, definition: &Definition, slots: &[Slot], listed: &[Field]) -> Vec<(u32, Option<Slot>)> {
    let members: Vec<(u32, &Shape)> = host
        .children
        .iter()
        .enumerate()
        .filter(|(_, member)| page::is_member(doc, member))
        .filter_map(|(at, member)| Some((u32::try_from(at).ok()?, &**member)))
        .collect();
    let mut waiting = slots_by_field(host.id, definition, slots, listed);
    let mut taken = HashSet::new();
    let mut tied: Vec<Option<Slot>> = members
        .iter()
        .map(|(_, member)| {
            let waiting = waiting.get_mut(&field_formula(member)?)?;
            let found = waiting.iter().position(|slot| agrees(doc, definition, member, slot))?;
            let slot = waiting.remove(found);
            taken.insert(slot.key);
            Some(slot)
        })
        .collect();
    let order = if members.len() == slots.len() { slots.to_vec() } else { drawn_on(host.id, definition, slots, listed) };
    let mut left = order.into_iter().filter(|slot| !taken.contains(&slot.key));
    for ((_, member), found) in members.iter().zip(&mut tied).filter(|(_, found)| found.is_none()) {
        *found = left.next().filter(|slot| agrees(doc, definition, member, slot));
    }
    members.iter().zip(tied).map(|((at, _), slot)| (*at, slot)).collect()
}

/// The slots of the items that read a field, by the formula each reads it by, in the order of the slots.
fn slots_by_field(host: u32, definition: &Definition, slots: &[Slot], listed: &[Field]) -> HashMap<String, Vec<Slot>> {
    let mut found: HashMap<String, Vec<Slot>> = HashMap::new();
    for slot in slots {
        let Some((at, item)) = slot.item.and_then(|at| Some((at, definition.items.get(at)?))) else { continue };
        let Some((source, _)) = source_of(host, &value_row(at + 1), &item.field, listed) else { continue };
        found.entry(squeezed(&source)).or_default().push(*slot);
    }
    found
}

/// The formula a member reads the field it shows by, with no space and in capitals.
fn field_formula(member: &Shape) -> Option<String> {
    let row = member.sheet.section(&SectionKey::new("Property", None))?.row(&RowKey::name(saved::SAMPLE_ROW))?;
    formula_of(row.cells.get("Value")?)
}

/// The slots that draw on the shape: the items that draw there, and the border where one of them stands at the default position.
pub(super) fn drawn_on(host: u32, definition: &Definition, slots: &[Slot], listed: &[Field]) -> Vec<Slot> {
    let bordered = definition.items.iter().enumerate().any(|(at, item)| item.use_default_position && draws(host, definition, at, listed));
    slots
        .iter()
        .copied()
        .filter(|slot| match slot.item {
            None => bordered,
            Some(at) => draws(host, definition, at, listed),
        })
        .collect()
}

/// Whether item `at` of the definition draws on the shape `host`, whose data is `listed`.
fn draws(host: u32, definition: &Definition, at: usize, listed: &[Field]) -> bool {
    definition.items.get(at).filter(|item| item.kind != ItemType::ColorByValue).is_some_and(|item| {
        source_of(host, &value_row(at + 1), &item.field, listed).is_some_and(|(source, field)| look_of(item, source, field, Vec::new()).is_some())
    })
}

/// Whether the member is the one a slot asks for: an instance of the border's master, or of its item's style's.
fn agrees(doc: &Document, definition: &Definition, member: &Shape, slot: &Slot) -> bool {
    let Some(master) = member.master else { return false };
    match slot.item {
        None => doc.master(master).is_some_and(|m| page::is_border_master(m)),
        Some(at) => slot.master == Some(master) || definition.items.get(at).is_some_and(|item| style_master::find(doc, &item.style) == Some(master)),
    }
}
