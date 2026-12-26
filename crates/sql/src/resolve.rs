//! What the names of the keys refer to, once the whole script is read.

mod relation;

use std::collections::HashSet;

use crate::draft::{Draft, Key, Table as Draftee};
use crate::ledger::Ledger;
use crate::{Column, Error, ForeignKey, ProblemCode, Table};
use relation::Relations;

/// The keys of a table as places of its columns, in the order they were made.
#[derive(Debug, Default)]
pub(crate) struct Keys {
    primary: Vec<usize>,
    uniques: Vec<Vec<usize>>,
}

/// The tables and the foreign keys that `draft` comes to. What a key names and its table does not have is told in `ledger`.
pub(crate) fn resolve(mut draft: Draft, ledger: &mut Ledger) -> Result<(Vec<Table>, Vec<ForeignKey>), Error> {
    let mut keys = Vec::new();
    keys.try_reserve_exact(draft.tables.len()).map_err(|_| Error::OutOfMemory)?;
    for table in &mut draft.tables {
        keys.push(keys_of(table, ledger));
    }
    let foreign_keys = Relations::new(&draft, &keys).resolve(ledger)?;
    let tables = draft.tables.into_iter().zip(keys).filter(|(table, _)| !table.dropped).map(|(table, keys)| finished(table, keys)).collect();
    Ok((tables, foreign_keys))
}

/// Finds the columns of the keys of `table`, and makes those required that a key or a constraint says are.
fn keys_of(table: &mut Draftee, ledger: &mut Ledger) -> Keys {
    let primary = table.primary.take().map(|key| places(table, &key, ProblemCode::PrimaryKeyColumnUnknown, ledger)).unwrap_or_default();
    let uniques = std::mem::take(&mut table.uniques);
    let uniques = uniques.iter().map(|key| places(table, key, ProblemCode::UniqueColumnUnknown, ledger)).filter(|key| !key.is_empty()).collect();
    for (at, name) in std::mem::take(&mut table.required) {
        ledger.work.looked(2);
        match table.column_mut(&name) {
            Some(column) => column.required = true,
            None => ledger.tell(at, ProblemCode::ColumnUnknown, Some(table.name()), &name),
        }
    }
    for place in &primary {
        if let Some(column) = table.columns.get_mut(*place) {
            column.required = true;
        }
    }
    Keys { primary, uniques }
}

/// The places of the columns of `key`, each once. One that the table does not have is told, and the key keeps its others.
fn places(table: &Draftee, key: &Key, unknown: ProblemCode, ledger: &mut Ledger) -> Vec<usize> {
    let mut seen = HashSet::new();
    let mut places = Vec::new();
    for name in &key.columns {
        ledger.work.looked(2);
        match table.names.find(name) {
            Some(place) if seen.insert(place) => places.push(place),
            Some(_) => {}
            None => ledger.tell(key.at, unknown, Some(table.name()), name),
        }
    }
    places
}

/// The table with its columns in order, and its keys as places among those.
fn finished(mut table: Draftee, keys: Keys) -> Table {
    let positions = positions(&table);
    let ordered = |key: Vec<usize>| key.into_iter().filter_map(|place| positions.get(place).copied()).collect::<Vec<usize>>();
    let mut columns: Vec<Option<Column>> = std::mem::take(&mut table.columns).into_iter().map(Some).collect();
    let part = |name: Option<crate::path::Name>| name.map(|name| name.text);
    Table {
        line: table.line,
        database: part(table.path.database),
        schema: part(table.path.schema),
        name: table.path.name.text,
        columns: table.order.places().filter_map(|place| columns.get_mut(place)?.take()).collect(),
        primary_key: ordered(keys.primary),
        unique_keys: keys.uniques.into_iter().map(ordered).collect(),
        comment: table.comment,
    }
}

/// Where each column of `table` stands in its order, by the place it was made at.
fn positions(table: &Draftee) -> Vec<usize> {
    let mut positions = vec![0; table.columns.len()];
    for (position, place) in table.order.places().enumerate() {
        if let Some(slot) = positions.get_mut(place) {
            *slot = position;
        }
    }
    positions
}
