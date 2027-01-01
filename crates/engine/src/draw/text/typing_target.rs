//! Where the words of a shape stand: where text typed or pasted on it goes, where a command that names it writes, and what a shape is known by.
//!
//! The rules are `docs/commands/text.md`. A group's `IsTextEditTarget`, found by inheritance and TRUE where nothing gives
//! one, says whether the group takes the text typed on it (TRUE) or sends it to the member on top of the stack, the last in document
//! order that is drawn (FALSE); **a cell that holds a formula and no saved value reads what its formula works out to**, as the picture reads
//! it. **The window reads it when an edit begins**, so an edit that is open stays where it opened. **A group that shows words of its own
//! already keeps them** while the member that typing would reach shows none: an earlier version wrote a command's words there. A design
//! container holds its heading on its title member. **Assumed, as no specification says**: the walk goes on through a
//! member that is a group with its own cell FALSE, at most [`TYPING_DEPTH`] levels down, so that a group of groups ends at a shape that holds text.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, ShapeType, SheetRef};

use crate::draw::container::title_member;
use crate::draw::worked::Worked;
use crate::draw::{Reader, tables, words_shown};

/// How many levels of groups the walk goes down: as many as the pointer picks.
const TYPING_DEPTH: usize = 8;

/// The most members looked at, counted from the end of a group's list, for one that is drawn: a group of many deleted shapes is no hang.
const MAX_SCAN: usize = 5_000;

/// Whether a cell holding `value` reads TRUE: a number that is not 0, or any word that is not `FALSE`. Nothing at all is TRUE, the default.
fn reads_true(value: Option<&str>) -> bool {
    let Some(text) = value.map(str::trim) else { return true };
    match text.parse::<f64>() {
        Ok(n) if n.is_finite() => n != 0.0,
        _ => !text.eq_ignore_ascii_case("false"),
    }
}

/// Whether text typed on the group at `at` goes to the group itself: its `IsTextEditTarget`, found by inheritance, reads TRUE. A cell with a formula and no saved value is what
/// the formula works out to (a number that is not 0, or a word that is not `FALSE`), and when the formula gives none it reads as the picture reads a formula that cannot be worked out
/// (`Worked::unanswered`: the root style's cell, which is TRUE but for the file that holds 0 there).
fn takes_text_itself(res: &Resolver<'_>, worked: &Worked<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::direct("IsTextEditTarget");
    let text = res.resolve(&sheet, &addr).and_then(|found| worked.text_of(&sheet, &addr, &found));
    reads_true(text.as_deref())
}

/// The places from the shape at `at` down to where the cells send text typed on it: `at` first, then each member that a group whose `IsTextEditTarget` is FALSE sends it to. A shape that
/// is no group and a group with no member that is drawn end the walk.
fn walk(worked: &Worked<'_>, at: &ShapeRef) -> Vec<ShapeRef> {
    let mut chain = vec![at.clone()];
    let mut at = at.clone();
    for _ in 0..TYPING_DEPTH {
        let Some(shape) = worked.document().shape(&at) else { break };
        if shape.kind != ShapeType::Group || takes_text_itself(worked.resolver(), worked, &at) {
            break;
        }
        let last = shape.children.iter().enumerate().rev().take(MAX_SCAN).find(|(_, member)| !member.del && member.kind != ShapeType::Guide);
        let Some(index) = last.and_then(|(index, _)| u32::try_from(index).ok()) else { break };
        at = at.child(index);
        chain.push(at.clone());
    }
    chain
}

/// Whether words on the shape at `at` can be drawn: neither its `HideText` nor a `DisplayMode` that draws none of it hides them.
fn can_show(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let mode = CellAddr::direct("DisplayMode");
    reader.number(&sheet, "HideText") == 0.0 && !(reader.is_set(&sheet, &mode) && reader.number(&sheet, "DisplayMode") == 0.0)
}

/// The last shape of `chain` that can show words: a member that is hidden takes none, and the words stand on the group around it.
fn last_that_shows(reader: &Reader<'_>, chain: &[ShapeRef]) -> Option<ShapeRef> {
    chain.iter().rev().find(|at| can_show(reader, at)).or_else(|| chain.first()).cloned()
}

