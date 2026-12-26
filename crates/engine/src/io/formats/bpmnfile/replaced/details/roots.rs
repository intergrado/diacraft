//! Which root elements of the file that would be replaced the new one lacks: each with all in it, unless only elements that the person took out named it.

use std::borrow::Cow;
use std::collections::HashSet;

use diacraft_bpmn::model::{DetailForm, Drawing, Part, Root, RootRef, Spaces, detail_forms};
use diacraft_container::xml::Node;

use super::super::count;
use super::super::places::{On, named};

/// How many root elements of `old` the new file lacks, those apart that no element of the new file leads to in the old one, and how much work that took. `is_held` says whether an element of
/// the old file is in the new one.
pub(super) fn lost(old: &Drawing, new: &Drawing, is_held: impl Fn(On<'_>) -> bool) -> (u64, u64) {
    if old.roots.is_empty() {
        return (0, 0);
    }
    let (old_parts, new_parts) = (compared(&old.roots), compared(&new.roots));
    let mut work = 0;
    let mut spaces = Spaces::default();
    let mut there: HashSet<(&str, String)> = HashSet::new();
    for (root, part) in new.roots.iter().zip(&new_parts) {
        for DetailForm { form, .. } in part.iter().flat_map(|part| detail_forms(part, &mut spaces)) {
            count(&mut work, &form);
            there.insert((&root.id, form));
        }
    }
    let wanted = wanted(old, is_held);
    let mut lacking = 0_u64;
    for (_, (root, part)) in old.roots.iter().zip(&old_parts).enumerate().filter(|(at, _)| wanted.contains(at)) {
        for DetailForm { form, .. } in part.iter().flat_map(|part| detail_forms(part, &mut spaces)) {
            count(&mut work, &form);
            if !there.contains(&(&*root.id, form)) {
                lacking = lacking.saturating_add(1);
                break;
            }
        }
    }
    (lacking, work)
}

/// The places of the root elements that are the drawing's own, or that an entry of an element still there leads to, one after the other. Each is looked at once.
fn wanted(old: &Drawing, is_held: impl Fn(On<'_>) -> bool) -> HashSet<usize> {
    let entries = named(old).into_iter().filter(|(on, _)| is_held(*on));
    let mut open: Vec<usize> = entries.flat_map(|(_, names)| names).filter_map(|named| place(&named.root)).collect();
    open.extend(old.roots.iter().enumerate().filter(|(_, root)| root.is_of_document).map(|(at, _)| at));
    let mut wanted = HashSet::new();
    while let Some(at) = open.pop() {
        if let Some(root) = old.roots.get(at).filter(|_| wanted.insert(at)) {
            open.extend(root.settings.names.iter().filter_map(|named| place(&named.root)));
        }
    }
    wanted
}

fn place(root: &RootRef) -> Option<usize> {
    if let RootRef::Place(at) = root { Some(*at) } else { None }
}

/// The part of each root element as it is compared. The text of a message that a shape shows is its name, so the name of a message counts for nothing.
fn compared(roots: &[Root]) -> Vec<Option<Cow<'_, Part>>> {
    let without_name = |part: &'_ Part| -> Option<Part> {
        let message = part.details.as_ref()?.elements().next().filter(|element| element.local() == "message")?;
        message.attr("name")?;
        let mut less = part.clone();
        for node in &mut less.details.as_mut()?.children {
            if let Node::El(element) = node {
                element.attrs.retain(|(name, _)| name != "name");
            }
        }
        Some(less)
    };
    roots.iter().map(|root| root.settings.parts.first().map(|part| without_name(part).map_or(Cow::Borrowed(part), Cow::Owned))).collect()
}
