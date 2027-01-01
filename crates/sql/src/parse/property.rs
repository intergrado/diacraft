//! `sp_addextendedproperty`, which gives a table or a column of SQL Server its comment.

use super::{Cursor, Reading, comment};
use crate::Error;
use crate::clean;
use crate::lex::{Kind, Token};
use crate::path::Path;
use crate::split::is_property;

/// The parameters of the procedure, in their order.
const PARAMETERS: [&str; 8] = ["name", "value", "level0type", "level0name", "level1type", "level1name", "level2type", "level2name"];

/// Reads the comment that a call of the procedure gives a table or a column. Another property, and one of another object, is passed over.
pub(super) fn property(reading: &mut Reading<'_>, mut cursor: Cursor<'_>) -> Result<(), Error> {
    while cursor.token(0).is_some_and(|token| !is_property(&cursor.source, token)) {
        cursor.skip(1);
    }
    let [name, value, schema_type, schema, table_type, table, column_type, column] = arguments(cursor.after(1));
    let is = |token: Option<&Token>, word: &str| {
        token.is_some_and(|token| cursor.source.characters(token).map(|c| c.to_ascii_lowercase()).eq(word.chars()))
    };
    let of_table = is(name, "ms_description") && (is(schema_type, "schema") || is(schema_type, "user")) && is(table_type, "table");
    let (Some(value), Some(schema), Some(table)) = (value.filter(|value| value.kind.is_string()), schema, table) else { return Ok(()) };
    if !of_table || (column_type.is_some() && !(is(column_type, "column") && column.is_some())) {
        return Ok(());
    }
    let (text, cut) = clean::comment(cursor.source.characters(value), cursor.limits.comment_bytes);
    let path = Path { database: None, schema: Some(cursor.name_of(schema)), name: cursor.name_of(table) };
    let column = column.filter(|_| column_type.is_some()).map(|column| cursor.name_of(column).text);
    comment::set(reading, path, column.as_deref(), text, cut)
}

/// The value of each parameter at `cursor`, given by its place or by its name. `None` for one that is left out, `NULL` or no single value.
fn arguments<'t>(cursor: Cursor<'t>) -> [Option<&'t Token>; 8] {
    let mut values = [None; 8];
    for (at, part) in cursor.parts().enumerate().take(PARAMETERS.len()) {
        let argument = part.cursor;
        let named = argument.token(0).filter(|token| token.kind == Kind::Word && argument.kind(1) == Some(Kind::Equals));
        let name = named.and_then(|token| argument.source.raw(token).strip_prefix('@'));
        let place = name.map_or(Some(at), |name| PARAMETERS.iter().position(|parameter| parameter.eq_ignore_ascii_case(name)));
        let value = argument.after(if named.is_some() { 2 } else { 0 });
        let [token] = value.tokens else { continue };
        if value.is_any(0, &["NULL", "DEFAULT"]) {
            continue;
        }
        if let Some(slot) = place.and_then(|place| values.get_mut(place)) {
            *slot = Some(token);
        }
    }
    values
}
