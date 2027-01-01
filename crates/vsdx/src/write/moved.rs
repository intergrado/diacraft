//! **What the shapes that an edit only moved add to the pages of a VSDX file** ([`moved_shapes`]), for a caller that keeps what the pages have from one edit to the next.
//!
//! A walk of what an edit copied counts a moved shape as a new one, with all that the writer may give a shape, and what it had before is in the page already: a page kept so grows by the whole drawing
//! each time all of it is moved. But **no pass of the writer reads the number of a cell of [`PLACE`]**, so it gives a moved shape what it gave it before: the same cells, rows and marks, and no more
//! bytes than the numbers are longer by. So an edit is taken as two: one that did everything else it did, whose drawing is [`Moved::unmoved`], and one that moved shapes and did nothing else.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, Document, Owner, Resolver, Shape, ShapeList, ShapeRef, Sheet, SheetRef};

use super::part_size::MOST_BYTES_AN_ITEM;
use crate::pages::{open_paths, picture_cells};

/// The cells that say where a shape stands. The writer asks of one whether it is there (`pages/member_pins.rs`), and never what it says.
const PLACE: [&str; 6] = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY"];

/// An edit with the moves of shapes taken out of it.
#[derive(Clone, Debug)]
pub struct Moved {
    /// The drawing that the edit made, with each shape that it only moved as the drawing before has it: the very allocation, so that a walk of what the edit copied passes it.
    pub unmoved: Document,
    /// The most XML items that the moves add to the pages. A move adds none itself: a save into the file gives a shape that was edited the cells for other programs.
    pub items: u64,
    /// The most bytes that the moves add to the pages.
    pub bytes: u64,
}

/// A shape that was only moved.
struct Found<'a> {
    page: usize,
    /// Its place on the page, by the places of the groups that hold it.
    path: Vec<u32>,
    was: &'a Arc<Shape>,
    now: &'a Shape,
    /// How many bytes longer the numbers of its place are.
    longer: u64,
}

/// The shapes that differ between the drawing before the edit and the one it made.
#[derive(Default)]
struct Walk<'a> {
    moved: Vec<Found<'a>>,
    /// The shapes that the edit put into the lists that it changed.
    put: HashSet<*const Shape>,
}

impl<'a> Walk<'a> {
    /// Looks at the lists `was` and `now` of the page `page`, before the edit and after it, and at those of the groups that it changed.
    fn page(&mut self, page: usize, was: &'a ShapeList, now: &'a ShapeList) {
        let mut stack = vec![(was, now, Vec::new())];
        while let Some((was, now, group)) = stack.pop() {
            let before = was.iter().map(Some).chain(std::iter::repeat(None));
            for (at, (now, was)) in now.iter().zip(before).enumerate() {
                if was.is_some_and(|was| Arc::ptr_eq(was, now)) {
                    continue;
                }
                let path = || group.iter().copied().chain(u32::try_from(at)).collect::<Vec<u32>>();
                if let Some((was, longer)) = was.and_then(|was| Some((was, longer_by(was, now)?))) {
                    self.moved.push(Found { page, path: path(), was, now, longer });
                    continue;
                }
                self.put.insert(Arc::as_ptr(now));
                self.put.extend(now.children.walk().map(|(member, _)| Arc::as_ptr(member)));
                if let Some(was) = was.filter(|was| !was.children.is_same_list_as(&now.children)) {
                    stack.push((&was.children, &now.children, path()));
                }
            }
        }
    }
}

/// The edit that made `next` of `before`, with the moves of shapes taken out of it. `None` when it only moved no shape.
#[must_use]
pub fn moved_shapes(before: &Document, next: &Document) -> Option<Moved> {
    let mut walk = Walk::default();
    for (at, (was, page)) in before.pages.iter().zip(next.pages.iter()).enumerate() {
        if was.id == page.id && !Arc::ptr_eq(was, page) {
            walk.page(at, &was.shapes, &page.shapes);
        }
    }
    let Walk { mut moved, put } = walk;
    // A shape that the edit put somewhere else as it was is on the page there, and may not be there twice.
    moved.retain(|found| !put.contains(&Arc::as_ptr(found.was)));
    if moved.is_empty() {
        return None;
    }
    let resolver = Resolver::new(next);
    let mut out = Moved { unmoved: next.clone(), items: 0, bytes: 0 };
    for Found { page, path, was, now, longer } in moved {
        *place_mut(&mut out.unmoved, page, &path)? = Arc::clone(was);
        let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(next.pages.get(page)?.id), path });
        let given = open_paths::items_of_an_edited_shape(&resolver, &at).saturating_add(picture_cells::items_of_an_edited_shape(&resolver, &at, now));
        out.items = out.items.saturating_add(given);
        out.bytes = out.bytes.saturating_add(longer).saturating_add(given.saturating_mul(MOST_BYTES_AN_ITEM));
    }
    Some(out)
}

/// The place of the shape at `path` of the page `page`.
fn place_mut<'d>(doc: &'d mut Document, page: usize, path: &[u32]) -> Option<&'d mut Arc<Shape>> {
    let (last, groups) = path.split_last()?;
    let mut list = &mut Arc::make_mut(doc.pages.get_mut(page)?).shapes;
    for at in groups {
        list = &mut Arc::make_mut(list.get_mut(usize::try_from(*at).ok()?)?).children;
    }
    list.get_mut(usize::try_from(*last).ok()?)
}

/// How many bytes longer the numbers of the place of `now` are than those of `was`. `None` where the two differ by anything else.
fn longer_by(was: &Shape, now: &Shape) -> Option<u64> {
    let (old, new) = (&was.sheet, &now.sheet);
    if was.id != now.id || !was.children.is_same_list_as(&now.children) || old.cells.len() != new.cells.len() {
        return None;
    }
    let mut longer = 0u64;
    for ((name, old), (other, new)) in old.cells.iter().zip(new.cells.iter()) {
        if name != other {
            return None;
        }
        if old == new {
            continue;
        }
        if !PLACE.contains(&name.as_str()) || without_value(old) != without_value(new) {
            return None;
        }
        longer = longer.saturating_add(digits(new)?.saturating_sub(digits(old)?));
    }
    (same_beside_cells(old, new) && without_sheet(was) == without_sheet(now)).then_some(longer)
}

/// How long the value of `cell` is, when it is a number in plain digits, each of which is one byte of the file.
fn digits(cell: &Cell) -> Option<u64> {
    let text = cell.value.as_ref()?.text();
    let plain = text.bytes().all(|byte| byte.is_ascii_digit() || matches!(byte, b'+' | b'-' | b'.' | b'e' | b'E'));
    (plain && !text.is_empty()).then(|| u64::try_from(text.len()).ok()).flatten()
}

fn same_beside_cells(was: &Sheet, now: &Sheet) -> bool {
    let Sheet { links, cells: _, sections, raw, passthrough, ext } = was;
    // Most sections are the very ones they were, and nothing of them is read.
    let same = sections.len() == now.sections.len() && sections.iter().zip(&now.sections).all(|(was, now)| Arc::ptr_eq(was, now) || was == now);
    same && *links == now.links && *raw == now.raw && *passthrough == now.passthrough && *ext == now.ext
}

fn without_value(cell: &Cell) -> Cell {
    Cell { value: None, ..cell.clone() }
}

/// `shape` with no sheet and no members.
fn without_sheet(shape: &Shape) -> Shape {
    Shape { sheet: Arc::default(), children: ShapeList::new(), ..shape.clone() }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/write/moved/tests.rs"]
mod tests;
