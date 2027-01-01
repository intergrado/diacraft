//! The first words of a statement, which say what it is.

use super::What;
use crate::Dialect;
use crate::lex::{Kind, Token};
use crate::source::Source;

/// Most tokens before what a statement is must be known.
const HEAD_TOKENS: usize = 64;

/// The words that may stand between `CREATE` and what makes a routine.
const BEFORE_A_ROUTINE: [&str; 9] = ["OR", "REPLACE", "ALTER", "EDITIONABLE", "NONEDITIONABLE", "CONSTRAINT", "TEMP", "TEMPORARY", "AGGREGATE"];

/// What `CREATE` makes that is none of the objects read, and may be about a table all the same: `CREATE PUBLICATION p FOR TABLE t`.
const OTHER_OBJECTS: [&str; 28] = [
    "ACCESS",
    "CAST",
    "COLLATION",
    "CONVERSION",
    "DATABASE",
    "DIRECTORY",
    "DOMAIN",
    "EXTENSION",
    "GROUP",
    "LANGUAGE",
    "LINK",
    "LOGIN",
    "OPERATOR",
    "POLICY",
    "PROFILE",
    "PUBLICATION",
    "ROLE",
    "RULE",
    "SCHEMA",
    "SEQUENCE",
    "SERVER",
    "STATISTICS",
    "SUBSCRIPTION",
    "SYNONYM",
    "TABLESPACE",
    "TEXT",
    "TRANSFORM",
    "USER",
];

/// The first words that need more to say what a statement is, and what is read after each.
const OPENINGS: [(&str, Stage); 6] = [
    ("CREATE", Stage::Create),
    ("ALTER", Stage::Alter),
    ("DROP", Stage::Drop),
    ("COMMENT", Stage::Comment),
    ("EXEC", Stage::Call),
    ("EXECUTE", Stage::Call),
];

/// The first words that say what a statement is.
const WHOLE: [(&str, What); 4] = [("INSERT", What::Insert), ("REPLACE", What::Insert), ("COPY", What::Copy), ("USE", What::Use)];

/// Reads the first words of a statement until they say what it is.
#[derive(Debug)]
pub(super) struct Head {
    stage: Stage,
    seen: usize,
    unique: bool,
    /// Whether only the words of [`BEFORE_A_ROUTINE`] and a `DEFINER` stood after `CREATE`.
    routine: bool,
}

/// What came before.
#[derive(Clone, Copy, Debug)]
enum Stage {
    Start,
    Create,
    /// After `=`, and where the value that follows ends, once it began. Its parts touch: `` `root`@`localhost` ``.
    Value(Option<usize>),
    /// After `CREATE TYPE`.
    Type,
    Alter,
    Drop,
    Comment,
    CommentOn,
    /// After `EXEC`, before a part of the name.
    Call,
    /// After a part of that name.
    Called,
}

impl Head {
    pub(super) fn new() -> Head {
        Head { stage: Stage::Start, seen: 0, unique: false, routine: true }
    }

    /// What the statement is, once `token` says it.
    pub(super) fn next(&mut self, source: &Source<'_>, token: &Token) -> Option<What> {
        self.seen = self.seen.saturating_add(1);
        if self.seen > HEAD_TOKENS {
            return Some(What::Other);
        }
        let is = |word: &str| source.is(token, word);
        let (stage, what) = match self.stage {
            Stage::Start => return self.start(source, token),
            Stage::Create => return self.create(source, token),
            Stage::Value(end) if end.is_none_or(|end| end == token.start) => (Stage::Value(Some(token.end)), None),
            Stage::Value(_) => return self.create(source, token),
            Stage::Type => (Stage::Type, Some(if is("BODY") && self.routine { What::Routine } else { What::Other })),
            Stage::Alter if is("TABLE") => (Stage::Alter, Some(What::Alter)),
            Stage::Alter if is("ONLINE") || is("IGNORE") || is("FOREIGN") => (Stage::Alter, None),
            Stage::Drop if is("TABLE") => (Stage::Drop, Some(What::DropTable)),
            Stage::Comment if is("ON") => (Stage::CommentOn, None),
            Stage::CommentOn if is("TABLE") || is("COLUMN") => (Stage::CommentOn, Some(What::Comment)),
            Stage::Call if token.kind.is_name() && is_property(source, token) => (Stage::Call, Some(What::Property)),
            Stage::Call if token.kind.is_name() => (Stage::Called, None),
            Stage::Called if token.kind == Kind::Period => (Stage::Call, None),
            _ => (Stage::Start, Some(What::Other)),
        };
        self.stage = stage;
        what
    }

    fn start(&mut self, source: &Source<'_>, token: &Token) -> Option<What> {
        let is = |word: &str| source.is(token, word);
        if let Some((_, stage)) = OPENINGS.iter().find(|(word, _)| is(word)) {
            self.stage = *stage;
            return None;
        }
        let block = source.dialect == Dialect::Oracle && (is("DECLARE") || is("BEGIN"));
        let whole = WHOLE.iter().find(|(word, _)| is(word)).map_or(What::Other, |(_, what)| *what);
        Some(if block { What::Routine } else { whole })
    }

    /// Reads a token after `CREATE`.
    fn create(&mut self, source: &Source<'_>, token: &Token) -> Option<What> {
        self.stage = Stage::Create;
        if token.kind == Kind::Equals {
            self.stage = Stage::Value(None);
            return None;
        }
        if token.kind != Kind::Word {
            return Some(What::Other);
        }
        let is = |word: &str| source.is(token, word);
        if is("TABLE") {
            return Some(What::Table);
        }
        if is("VIEW") {
            return Some(What::View);
        }
        if is("INDEX") {
            return Some(if self.unique { What::UniqueIndex } else { What::Index });
        }
        if ["FUNCTION", "PROCEDURE", "PROC", "TRIGGER", "PACKAGE", "EVENT"].into_iter().any(is) {
            return Some(if self.routine { What::Routine } else { What::Other });
        }
        if is("TYPE") {
            self.stage = Stage::Type;
            return None;
        }
        if OTHER_OBJECTS.into_iter().any(is) {
            return Some(What::Other);
        }
        self.unique |= is("UNIQUE");
        self.routine &= is("DEFINER") || BEFORE_A_ROUTINE.into_iter().any(is);
        None
    }
}

/// Whether `token` is the procedure that sets a property of a table.
pub(crate) fn is_property(source: &Source<'_>, token: &Token) -> bool {
    source.characters(token).map(|c| c.to_ascii_lowercase()).eq("sp_addextendedproperty".chars())
}
