//! What a foreign key refers to, and what it does when that goes or changes.

use super::keys::{self, KeyOf};
use super::{Cursor, Fault, naming};
use crate::draft::{Foreign, ParentColumns};
use crate::lex::Kind;
use crate::{Action, ProblemCode};

/// Reads what stands after `REFERENCES`, and goes past it: the parent, its columns, and the clauses that follow in any order. Another clause of a column ends them.
///
/// # Errors
/// The parent has no name. `start` is where the key starts.
pub(crate) fn references(cursor: &mut Cursor<'_>, start: usize) -> Result<Foreign, Fault> {
    let parent = naming::path(cursor, ProblemCode::ElementNotRead, start)?;
    let mut foreign = Foreign {
        at: start,
        line: 0,
        name: None,
        columns: Vec::new(),
        parent,
        parent_columns: ParentColumns::PrimaryKey,
        on_delete: None,
        on_update: None,
        match_full: false,
    };
    if cursor.kind(0) == Some(Kind::Open) {
        foreign.parent_columns = match keys::columns(cursor, start) {
            Ok(KeyOf::Columns(names)) => ParentColumns::Named(names),
            _ => ParentColumns::Unknown,
        };
    }
    clauses(cursor, &mut foreign);
    Ok(foreign)
}

/// Reads the clauses of a foreign key at `cursor`, and goes past them.
pub(crate) fn clauses(cursor: &mut Cursor<'_>, foreign: &mut Foreign) {
    loop {
        if cursor.take(&["ON", "DELETE"]) {
            foreign.on_delete = action(cursor).or(foreign.on_delete);
        } else if cursor.take(&["ON", "UPDATE"]) {
            foreign.on_update = action(cursor).or(foreign.on_update);
        } else if cursor.take(&["MATCH"]) {
            foreign.match_full |= cursor.is(0, "FULL");
            cursor.skip(1);
        } else if cursor.is(0, "NOT") && cursor.is_any(1, &["DEFERRABLE", "VALID", "ENFORCED", "FOR", "TRUSTED"]) {
            cursor.skip(2);
            cursor.take(&["REPLICATION"]);
        } else if cursor.take(&["INITIALLY"]) {
            cursor.skip(1);
        } else if !cursor.take(&["DEFERRABLE"]) {
            return;
        }
    }
}

/// Goes past the action at this place. The columns it may name in parentheses say nothing that is drawn.
fn action(cursor: &mut Cursor<'_>) -> Option<Action> {
    const ACTIONS: [(&[&str], Action); 5] = [
        (&["CASCADE"], Action::Cascade),
        (&["RESTRICT"], Action::Restrict),
        (&["SET", "NULL"], Action::SetNull),
        (&["SET", "DEFAULT"], Action::SetDefault),
        (&["NO", "ACTION"], Action::NoAction),
    ];
    let (_, action) = ACTIONS.iter().find(|(words, _)| cursor.take(words))?;
    if cursor.kind(0) == Some(Kind::Open) {
        cursor.skip_group();
    }
    Some(*action)
}
