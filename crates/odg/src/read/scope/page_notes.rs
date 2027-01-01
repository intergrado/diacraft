//! What a read keeps of the shapes of one page that it noted and let go of, beside what the page's index says of them.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Connect, Shape, ShapeType, Sheet};

use crate::index::PageSource;

/// What a read keeps of the shapes of one page that it noted and let go of, beside what the page's index says of them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PageNotes {
    pub(crate) source: PageSource,
    /// The groups, those in other groups among them, each before its members.
    pub(crate) groups: Vec<NotedGroup>,
    /// The glued ends.
    pub(crate) glue: Vec<NotedGlue>,
}

/// A group that was noted.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NotedGroup {
    /// The `ID` of the group it is a member of.
    pub(crate) within: Option<u32>,
    /// The group without its members: its names, its own cells and the markup it keeps.
    pub(crate) own: Shape,
}

/// A glued end of a shape that was noted.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NotedGlue {
    /// The page's row for the end.
    pub(crate) row: Connect,
    /// Where the end is, as the cells of its shape say it.
    pub(crate) at: Option<(f64, f64)>,
}

impl PageNotes {
    /// The notes of the page `source` before any is taken.
    pub(in crate::read) fn new(source: PageSource) -> PageNotes {
        PageNotes { source, groups: Vec::new(), glue: Vec::new() }
    }

    /// Takes what is kept of `shape`, which was read whole, and lets go of the rest. `rows` are the page's rows for the glued ends of the shape and of what is in it. → the place of its own markup among
    /// the groups, when it is a group.
    pub(in crate::read) fn take(&mut self, shape: Arc<Shape>, rows: Vec<Connect>) -> Option<usize> {
        let first = self.groups.len();
        let mut ends: HashMap<u32, Vec<Connect>> = HashMap::new();
        for row in rows {
            ends.entry(row.from_sheet).or_default().push(row);
        }
        let mut stack: Vec<(Option<u32>, Arc<Shape>)> = vec![(None, shape)];
        while let Some((within, shape)) = stack.pop() {
            for row in ends.remove(&shape.id).unwrap_or_default() {
                self.glue.push(NotedGlue { at: place_of(&shape.sheet, row.from_cell.as_deref()), row });
            }
            // (A deleted-member marker is no shape of the drawing, and the shape that holds nothing else is no group.)
            if shape.del || shape.kind != ShapeType::Group {
                continue;
            }
            let mut own = Arc::unwrap_or_clone(shape);
            let members = std::mem::take(&mut own.children);
            stack.extend(members.iter().rev().map(|member| (Some(own.id), Arc::clone(member))));
            self.groups.push(NotedGroup { within, own });
        }
        (self.groups.len() > first).then_some(first)
    }

    /// The group without its members at the place `at` that [`PageNotes::take`] gave.
    pub(in crate::read) fn group_mut(&mut self, at: usize) -> Option<&mut Shape> {
        self.groups.get_mut(at).map(|group| &mut group.own)
    }
}

/// Where the end is that the cell `from` of `sheet` begins the place of.
fn place_of(sheet: &Sheet, from: Option<&str>) -> Option<(f64, f64)> {
    let (x, y) = match from? {
        "BeginX" => ("BeginX", "BeginY"),
        "EndX" => ("EndX", "EndY"),
        _ => return None,
    };
    let number = |name: &str| sheet.cell(name)?.value.as_ref()?.number();
    number(x).zip(number(y))
}
