//! What a group has for the margins of its words, and for where they stand up and down, when no cell of its own says it (its text style, then the root).

use std::cell::OnceCell;
use std::collections::HashMap;

use diacraft_doc::{CellAddr, Page, Resolver, Shape, SheetRef};

use super::super::Steps;

/// The largest number of inches a margin may be from the usual one and be the same: what a length comes back with from the file it was written in.
const SAME: f64 = crate::write::elements::groups::FRAME_TOLERANCE;

/// The style sheets a page's groups have their margins from, and its groups by their `ID`. The groups are looked for when the first of them is asked for, since most pages ask for none.
pub(in crate::ext::docfile) struct UsualBlock<'a> {
    resolver: &'a Resolver<'a>,
    page: &'a Page,
    groups: OnceCell<HashMap<u32, &'a Shape>>,
}

impl<'a> UsualBlock<'a> {
    /// Those of the groups of `page`, a page of the document that `resolver` reads.
    pub(in crate::ext::docfile) fn new(resolver: &'a Resolver<'a>, page: &'a Page) -> UsualBlock<'a> {
        UsualBlock { resolver, page, groups: OnceCell::new() }
    }

    /// Whether `value` is what the group `id` has for the cell `name` with no cell of its own. A group with a link to a master has it from there, and is never answered for. The groups are found by
    /// one walk of the page, a step for each shape.
    pub(super) fn is(&self, id: u32, name: &str, value: f64, steps: &mut Steps) -> bool {
        let Some(group) = self.groups.get_or_init(|| groups_of(self.page, steps)).get(&id).filter(|group| group.master.is_none()) else {
            return false;
        };
        if !steps.take(1) {
            return false;
        }
        let number = |sheet: u32| {
            let found = self.resolver.resolve(&SheetRef::Style(sheet), &CellAddr::direct(name))?;
            found.value.cell?.value.as_ref()?.number()
        };
        let usual = group.sheet.links.text.and_then(number).or_else(|| number(0));
        usual.is_some_and(|usual| (usual - value).abs() <= SAME)
    }
}

/// The groups of `page` by their `ID`, and none when the steps are used up.
fn groups_of<'a>(page: &'a Page, steps: &mut Steps) -> HashMap<u32, &'a Shape> {
    let mut found = HashMap::new();
    let mut open: Vec<&'a Shape> = page.shapes.iter().map(|shape| &**shape).collect();
    while let Some(shape) = open.pop() {
        if !steps.take(1) {
            return HashMap::new();
        }
        if !shape.children.is_empty() {
            open.extend(shape.children.iter().map(|member| &**member));
            found.entry(shape.id).or_insert(shape);
        }
    }
    found
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/ext/docfile/groups_write/usual_block/tests.rs"]
mod tests;
