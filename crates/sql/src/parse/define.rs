//! What a table gains from the elements of its list and of `ALTER TABLE … ADD`.

use super::column::Definition;
use super::element::{Element, element};
use super::keys::KeyOf;
use super::{Cursor, Reading};
use crate::draft::{Foreign, Key, ParentColumns, Position};
use crate::lex::Kind;
use crate::notes::class;
use crate::path::Name;
use crate::{Column, Error, ProblemCode};

/// Memory of a column beside its texts: its record, and its entries among the names of its table.
const COLUMN_BYTES: usize = 384;
/// Memory of a key beside its texts.
pub(super) const KEY_BYTES: usize = 128;
/// Memory of a foreign key beside its texts, as it is read and as it is told.
const FOREIGN_BYTES: usize = 512;

/// Where an element goes, and what is known of it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Place {
    /// The table's place in the draft.
    pub(super) table: usize,
    /// Where a column goes.
    pub(super) position: Position,
    /// Whether the statement ends in it: a mistake at its end is not told, since the statement's own is.
    pub(super) unfinished: bool,
}

/// Reads the element at `cursor` and gives the table what it says.
pub(super) fn add(reading: &mut Reading<'_>, cursor: Cursor<'_>, place: Place) -> Result<(), Error> {
    let (cursor, broken) = if place.unfinished { without_open_group(cursor) } else { (cursor, false) };
    let at = cursor.start().unwrap_or_default();
    match element(cursor, broken) {
        Err(_) if place.unfinished => {}
        Err(fault) => reading.tell(place.table, &fault),
        Ok(Element::Column(definition)) => add_column(reading, *definition, place)?,
        // A constraint that is not finished says nothing for certain.
        Ok(_) if broken => {}
        Ok(Element::Primary(key)) => add_primary(reading, place.table, key, (at, cursor.text()))?,
        Ok(Element::Unique(key)) => add_unique(reading, place.table, key, at)?,
        Ok(Element::Foreign(foreign)) => add_foreign(reading, place.table, *foreign)?,
        Ok(Element::Required(name)) => {
            reading.ledger.take_names([&name.text])?;
            if let Some(table) = reading.draft.tables.get_mut(place.table) {
                table.required.push((at, name.text));
            }
        }
        Ok(Element::Like) => reading.tell_unlisted(place.table),
        Ok(Element::Passed) => {}
    }
    Ok(())
}

