//! What the members of a group read of it: a theme reaches a group that draws nothing itself for the families of which a member's cell reads the group's.
//!
//! A member reads its group by a formula that names it, as `Sheet.5!LineColor`: one of its own, or one of the master's shape that it stands for. **What a member of the master reads counts for every
//! instance**, for one whose member holds a colour of a person's over it too: nothing shows of the link there, and all the instances take the theme through the one master.
//!
//! **Cost.** A master is looked at once for a command. On the page the cells that members hold of their own are looked at once, for the outermost group and all the groups in it.

use std::collections::HashMap;

use diacraft_doc::{
    Cell, Document, Family, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeList, ShapeRef, Sheet, cell_info, direct_cell_spelling,
};
use diacraft_formula::{CellRef, Qualifier};

use crate::snap::hold::any_ref;
use crate::theme::apply::note_members;
use crate::theme::masters::MasterShape;
use crate::theme::style::is_given;

/// What the members of the groups that one command meets read of them.
#[derive(Default)]
pub(in crate::theme) struct GroupReads {
    masters: HashMap<u32, Groups>,
    page: Groups,
    /// The group of a page whose members were looked at last, with those of the groups in it.
    looked: Option<ShapeRef>,
}

/// For the line, the fill with the effects, and the words, whether a theme reaches a group: the three families of a shape's style, in the order of its links.
pub(in crate::theme) type Reached = [bool; 3];

/// The groups that a member reads, by their places, and the families of the cells that are read.
type Groups = HashMap<Vec<u32>, Reached>;

impl GroupReads {
    /// The families of the group at `at` that its members read. `stands` is the shape of a master that the group stands for.
    pub(super) fn of(&mut self, doc: &Document, at: &ShapeRef, stands: Option<&MasterShape>) -> Reached {
        if let Owner::Master(master) = at.owner {
            return self.of_master(doc, master, &at.path);
        }
        if !self.looked.as_ref().is_some_and(|looked| looked.owner == at.owner && at.path.starts_with(&looked.path)) {
            self.page.clear();
            if let Some(group) = doc.shape(at) {
                look(group, &at.path, &mut self.page);
            }
            self.looked = Some(at.clone());
        }
        let own = self.page.get(&at.path).copied().unwrap_or_default();
        let theirs = stands.map(|stands| self.of_master(doc, stands.master, &stands.path)).unwrap_or_default();
        either(own, theirs)
    }

    /// The families of the shape at `path` of master `master` that its members read.
    fn of_master(&mut self, doc: &Document, master: u32, path: &[u32]) -> Reached {
        let groups = self.masters.entry(master).or_insert_with(|| {
            let mut groups = Groups::new();
            for (place, top) in (0..).zip(doc.master(master).into_iter().flat_map(|held| held.shapes.iter())) {
                look(top, &[place], &mut groups);
            }
            groups
        });
        groups.get(path).copied().unwrap_or_default()
    }
}

fn either(one: Reached, other: Reached) -> Reached {
    let [line, fill, words] = one;
    let [other_line, other_fill, other_words] = other;
    [line || other_line, fill || other_fill, words || other_words]
}

/// Notes in `groups` what the members of `outer`, which is at `place`, read of it and of the groups in it, to any depth. At most as many shapes as a page holds are looked at.
fn look(outer: &Shape, place: &[u32], groups: &mut Groups) {
    // One frame for each level: the list walked, the place of the next shape in it, and the `ID` of the group whose members they are.
    let mut stack: Vec<(&ShapeList, usize, u32)> = vec![(&outer.children, 0, outer.id)];
    let mut path = place.to_vec();
    let mut seen = 0_usize;
    while let Some(frame) = stack.last_mut() {
        let (list, at, _) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        seen = seen.saturating_add(1);
        if seen > MAX_SHAPES_PER_PAGE {
            break;
        }
        path.truncate(place.len().saturating_add(stack.len()).saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        if shape.del {
            continue;
        }
        for (id, family) in cells_read(&shape.sheet) {
            // The nearest group of that `ID`; its place is that of the member without the steps inside it.
            let Some(level) = stack.iter().rposition(|(_, _, group)| *group == id) else { continue };
            let group = path.get(..place.len().saturating_add(level)).unwrap_or_default();
            if let Some(read) = groups.entry(group.to_vec()).or_default().get_mut(family) {
                *read = true;
            }
        }
        if path.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0, shape.id));
        }
    }
    note_members(seen);
}

/// The cells of other shapes that the look of a member reads: the `ID` of each shape, and the family of the cell, for those that the `Theme` style gives.
fn cells_read(sheet: &Sheet) -> Vec<(u32, usize)> {
    let mut found = Vec::new();
    let mut read = |section: Option<&str>, name: &str, cell: &Cell| {
        // Only a formula that names a sheet reads another shape, and only a cell of a style's families is a part of the look.
        if cell.formula.text().is_some_and(|text| text.contains('!')) && cell_info(section, name).class.family().is_some() {
            any_ref(Some(cell), |reference| {
                found.extend(named_cell(reference));
                false
            });
        }
    };
    for (name, cell) in &sheet.cells {
        read(None, name.as_str(), cell);
    }
    for section in &sheet.sections {
        let of_row = section.rows.iter().flat_map(|row| row.cells.iter());
        for (name, cell) in section.cells.iter().chain(of_row) {
            read(Some(section.name.as_str()), name.as_str(), cell);
        }
    }
    found
}

/// The `ID` that `reference` names a shape by, as `Sheet.5!LineColor`, and the family of the cell, where the `Theme` style gives such a cell.
fn named_cell(reference: &CellRef) -> Option<(u32, usize)> {
    let [Qualifier::Path(sheet)] = reference.qualifiers.as_slice() else { return None };
    let [word, id] = sheet.as_slice() else { return None };
    if !word.name.eq_ignore_ascii_case("sheet") {
        return None;
    }
    let family = match reference.path.as_slice() {
        [cell] => direct_cell_spelling(&cell.name).filter(|name| is_given(name)).and_then(|name| cell_info(None, name).class.family())?,
        [section, cell] => is_of_the_words(&section.name, &cell.name).then_some(Family::Text)?,
        _ => return None,
    };
    Some((id.name.parse().ok()?, place_of(family)))
}

/// Whether the cell `name` of the section `section` is one of the two cells of words that the `Theme` style gives.
fn is_of_the_words(section: &str, name: &str) -> bool {
    let is = |held: &str, words: [&str; 2]| words.iter().any(|word| held.eq_ignore_ascii_case(word));
    is(section, ["Char", "Character"]) && is(name, ["Color", "Font"])
}

/// The place of a family among the links of a shape.
const fn place_of(family: Family) -> usize {
    match family {
        Family::Line => 0,
        Family::Fill => 1,
        Family::Text => 2,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/theme/figure_groups/group_reads/tests.rs"]
mod tests;
