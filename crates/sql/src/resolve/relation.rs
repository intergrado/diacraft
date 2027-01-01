//! The foreign keys, each with the parent it refers to and what the keys of both tables say of it.

use std::collections::HashSet;

use super::{Keys, positions};
use crate::draft::{Draft, Foreign, ParentColumns, Table};
use crate::ledger::Ledger;
use crate::notes::class;
use crate::{Error, ForeignKey, ProblemCode};

/// The tables whose foreign keys are matched to their parents.
pub(super) struct Relations<'d> {
    draft: &'d Draft,
    keys: &'d [Keys],
    /// Where each table stands among those that are left, and each of its columns in its order.
    positions: Vec<(usize, Vec<usize>)>,
}

/// The parent of a foreign key.
#[derive(Default)]
struct Parent {
    /// The place of its table in the draft.
    table: Option<usize>,
    /// The names of its columns, and their places as they were made. No places when they are not known, or not as many as the child's.
    columns: Vec<String>,
    places: Vec<usize>,
}

/// What makes two foreign keys of one table the same: the parent, or its name when the script has no such table, and the pairs of columns.
type Same = (Result<usize, String>, Vec<(usize, String)>);

impl<'d> Relations<'d> {
    pub(super) fn new(draft: &'d Draft, keys: &'d [Keys]) -> Relations<'d> {
        let mut left = 0_usize;
        let place = |table: &Table| {
            let at = left;
            left = left.saturating_add(usize::from(!table.dropped));
            (at, positions(table))
        };
        Relations { draft, keys, positions: draft.tables.iter().map(place).collect() }
    }

    /// The foreign keys by child in the order of the tables, those of one child in the order of the script.
    pub(super) fn resolve(&self, ledger: &mut Ledger) -> Result<Vec<ForeignKey>, Error> {
        let mut resolved = Vec::new();
        for (place, table) in self.draft.tables.iter().enumerate().filter(|(_, table)| !table.dropped) {
            let mut seen: HashSet<Same> = HashSet::new();
            // For each column of the table, the last foreign key that has it.
            let mut member = vec![0_usize; table.columns.len()];
            for (number, foreign) in table.foreign.iter().enumerate() {
                let Some(columns) = child_columns(table, foreign, ledger) else { continue };
                let parent = self.parent(table, foreign, columns.len(), ledger)?;
                if !seen.insert(same(foreign, &columns, &parent)) {
                    continue;
                }
                self.tell(table, foreign, &parent, ledger);
                for column in &columns {
                    if let Some(slot) = member.get_mut(*column) {
                        *slot = number.saturating_add(1);
                    }
                }
                let holds = |key: &[usize], ledger: &mut Ledger| {
                    !key.is_empty()
                        && key.iter().all(|column| {
                            ledger.work.looked(1);
                            member.get(*column) == Some(&number.saturating_add(1))
                        })
                };
                resolved.push(self.finished(place, table, foreign, (columns, parent), holds, ledger));
            }
        }
        Ok(resolved)
    }

    /// The parent that `foreign` of `child` refers to with `count` columns. The memory of the names it copies is taken: a few words of the script may refer to a wide key.
    fn parent(&self, child: &Table, foreign: &Foreign, count: usize, ledger: &mut Ledger) -> Result<Parent, Error> {
        ledger.work.looked(4);
        let name = &foreign.parent.name.text;
        let beside = if foreign.parent.schema.is_none() { self.draft.find_in(child.path.schema(), name) } else { None };
        let table = beside.or_else(|| self.draft.find(&foreign.parent));
        let given = match &foreign.parent_columns {
            ParentColumns::Named(names) => {
                ledger.take_names(names)?;
                names.clone()
            }
            ParentColumns::PrimaryKey | ParentColumns::Unknown => Vec::new(),
        };
        let Some(place) = table else { return Ok(Parent { columns: given, ..Parent::default() }) };
        let (Some(parent), Some(keys)) = (self.draft.tables.get(place), self.keys.get(place)) else { return Ok(Parent::default()) };
        let places = match &foreign.parent_columns {
            ParentColumns::PrimaryKey => keys.primary.clone(),
            ParentColumns::Unknown => Vec::new(),
            ParentColumns::Named(names) => {
                ledger.work.looked(names.len());
                names.iter().map(|name| parent.names.find(name)).collect::<Option<Vec<usize>>>().unwrap_or_default()
            }
        };
        let columns = if given.is_empty() {
            let names: Vec<&String> = places.iter().filter_map(|place| parent.columns.get(*place)).map(|column| &column.name).collect();
            ledger.take_names(names.iter().copied())?;
            names.into_iter().cloned().collect()
        } else {
            given
        };
        Ok(Parent { table, columns, places: if places.len() == count { places } else { Vec::new() } })
    }

    /// Tells a parent that is not in the script, and columns of it that do not fit.
    fn tell(&self, child: &Table, foreign: &Foreign, parent: &Parent, ledger: &mut Ledger) {
        let class = match parent.table {
            None => class::PARENT_UNKNOWN,
            Some(_) if parent.places.is_empty() => class::PARENT_KEY_UNKNOWN,
            Some(_) => return,
        };
        ledger.notes.add(class, &format!("{}: {}", child.name(), foreign.parent.written()));
    }

    fn finished(
        &self,
        place: usize,
        child: &Table,
        foreign: &Foreign,
        (columns, parent): (Vec<usize>, Parent),
        holds: impl Fn(&[usize], &mut Ledger) -> bool,
        ledger: &mut Ledger,
    ) -> ForeignKey {
        let mut required = columns.iter().map(|column| child.columns.get(*column).is_some_and(|column| column.required));
        let optional = if foreign.match_full { !required.any(|required| required) } else { !required.all(|required| required) };
        let keys = self.keys.get(place);
        let primary = keys.map(|keys| keys.primary.as_slice()).unwrap_or_default();
        let unique = holds(primary, ledger) || keys.is_some_and(|keys| keys.uniques.iter().any(|key| holds(key, ledger)));
        ledger.work.looked(columns.len().saturating_mul(primary.len()));
        ForeignKey {
            line: foreign.line,
            name: foreign.name.clone(),
            child: self.table_position(place),
            identifying: columns.iter().all(|column| primary.contains(column)),
            columns: self.column_positions(place, &columns),
            parent: parent.table.map(|place| self.table_position(place)),
            parent_name: foreign.parent.written(),
            parent_places: parent.table.map(|place| self.column_positions(place, &parent.places)).unwrap_or_default(),
            parent_columns: parent.columns,
            on_delete: foreign.on_delete,
            on_update: foreign.on_update,
            optional,
            unique,
        }
    }

    fn table_position(&self, place: usize) -> usize {
        self.positions.get(place).map_or(0, |(position, _)| *position)
    }

    fn column_positions(&self, table: usize, places: &[usize]) -> Vec<usize> {
        let Some((_, positions)) = self.positions.get(table) else { return Vec::new() };
        places.iter().filter_map(|place| positions.get(*place).copied()).collect()
    }
}

/// The places of the key's own columns. One that the table does not have is told, and then there are none.
fn child_columns(table: &Table, foreign: &Foreign, ledger: &mut Ledger) -> Option<Vec<usize>> {
    let mut known = true;
    let mut places = Vec::new();
    for name in &foreign.columns {
        ledger.work.looked(2);
        match table.names.find(name) {
            Some(place) => places.push(place),
            None => {
                known = false;
                ledger.tell(foreign.at, ProblemCode::ForeignKeyColumnUnknown, Some(table.name()), name);
            }
        }
    }
    known.then_some(places)
}

fn same(foreign: &Foreign, columns: &[usize], parent: &Parent) -> Same {
    let name = |at: usize| match parent.places.get(at) {
        Some(place) => format!("#{place}"),
        None => parent.columns.get(at).map_or_else(String::new, |name| format!("={name}")),
    };
    let mut pairs: Vec<(usize, String)> = columns.iter().enumerate().map(|(at, column)| (*column, name(at))).collect();
    pairs.sort_unstable();
    (parent.table.ok_or_else(|| foreign.parent.written()), pairs)
}
