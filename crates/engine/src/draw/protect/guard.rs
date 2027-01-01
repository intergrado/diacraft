//! What a command may not change while a box of Protect Document is on: a style (Styles), a master (Master shapes). The drawing before the command is compared with the drawing
//! it leaves, and only the parts the command touched are looked at: a part that is the same allocation is the same. Backgrounds stops the deleting of a background page, which
//! `page.delete` refuses itself.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Links, Master, ShapeList, Style};

use super::super::Problem;
use super::document_protection::DocumentProtection;
use crate::stencil::document_stencil::Uses;

/// The most shapes walked to find what holds a new style; past it the new style is refused, since it cannot be shown to be in use.
const MAX_SHAPES_WALKED: usize = 4_000_000;

/// The universal name of the style that themes make and change for themselves: it is no style of a person's.
const THEME_STYLE: &str = "Theme";

thread_local! {
    /// How many commands this thread has compared, so that a test can show that a drawing with no box on pays nothing.
    static COMPARED: Cell<u64> = const { Cell::new(0) };
}

/// How many commands this thread has compared against Protect Document.
pub fn protection_comparisons() -> u64 {
    COMPARED.with(Cell::get)
}

/// Whether a box is on that commands are judged for.
pub(crate) fn watches(doc: &Document) -> bool {
    DocumentProtection::of(doc).guards()
}

/// The refusal of the change that made `after` from `before`, when a box that is on in both stops it.
pub(crate) fn judge(before: &Document, after: &Document) -> Result<(), Problem> {
    let boxes = DocumentProtection::of(before).both(DocumentProtection::of(after));
    if !boxes.guards() {
        return Ok(());
    }
    COMPARED.with(|n| n.set(n.get().saturating_add(1)));
    if boxes.masters && masters_changed(before, after) {
        return Err(master_refusal());
    }
    if boxes.styles && styles_changed(before, after) {
        return Err(style_refusal());
    }
    Ok(())
}

/// What a change of a style is told while Styles is on.
pub(crate) fn style_refusal() -> Problem {
    Problem::failed(crate::said!(
        "Protect Document protects the styles of the drawing, so a style is not made, changed, renamed or deleted. Turn off Styles in Protect Document, on the drawing's row of Drawing Explorer."
    ))
}

/// What a change of a master is told while Master shapes is on.
pub(crate) fn master_refusal() -> Problem {
    Problem::failed(crate::said!(
        "Protect Document protects the master shapes, so a master is not made, changed, renamed or deleted. Turn off Master shapes in Protect Document, on the drawing's row of Drawing Explorer."
    ))
}

/// What the deleting of a background page is told while Backgrounds is on.
pub(crate) fn background_refusal() -> Problem {
    Problem::failed(crate::said!(
        "Protect Document protects the background pages, so a background page is not deleted. Turn off Backgrounds in Protect Document, on the drawing's row of Drawing Explorer."
    ))
}

/// Whether two shared parts hold the same.
fn same<T: PartialEq>(one: &Arc<T>, other: &Arc<T>) -> bool {
    Arc::ptr_eq(one, other) || one == other
}

/// Whether a master went or changed, or one was made that no shape uses: a drop brings in the master its shape uses, which is no change of a master.
fn masters_changed(before: &Document, after: &Document) -> bool {
    let now: HashMap<u32, &Arc<Master>> = after.masters.iter().map(|master| (master.id, master)).collect();
    if before.masters.iter().any(|master| !now.get(&master.id).is_some_and(|other| same(master, other))) {
        return true;
    }
    let was: HashSet<u32> = before.masters.iter().map(|master| master.id).collect();
    let made: Vec<u32> = after.masters.iter().map(|master| master.id).filter(|id| !was.contains(id)).collect();
    if made.is_empty() {
        return false;
    }
    let uses = Uses::scan(after);
    made.iter().any(|id| uses.of(*id).is_none())
}

/// Whether a style went or changed, or one was made that nothing has: a drop and a paste bring in the styles their shapes have.
fn styles_changed(before: &Document, after: &Document) -> bool {
    let now: HashMap<u32, &Arc<Style>> = after.styles.iter().map(|style| (style.id, style)).collect();
    let kept = before.styles.iter().filter(|style| !is_theme(style));
    if kept.into_iter().any(|style| !now.get(&style.id).is_some_and(|other| same(style, other))) {
        return true;
    }
    let was: HashSet<u32> = before.styles.iter().map(|style| style.id).collect();
    let made: Vec<&Arc<Style>> = after.styles.iter().filter(|style| !was.contains(&style.id) && !is_theme(style)).collect();
    if made.is_empty() {
        return false;
    }
    let held = styles_held(after, &made, MAX_SHAPES_WALKED);
    made.iter().any(|style| !held.contains(&style.id))
}

fn is_theme(style: &Style) -> bool {
    [style.name_u.as_deref(), style.name.as_deref()].contains(&Some(THEME_STYLE))
}

/// The styles that a shape of a page or a master has, directly or through the styles its new style is based on.
fn styles_held(doc: &Document, made: &[&Arc<Style>], most: usize) -> HashSet<u32> {
    let mut held = HashSet::new();
    let mut walked = 0_usize;
    let mut stack: Vec<&ShapeList> = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes)).collect();
    while let Some(list) = stack.pop() {
        for shape in list.iter() {
            walked = walked.saturating_add(1);
            if walked > most {
                return held;
            }
            linked(shape.sheet.links, &mut held);
            stack.push(&shape.children);
        }
    }
    let by_id: HashMap<u32, Links> = made.iter().map(|style| (style.id, style.sheet.links)).collect();
    let mut open: Vec<u32> = held.iter().copied().collect();
    while let Some(id) = open.pop() {
        let Some(links) = by_id.get(&id) else { continue };
        for parent in [links.line, links.fill, links.text].into_iter().flatten() {
            if held.insert(parent) {
                open.push(parent);
            }
        }
    }
    held
}

fn linked(links: Links, held: &mut HashSet<u32>) {
    held.extend([links.line, links.fill, links.text].into_iter().flatten());
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/protect/guard/tests.rs"]
mod tests;
