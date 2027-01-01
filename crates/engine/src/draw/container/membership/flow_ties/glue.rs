//! What the ends of the lines of a page are glued to.

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::Connect;

use crate::draw::Which;

/// What the begin and the end of each one-dimensional shape of a page are glued to, by the `ID` of the shape: the first `Connect` row of an end is the one that counts.
#[derive(Default)]
pub(in crate::draw::container::membership) struct Glue {
    ends: HashMap<u32, [Option<u32>; 2]>,
}

impl Glue {
    pub(in crate::draw::container::membership) fn read<'c>(rows: impl IntoIterator<Item = &'c Connect>) -> Glue {
        let mut ends: HashMap<u32, [Option<u32>; 2]> = HashMap::new();
        for row in rows {
            let Some(which) = Which::of_cell(row.from_cell.as_deref()) else { continue };
            let [begin, end] = ends.entry(row.from_sheet).or_default();
            let slot = match which {
                Which::Begin => begin,
                Which::End => end,
            };
            slot.get_or_insert(row.to_sheet);
        }
        Glue { ends }
    }

    /// The shapes that the begin and the end of `id` are glued to.
    pub(super) fn of(&self, id: u32) -> [Option<u32>; 2] {
        self.ends.get(&id).copied().unwrap_or_default()
    }

    /// The lines with a glued end.
    pub(super) fn lines(&self) -> impl Iterator<Item = u32> + '_ {
        self.ends.keys().copied()
    }

    /// The lines glued at an end to a shape that `asked` says yes for.
    pub(super) fn lines_on(&self, asked: impl Fn(u32) -> bool) -> BTreeSet<u32> {
        self.ends.iter().filter(|(_, ends)| ends.iter().flatten().any(|to| asked(*to))).map(|(id, _)| *id).collect()
    }

    /// The lines with both ends glued.
    pub(super) fn with_both_ends(&self) -> HashSet<u32> {
        self.ends.iter().filter(|(_, ends)| ends.iter().all(Option::is_some)).map(|(id, _)| *id).collect()
    }
}
