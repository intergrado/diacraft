//! A drawing without its groups that stand nowhere on the page, for a flat file: it has no document file of DiaCraft's to hold the frame of a `draw:g` with nothing in it.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Connects, Document, FormulaSlot, MAX_SHAPE_DEPTH, Page, Shape, ShapeList};

use crate::ext::connects::end_of;
use crate::write::elements::own::stands_nowhere;

/// The cells of the place of the begin and of the end of a line, and the trigger of each.
const ENDS: [(bool, [&str; 2], &str); 2] = [(true, ["BeginX", "BeginY"], "BegTrigger"), (false, ["EndX", "EndY"], "EndTrigger")];

/// What goes from one page: the groups, and the ends that were glued to one, by the line and whether it is its begin.
struct Gone {
    groups: HashSet<u32>,
    ends: HashSet<(u32, bool)>,
}

/// `doc` without the groups that stand nowhere, and how many they are; `None` for a drawing with none. An end glued to one stays where it is, glued to nothing.
pub(crate) fn without_empty(doc: &Document) -> Option<(Document, usize)> {
    let mut out: Option<Document> = None;
    let mut count = 0usize;
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(gone) = gone_of(page) else { continue };
        count = count.saturating_add(gone.groups.len());
        let Some(slot) = out.get_or_insert_with(|| doc.clone()).pages.get_mut(at) else { continue };
        let copy = Arc::make_mut(slot);
        let names_one = |id: &u32| gone.groups.contains(id);
        copy.connects = Connects::from_vec(page.connects.iter().filter(|c| !names_one(&c.to_sheet) && !names_one(&c.from_sheet)).cloned().collect());
        if let Some(shapes) = strip(&page.shapes, &gone, 1) {
            copy.shapes = shapes;
        }
    }
    out.map(|doc| (doc, count))
}

/// The groups of `page` that stand nowhere, those inside another among them, and what is glued to them; `None` for a page with none.
fn gone_of(page: &Page) -> Option<Gone> {
    let mut groups = HashSet::new();
    let mut stack: Vec<(&Arc<Shape>, bool)> = page.shapes.iter().map(|shape| (shape, false)).collect();
    while let Some((shape, inside)) = stack.pop() {
        let goes = inside || stands_nowhere(shape);
        if goes {
            groups.insert(shape.id);
        }
        stack.extend(shape.children.iter().map(|member| (member, goes)));
    }
    if groups.is_empty() {
        return None;
    }
    let ends = page.connects.iter().filter(|c| groups.contains(&c.to_sheet)).filter_map(|c| Some((c.from_sheet, end_of(c)?))).collect();
    Some(Gone { groups, ends })
}

/// `list` without the groups that go, at any depth, and with the ends that were glued to one as plain places; `None` when nothing of it changes. The depth is the model's own cap, and a list past it is left as it is.
fn strip(list: &ShapeList, gone: &Gone, depth: usize) -> Option<ShapeList> {
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    let mut changed = false;
    for shape in list.iter() {
        if gone.groups.contains(&shape.id) {
            changed = true;
            continue;
        }
        let children =
            if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() { strip(&shape.children, gone, depth.saturating_add(1)) } else { None };
        let freed = ENDS.iter().any(|(begin, ..)| gone.ends.contains(&(shape.id, *begin)));
        if children.is_none() && !freed {
            out.push(Arc::clone(shape));
            continue;
        }
        let mut copy = Shape::clone(shape);
        if let Some(children) = children {
            copy.children = children;
        }
        if freed {
            free_ends(&mut copy, gone);
        }
        out.push(Arc::new(copy));
        changed = true;
    }
    changed.then(|| ShapeList::from_vec(out))
}

/// Takes the formulas off the ends of `line` that were glued to a group that goes, and the trigger of each, which names the group.
fn free_ends(line: &mut Shape, gone: &Gone) {
    let sheet = Arc::make_mut(&mut line.sheet);
    for (_, names, trigger) in ENDS.iter().filter(|(begin, ..)| gone.ends.contains(&(line.id, *begin))) {
        for name in names {
            if let Some(cell) = sheet.cells.get_mut(*name) {
                cell.formula = FormulaSlot::Absent;
            }
        }
        // (An end glued to a point of the group has no trigger.)
        drop(sheet.remove_cell(&CellAddr::direct(trigger)));
    }
}
