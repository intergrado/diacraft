//! **The fields of the Drawing Aids**: what a drop of a dimension, a Room measure, a banner or a title block writes and works out, and the refresh when the
//! page's drawing scale or units change. The stencils' masters are the family's (`family_drawing_aids`).

use std::collections::HashSet;

use diacraft_doc::{Document, Shape};

use crate::local_time::Now;
use crate::stencil::{MasterSpec, stencil_of_guid};

/// The stencils of the Drawing Aids, whose shapes' fields the refresh reads.
const STENCILS: [&str; 11] = [
    "annotations",
    "banners",
    "line-patterns",
    "fill-patterns-scaled",
    "fill-patterns-unscaled",
    "dimensioning-engineering",
    "drawing-tools",
    "icon-sets",
    "symbols",
    "title-blocks",
    "dimensioning-architectural",
];

/// The fields a drop writes the formula of: the master, how many of its members stand after the one that holds the field, the field's `IX`, and the formula.
const LIVE: [(&str, usize, u32, &str); 8] = [
    ("title-blocks.date", 0, 0, "FORMAT(NOW(),\"d MMMM yyyy\")"),
    ("title-blocks.revised", 0, 0, "FORMAT(DOCLASTEDIT(),\"d MMMM yyyy\")"),
    ("title-blocks.filename", 0, 0, "FILENAME()"),
    ("title-blocks.file-path", 0, 0, "DIRECTORY()"),
    ("title-blocks.file-path", 0, 1, "FILENAME()"),
    // The day of Date Block 1 stands on the member before its last one, which holds the month and the year.
    ("banners.date-block-1", 1, 0, "FORMAT(NOW(),\"d\")"),
    ("banners.date-block-1", 0, 0, "FORMAT(NOW(),\"MMMM yyyy\")"),
    ("banners.date-block-2", 0, 0, "FORMAT(NOW(),\"d MMMM yyyy\")"),
];

/// Whether the master `id` is a Drawing Aids master (its stencil is the first part of its id).
pub(super) fn has_fields(id: &str) -> bool {
    id.split_once('.').is_some_and(|(stencil, _)| STENCILS.contains(&stencil))
}

/// The masters of the drawing that are of the stencils with fields (their stencil by the identity the drawing holds), found once: a lookup of the master of each shape would walk the list of masters for each.
fn ours(doc: &Document) -> HashSet<u32> {
    let stencil = |m: &diacraft_doc::Master| m.raw.get("BaseID").or(m.unique_id.as_deref()).and_then(stencil_of_guid);
    doc.masters.iter().filter(|m| stencil(m).is_some_and(|id| STENCILS.contains(&id))).map(|m| m.id).collect()
}

/// Whether the shape comes from one of the masters `masters`.
fn of_one(masters: &HashSet<u32>, shape: &Shape) -> bool {
    shape.master.is_some_and(|m| masters.contains(&m))
}

/// Our rule: the fields of a master of the Drawing Aids (a dimension's length, a Room measure, a title block's date, page or scale) show what they work out
/// to where the shape lands, in the drop's own edit, and again when the page's drawing scale or units change ([`refresh_page`]): a field reads its page, which no cell of the shape
/// changes. A refresh that cannot be made leaves the text as it was.
pub(super) fn on_drop(doc: &mut Document, page: u32, id: u32, spec: &MasterSpec, now: Option<&Now>) {
    // The master is read first: a drop of any other family's master looks at nothing of the page.
    if !has_fields(spec.id) {
        return;
    }
    let Some(at) = doc.find_shape(diacraft_doc::Owner::Page(page), id) else { return };
    let members = doc.shape(&at).map_or(0, |shape| shape.children.len());
    // The fields that read the clock or the file take their formula on the member that shows them.
    for &(_, after, ix, formula) in LIVE.iter().filter(|(master, ..)| *master == spec.id) {
        let Some(member) = members.checked_sub(after + 1) else { continue };
        let mut path = at.path.clone();
        path.push(u32::try_from(member).unwrap_or(u32::MAX));
        if let Some(member) = crate::draw::shape_mut(doc, page, &path) {
            let addr = diacraft_doc::CellAddr::in_row("Field", None, diacraft_doc::RowKey::Ix(ix), "Value");
            let cell = diacraft_doc::Cell::with_formula(formula, Some(diacraft_doc::Value::from_text(""))).with_unit("STR");
            // A drawing that deleted the row leaves it as it is: the refresh below then leaves the text as it was.
            if let Err(why) = std::sync::Arc::make_mut(&mut member.sheet).set_cell(&addr, cell) {
                log::warn!("a title block's field at {addr:?} was refused: {why}");
            }
        }
    }
    let refs: Vec<diacraft_doc::ShapeRef> = std::iter::once(at.clone())
        .chain((0..members).map(|k| {
            let mut path = at.path.clone();
            path.push(u32::try_from(k).unwrap_or(u32::MAX));
            diacraft_doc::ShapeRef { owner: at.owner, path }
        }))
        .collect();
    let env = crate::draw::fields::Env::new(now.cloned(), None);
    let _ = crate::draw::fields::refresh(doc, crate::draw::fields::Scope::Refs(page, &refs), &env, false);
}

/// [`on_drop`]'s refresh for every shape of the stencils on `page`: after a change of the page's scale or units, or of its dimension defaults. **A shape of the family inside a
/// group is found too**, the walk going into the members (bounded as the other page walks are).
pub(super) fn refresh_page(doc: &mut Document, page: u32) {
    let Some(held) = doc.page(page) else { return };
    // The page's fields are worked out where it holds a shape of the stencils (a title block's are on its members, which a refresh of the page reaches). The walk visits every shape
    // of the page, as a page's shape list and `MAX_SHAPE_DEPTH` bound it, so that a shape past a long run of others is found too.
    let masters = ours(doc);
    let found = !masters.is_empty() && {
        let mut found = false;
        let mut stack: Vec<(&diacraft_doc::ShapeList, usize)> = vec![(&held.shapes, 1)];
        'walk: while let Some((list, depth)) = stack.pop() {
            for shape in list.iter() {
                if of_one(&masters, shape) {
                    found = true;
                    break 'walk;
                }
                if depth < diacraft_doc::MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                    stack.push((&shape.children, depth + 1));
                }
            }
        }
        found
    };
    if found {
        let _ = crate::draw::fields::refresh(doc, crate::draw::fields::Scope::Page(page), &crate::draw::fields::Env::none(), false);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/fields/tests.rs"]
pub(super) mod tests;
