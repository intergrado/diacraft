//! The groups of a file that hold data which they did not hold as the drawing was read or last saved, so that their entry in DiaCraft's document file would be new to
//! the file. Such an entry is found by a name that no other group of the page has: the engine gives one to a group that has none, or that shares its name.
//!
//! **What an entry may hold with no name of its own is no such data**: the frame, its formulas, the `ID`, the units and the deleted-member markers
//! (`holds_a_frame_alone`). The mark that routing gives a group a connector is glued to (`ObjType` 1) is such data: only an entry holds it, and the drawing has it. The 8 and 9 of a group with members
//! that routes go round are none: the reader of the file gives them again.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{CellName, Page, Section, Shape, Sheet, alt_text};
use diacraft_sheetxml::{SheetDelta, sheet_delta};

use super::super::{GROUP_FRAME, GroupKeys, Steps, charge_sheet, group_native_of, same_in_any_unit};
use super::face_says::SAID;
use super::is_member_mark;
use crate::ext::body::sheet_node;
use crate::write::elements::groups::{BLOCK_SAID, TEXT_SECTIONS, holds_text};
use crate::write::{WriteError, elements::own};

/// The groups among `candidates` (by `ID`) of the page `now` that hold data of their own which `was`, the same page as the file holds it, did not give them. **A title or a
/// description is not counted**: a save writes them on the group's element, so a change of one needs no name. A step for each shape of both pages, and for each cell,
/// section and row of a candidate, within `room`. Of the result, `ids`, `steps` and `over` are filled.
#[must_use]
pub fn groups_with_new_data(was: &Page, now: &Page, candidates: &HashSet<u32>, room: u64) -> GroupKeys {
    let mut steps = Steps::new(room);
    let mut ids = HashSet::new();
    let (before, after) = (groups_of(was, &mut steps), groups_of(now, &mut steps));
    for id in candidates {
        if let (Some(held), Some(shape)) = (before.get(id), after.get(id))
            && holds_more((shape, held), &mut steps)
        {
            ids.insert(*id);
        }
    }
    GroupKeys { ids, data: HashSet::new(), looks: HashSet::new(), steps: steps.used(), over: steps.over() }
}

/// The groups of `page` by their `ID`: a step for each shape looked at, and none found past the room.
fn groups_of<'p>(page: &'p Page, steps: &mut Steps) -> HashMap<u32, &'p Shape> {
    let mut groups = HashMap::new();
    let mut stack: Vec<&'p Arc<Shape>> = page.shapes.iter().rev().collect();
    while let Some(shape) = stack.pop() {
        if !steps.take(1) {
            break;
        }
        if !shape.del && own::is_drawn_group(shape) {
            stack.extend(shape.children.iter().rev());
            groups.insert(shape.id, &**shape);
        }
    }
    groups
}

/// Whether the group `shape` holds what `held`, the same group as the file holds it, does not: cells and sections beyond what the markup of a group says, that `held` lacks or has other.
fn holds_more((shape, held): (&Shape, &Shape), steps: &mut Steps) -> bool {
    if !charge_sheet(steps, &shape.sheet) || !charge_sheet(steps, &held.sheet) {
        return false;
    }
    let (native_now, native_was) = (native(shape), native(held));
    let (now, was) = (sheet_delta(&shape.sheet, &native_now), sheet_delta(&held.sheet, &native_was));
    if now.cells.removed.iter().any(|name| !was.cells.removed.contains(name))
        || now.removed_sections.iter().any(|key| !was.removed_sections.contains(key))
    {
        return true;
    }
    // (Words on a face, now or as the file holds the group, bring cells and rows that the face says, whether the words come or go.)
    let worded = holds_text(shape) || holds_text(held);
    // A sheet the codec refuses counts as other: the writer says why.
    match (said(&now, worded), said(&was, worded)) {
        (Ok(now), Ok(was)) => adds(&now, &was, steps),
        _ => true,
    }
}

/// What the markup of the group `shape` says, as the entry of a group with no name is made against it (`finish_group_entry`), its frame, and the mark of members that the reader gives again.
fn native(shape: &Shape) -> Sheet {
    let mut native = group_native_of(shape, false, false);
    let mark = shape.sheet.cells.get("ObjType").filter(|cell| is_member_mark(cell)).map(|cell| ("ObjType", cell));
    for (name, cell) in GROUP_FRAME.into_iter().filter_map(|name| Some((name, shape.sheet.cells.get(name)?))).chain(mark) {
        native.cells.insert(CellName::new(name), cell.clone());
    }
    native
}

/// The cells and sections of `delta` as an entry holds them, but for what is no data of a group with no name: its title and description (they stand on the group's element) and, of a
/// group with words (`worded`), what its face says of them and the rows that ride on the face.
fn said(delta: &SheetDelta<'_>, worded: bool) -> Result<El, WriteError> {
    let of_a_face = |name: &str| worded && (SAID.contains(&name) || BLOCK_SAID.iter().any(|(said, _)| *said == name));
    let mut sheet = Sheet::default();
    for (name, cell) in &delta.cells.changed {
        if !of_a_face(name.as_str()) {
            sheet.cells.insert((*name).clone(), (*cell).clone());
        }
    }
    sheet.sections = delta.sections.iter().filter_map(|changed| kept(changed.section, worded)).collect();
    sheet_node(&sheet)
}

/// `section` without the rows of a title and of a description, or `None` where it holds nothing else, or holds the rows of the words of a face (`worded`).
fn kept(section: &Section, worded: bool) -> Option<Arc<Section>> {
    if worded && TEXT_SECTIONS.contains(&section.name.as_str()) {
        return None;
    }
    let mut kept = section.clone();
    if kept.name.as_str() == alt_text::SECTION {
        kept.retain_rows(|row| !matches!(row.name.as_deref(), Some(alt_text::TITLE_ROW | alt_text::DESCRIPTION_ROW)));
        if kept.rows.is_empty() && kept.cells.is_empty() {
            return None;
        }
    }
    Some(Arc::new(kept))
}

/// Whether the sheet element `now` has a cell or a section that `was` lacks, or has other under the same name: a step for each.
fn adds(now: &El, was: &El, steps: &mut Steps) -> bool {
    let held: HashMap<_, &Node> = was.children.iter().filter_map(|node| Some((key_of(node)?, node))).collect();
    now.children.iter().any(|node| {
        let same = key_of(node)
            .and_then(|key| held.get(&key))
            .is_some_and(|held| same_in_any_unit(std::slice::from_ref(node), std::slice::from_ref(*held), steps));
        !same
    })
}

/// What a cell or a section of a sheet element is called: its element, its `N` and its `IX`.
fn key_of(node: &Node) -> Option<(&str, Option<&str>, Option<&str>)> {
    let Node::El(element) = node else { return None };
    Some((&element.name, element.attr("N"), element.attr("IX")))
}