/// The tokens of `cursor` before the outermost parenthesis that is not closed, and whether there is one.
fn without_open_group(cursor: Cursor<'_>) -> (Cursor<'_>, bool) {
    let mut depth = 0_usize;
    let mut opened = 0_usize;
    for (at, token) in cursor.tokens.iter().enumerate() {
        match token.kind {
            Kind::Open => {
                if depth == 0 {
                    opened = at;
                }
                depth = depth.saturating_add(1);
            }
            Kind::Close => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    cursor.looked(cursor.tokens.len());
    if depth == 0 { (cursor, false) } else { (cursor.of(cursor.tokens.get(..opened).unwrap_or_default()), true) }
}

/// Adds the column of `definition`, with the keys it says it is of.
pub(super) fn add_column(reading: &mut Reading<'_>, definition: Definition, place: Place) -> Result<(), Error> {
    let Reading { draft, ledger, limits, .. } = reading;
    let Some(table) = draft.tables.get_mut(place.table) else { return Ok(()) };
    let name = &definition.name;
    ledger.work.looked(2);
    if table.names.defined(name).is_some() {
        ledger.tell(definition.at, ProblemCode::ColumnRepeated, Some(&table.path.name.text), &name.text);
        // Its keys are of the column that is there.
        return definition.foreign.into_iter().try_for_each(|foreign| add_foreign(reading, place.table, foreign));
    }
    if table.columns.len() >= limits.table_columns {
        ledger.tell(definition.at, ProblemCode::TooManyColumns, Some(&table.path.name.text), &name.text);
        return Ok(());
    }
    if reading.columns >= limits.columns {
        return Err(Error::TooManyColumns { limit: limits.columns });
    }
    reading.columns = reading.columns.saturating_add(1);
    let text = |text: &Option<String>| text.as_ref().map_or(0, String::len);
    let texts = [text(&definition.data_type), text(&definition.default), text(&definition.comment)]
        .into_iter()
        .fold(name.text.len().saturating_mul(3), usize::saturating_add);
    ledger.take(COLUMN_BYTES.saturating_add(texts), &[])?;
    table.names.add(&name.text, name.quoted, table.columns.len());
    table.order.add(place.position);
    table.columns.push(Column {
        name: name.text.clone(),
        data_type: definition.data_type.clone().unwrap_or_default(),
        required: definition.required.unwrap_or_default(),
        default: definition.default.clone(),
        comment: definition.comment.clone(),
    });
    add_rest(reading, definition, place.table)
}

/// Gives the table the keys that `definition` says its column is of, and tells what is wrong with it.
pub(super) fn add_rest(reading: &mut Reading<'_>, definition: Definition, table: usize) -> Result<(), Error> {
    let name = definition.name.text;
    tell_cuts(reading, table, &name, definition.cuts);
    for fault in &definition.faults {
        reading.tell(table, fault);
    }
    if let Some((start, end)) = definition.primary {
        let written = reading.source.between(start, end);
        add_primary(reading, table, KeyOf::Columns(vec![name.clone()]), (start, written))?;
    }
    if let Some(at) = definition.unique {
        add_unique(reading, table, KeyOf::Columns(vec![name]), at)?;
    }
    definition.foreign.into_iter().try_for_each(|foreign| add_foreign(reading, table, foreign))
}

/// Tells that `count` texts of the column called `column` were cut.
pub(super) fn tell_cuts(reading: &mut Reading<'_>, table: usize, column: &str, count: usize) {
    if count > 0 {
        let case = format!("{}.{column}", reading.table_name(table));
        (0..count).for_each(|_| reading.ledger.notes.add(class::TEXT_CUT, &case));
    }
}

/// Gives the table its primary key, which stands at byte `at` as `written`. The first one stays.
fn add_primary(reading: &mut Reading<'_>, place: usize, key: KeyOf, (at, written): (usize, &str)) -> Result<(), Error> {
    let Some(columns) = columns_of(reading, place, key, at)? else { return Ok(()) };
    let Some(table) = reading.draft.tables.get_mut(place) else { return Ok(()) };
    if table.primary.is_some() {
        reading.ledger.tell(at, ProblemCode::SecondPrimaryKey, Some(&table.path.name.text), written);
    } else {
        table.primary = Some(Key { at, columns });
    }
    Ok(())
}

/// Gives the table a key set. One of an index is there already.
fn add_unique(reading: &mut Reading<'_>, place: usize, key: KeyOf, at: usize) -> Result<(), Error> {
    let made = matches!(key, KeyOf::Index(_));
    let Some(columns) = columns_of(reading, place, key, at)? else { return Ok(()) };
    if !made {
        add_key(reading, place, Key { at, columns }, None);
    }
    Ok(())
}

/// Adds `key`, of the unique index called `index` when it has one, unless the table has as many as are read.
pub(super) fn add_key(reading: &mut Reading<'_>, place: usize, key: Key, index: Option<Name>) {
    let Some(table) = reading.draft.tables.get_mut(place) else { return };
    if table.uniques.len() >= reading.limits.table_keys {
        reading.ledger.tell(key.at, ProblemCode::TooManyKeys, Some(&table.path.name.text), "");
        return;
    }
    table.indexes.extend(index.map(|name| (name, table.uniques.len())));
    table.uniques.push(key);
}

/// The names of the columns that `key` is of, their memory taken. `None` when it makes no key.
fn columns_of(reading: &mut Reading<'_>, place: usize, key: KeyOf, at: usize) -> Result<Option<Vec<String>>, Error> {
    let columns = match key {
        KeyOf::Columns(columns) => columns,
        KeyOf::Expression => return Ok(None),
        KeyOf::Index(name) => {
            let Some(table) = reading.draft.tables.get(place) else { return Ok(None) };
            reading.ledger.work.looked(table.indexes.len());
            let Some(index) = table.index(&name.text) else {
                reading.ledger.tell(at, ProblemCode::IndexUnknown, Some(table.name()), &name.text);
                return Ok(None);
            };
            index.columns.clone()
        }
    };
    reading.ledger.take(KEY_BYTES, &[])?;
    reading.ledger.take_names(&columns)?;
    Ok(Some(columns))
}

/// Gives the table a foreign key.
fn add_foreign(reading: &mut Reading<'_>, place: usize, foreign: Foreign) -> Result<(), Error> {
    let limits = reading.limits;
    let Some(table) = reading.draft.tables.get(place) else { return Ok(()) };
    if table.foreign.len() >= limits.table_foreign_keys || reading.foreign_keys >= limits.foreign_keys {
        reading.ledger.tell(foreign.at, ProblemCode::TooManyForeignKeys, Some(table.name()), "");
        return Ok(());
    }
    reading.foreign_keys = reading.foreign_keys.saturating_add(1);
    // Its name and its parent's are copied when the parent is looked for.
    let texts = foreign.name.as_ref().map_or(0, String::len).saturating_add(foreign.parent.len()).saturating_mul(2);
    reading.ledger.take(FOREIGN_BYTES.saturating_add(texts), &[])?;
    reading.ledger.take_names(&foreign.columns)?;
    if let ParentColumns::Named(names) = &foreign.parent_columns {
        reading.ledger.take_names(names)?;
    }
    if let Some(table) = reading.draft.tables.get_mut(place) {
        table.foreign.push(foreign);
    }
    Ok(())
}