/// The shape of `chain` (a [`walk`]) that holds the words: its end when it shows any, else the first that shows words of its own, else where they are typed, the last that can show them.
fn holding(reader: &Reader<'_>, chain: Vec<ShapeRef>) -> Option<ShapeRef> {
    let end = chain.last()?.clone();
    if words_shown(reader, &end) {
        return Some(end);
    }
    chain.iter().find(|at| words_shown(reader, at)).cloned().or_else(|| last_that_shows(reader, &chain))
}

/// The shape that typing on the shape at `at` reaches by the cells, whatever words any of them shows: where the words of a shape that was made anew go (Change Shape).
pub(crate) fn typing_member(reader: &Reader<'_>, at: &ShapeRef) -> ShapeRef {
    last_that_shows(reader, &walk(reader.worked(), at)).unwrap_or_else(|| at.clone())
}

/// The shape whose words the shape at `at` is known by: itself when it shows words of its own, else the member that typing on it reaches. **Everything that reads the words of a shape asks
/// this**: a name in a summary, a report, a file of another program.
pub(crate) fn words_holder(reader: &Reader<'_>, at: &ShapeRef) -> ShapeRef {
    if words_shown(reader, at) {
        return at.clone();
    }
    holding(reader, walk(reader.worked(), at)).unwrap_or_else(|| at.clone())
}

/// The `ID` of the shape whose words the shape `id` of page `page` is known by ([`words_holder`]): `id` itself when it shows words, is no group or the page does not have it.
pub fn words_id(doc: &Document, page: u32, id: u32) -> u32 {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return id };
    if doc.shape(&at).is_none_or(|shape| shape.kind != ShapeType::Group) {
        return id;
    }
    let holder = words_holder(&Reader::new(doc), &at);
    doc.shape(&holder).map_or(id, |shape| shape.id)
}

/// The shape that a person knows the words of the shape at `at` by: the outermost group around it that sends its typing down to it, else `at` itself. Find names and selects it.
pub(crate) fn owner_at(worked: &Worked<'_>, at: &ShapeRef) -> ShapeRef {
    for depth in 1..at.path.len() {
        let Some(path) = at.path.get(..depth) else { break };
        let around = ShapeRef { owner: at.owner, path: path.to_vec() };
        if walk(worked, &around).last() == Some(at) {
            return around;
        }
    }
    at.clone()
}

/// [`owner_at`] of the shape `id` of page `page`: its `ID`, `id` itself when the page does not have it or no group sends its typing to it.
pub fn words_owner(doc: &Document, page: u32, id: u32) -> u32 {
    let Some(at) = doc.find_shape(Owner::Page(page), id) else { return id };
    if at.path.len() < 2 {
        return id;
    }
    let owner = owner_at(&Worked::new(doc), &at);
    doc.shape(&owner).map_or(id, |shape| shape.id)
}

/// The shape that text typed on shape `id` of page `page` reaches, and that a command that names the shape writes: `id` itself, unless it is a group whose `IsTextEditTarget` is FALSE, and
/// then the member on top of the stack (the last that is drawn), and again, down through the groups among them, for as many levels as the pointer reads; a group that shows words of its own
/// while that member shows none keeps them. A design container's heading is on its title member. A table selected as a whole stays itself. A shape the page does not have, a shape that is no
/// group and a group with no member that is drawn are `id`.
pub fn typing_target(doc: &Document, page: u32, id: u32) -> u32 {
    let owner = Owner::Page(page);
    let Some(at) = doc.find_shape(owner, id) else { return id };
    if let Some(title) = title_member(doc, page, id) {
        return title;
    }
    if doc.shape(&at).is_none_or(|shape| shape.kind != ShapeType::Group || tables::words_refusal(shape).is_some()) {
        return id;
    }
    let reader = Reader::new(doc);
    let Some(end) = holding(&reader, walk(reader.worked(), &at)) else { return id };
    // An `ID` that a hostile file repeats names the first shape that has it, not this one: the text would go to another shape, so it stays with `id`.
    match doc.shape(&end) {
        Some(shape) if doc.find_shape(owner, shape.id).as_ref() == Some(&end) => shape.id,
        _ => id,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/text/typing_target/tests.rs"]
mod tests;
