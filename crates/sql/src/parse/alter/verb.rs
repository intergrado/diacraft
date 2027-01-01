//! What a clause of `ALTER TABLE` does, as its first words say.

use super::super::{Cursor, naming};
use crate::lex::Kind;

/// What `DROP`, `RENAME` and `MODIFY` may be about that is not drawn.
const NOT_DRAWN: [&str; 16] = [
    "INDEX",
    "KEY",
    "CHECK",
    "PARTITION",
    "SUBPARTITION",
    "PERIOD",
    "SYSTEM",
    "SUPPLEMENTAL",
    "UNUSED",
    "STATISTICS",
    "ROWID",
    "PROJECTION",
    "LOB",
    "NESTED",
    "CLUSTERING",
    "TABLESPACE",
];

/// Words that start a clause of their own after an `ADD`, each with those that must follow for it to be no column of that name.
const OTHER_CLAUSES: [(&str, &[&str]); 20] = [
    ("OWNER", &["TO"]),
    ("ENABLE", &["KEYS", "TRIGGER", "ROW", "RULE", "REPLICA", "ALWAYS", "CONSTRAINT", "VALIDATE", "NOVALIDATE"]),
    ("DISABLE", &["KEYS", "TRIGGER", "ROW", "RULE", "CONSTRAINT", "VALIDATE", "NOVALIDATE"]),
    ("CHECK", &["CONSTRAINT"]),
    ("NOCHECK", &["CONSTRAINT"]),
    ("CONVERT", &["TO"]),
    ("ORDER", &["BY"]),
    ("VALIDATE", &["CONSTRAINT"]),
    ("CLUSTER", &["ON"]),
    ("NO", &["INHERIT", "FORCE"]),
    ("DETACH", &["PARTITION"]),
    ("REPLICA", &["IDENTITY"]),
    ("FORCE", &["ROW"]),
    ("CHARACTER", &["SET"]),
    ("DISCARD", &["TABLESPACE", "PARTITION"]),
    ("IMPORT", &["TABLESPACE", "PARTITION"]),
    ("SWITCH", &["TO", "PARTITION"]),
    ("REBUILD", &["PARTITION", "WITH"]),
    ("TRUNCATE", &["PARTITION"]),
    ("DEFAULT", &["CHARSET", "CHARACTER", "COLLATE"]),
];

/// What a clause does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verb {
    Add,
    /// No verb: one more element of the `ADD` before it.
    Element,
    /// `ALTER COLUMN`
    Alter,
    Modify,
    /// It would change the drawing and is not read.
    NotFollowed,
    /// It says nothing that is drawn.
    Other,
}

/// What `clause` does. `adding` when the one before it added something, which another may follow with no verb.
pub(super) fn verb(clause: &Cursor<'_>, adding: bool) -> Verb {
    if clause.is(0, "ADD") {
        let partition = clause.is_any(1, &["PARTITION", "SUBPARTITION"])
            && (clause.kind(2) == Some(Kind::Open) || clause.is_any(2, &["IF", "PARTITIONS"]) || clause.is(3, "VALUES"));
        return if partition { Verb::Other } else { Verb::Add };
    }
    if clause.is(0, "ALTER") {
        let about_a_column =
            clause.is(1, "COLUMN") || (naming::is_name(clause, 1) && !clause.is_any(1, &["INDEX", "CONSTRAINT", "CHECK", "PARTITION", "KEY"]));
        return if about_a_column { Verb::Alter } else { Verb::Other };
    }
    if clause.is(0, "MODIFY") {
        let about_more = clause.is_any(1, &NOT_DRAWN) || clause.is_any(1, &["CONSTRAINT", "DEFAULT", "PRIMARY", "UNIQUE", "VARRAY", "OPAQUE"]);
        return if about_more { Verb::Other } else { Verb::Modify };
    }
    if clause.is_any(0, &["DROP", "RENAME"]) {
        return if clause.is_any(1, &NOT_DRAWN) || clause.kind(1).is_none() { Verb::Other } else { Verb::NotFollowed };
    }
    if clause.is(0, "CHANGE") || clause.are(&["SET", "SCHEMA"]) || clause.are(&["ATTACH", "PARTITION"]) || (clause.is(0, "INHERIT") && !adding) {
        return Verb::NotFollowed;
    }
    let other = clause.is(0, "SET") || clause.kind(1) == Some(Kind::Equals) || (clause.is(0, "COMMENT") && clause.is_string(1));
    if !adding || other || OTHER_CLAUSES.iter().any(|(word, next)| clause.is(0, word) && clause.is_any(1, next)) {
        return Verb::Other;
    }
    Verb::Element
}
