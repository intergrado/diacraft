//! What the statements say of the tables.
//!
//! Each statement is read from its tokens alone and takes effect in the order of the script. What a key names is found once the whole script is read (`resolve.rs`).

mod alter;
mod column;
mod comment;
mod create;
mod cursor;
mod define;
mod element;
mod fault;
mod index;
mod keys;
mod naming;
mod parts;
mod property;
mod references;

use cursor::Cursor;
use fault::Fault;
use parts::Parts;

use std::cell::Cell;
use std::collections::HashSet;

use crate::draft::{Draft, Table};
use crate::ledger::Ledger;
use crate::lex::{Kind, Token};
use crate::notes::class;
use crate::path::{Name, Path};
use crate::source::Source;
use crate::split::{Ending, Statement, What};
use crate::{Dialect, Error, Limits, ProblemCode};

/// Memory of a name that is kept to be known again, beside its text.
const KNOWN_BYTES: usize = 64;

/// A script while it is read: what its statements said up to here.
pub(crate) struct Reading<'a> {
    pub(crate) source: Source<'a>,
    pub(crate) limits: &'a Limits,
    pub(crate) ledger: &'a mut Ledger,
    pub(crate) draft: Draft,
    /// The tables, columns and foreign keys made, those that were dropped included.
    made: usize,
    columns: usize,
    foreign_keys: usize,
    /// What the last `USE` names.
    used: Option<Name>,
    /// The views, by schema and name.
    views: HashSet<String>,
    /// The names of the tables and views that are told and not drawn: a change to one is no mistake.
    passed: HashSet<String>,
}

impl<'a> Reading<'a> {
    pub(crate) fn new(source: Source<'a>, limits: &'a Limits, ledger: &'a mut Ledger) -> Reading<'a> {
        Reading {
            source,
            limits,
            ledger,
            draft: Draft::default(),
            made: 0,
            columns: 0,
            foreign_keys: 0,
            used: None,
            views: HashSet::new(),
            passed: HashSet::new(),
        }
    }

    /// Reads `statement`, whose tokens are `tokens`.
    pub(crate) fn statement(&mut self, statement: &Statement, tokens: &[Token]) -> Result<(), Error> {
        let looks = Cell::new(0);
        let cursor = Cursor::new(self.source, self.limits, tokens, &looks);
        let read = match statement.what {
            What::Table => create::create(self, statement, cursor),
            What::Alter => alter::alter(self, statement, cursor),
            What::UniqueIndex => index::index(self, statement, cursor),
            What::Comment => comment::comment(self, cursor),
            What::Property => property::property(self, cursor),
            What::DropTable => {
                self.drop_tables(cursor.after(2));
                Ok(())
            }
            What::Use => {
                self.use_database(cursor.after(1));
                Ok(())
            }
            What::View => self.view(cursor),
            _ => Ok(()),
        };
        self.ledger.work.looked(looks.get());
        if statement.what != What::Table {
            self.tell_ending(statement, None);
        }
        read
    }

    /// Tells that `statement`, about `table`, did not end as it should.
    fn tell_ending(&mut self, statement: &Statement, table: Option<&str>) {
        let at = statement.first.start;
        match statement.ending {
            Ending::Interrupted => self.ledger.tell(at, ProblemCode::ParenthesisNotClosed, table, self.source.line_from(at)),
            Ending::TooLong => self.ledger.tell(at, ProblemCode::StatementTooLong, table, ""),
            Ending::Whole | Ending::Broken => {}
        }
    }

    /// Tells a mistake in a part of the table at `table`.
    fn tell(&mut self, table: usize, fault: &Fault) {
        let name = self.draft.tables.get(table).map(Table::name);
        self.ledger.tell(fault.start, fault.code, name, self.source.between(fault.start, fault.end));
    }

    /// Tells, once, that the table at `table` has columns the script does not list.
    fn tell_unlisted(&mut self, table: usize) {
        let Some(table) = self.draft.tables.get_mut(table) else { return };
        if !std::mem::replace(&mut table.unlisted, true) {
            self.ledger.notes.add(class::COLUMNS_UNKNOWN, table.name());
        }
    }

    fn table_name(&self, table: usize) -> String {
        self.draft.tables.get(table).map_or_else(String::new, |table| table.name().to_owned())
    }

    /// Gives the table at `table` the comment `text`. An empty one takes away the one it has.
    fn set_table_comment(&mut self, table: usize, text: String, cut: bool) -> Result<(), Error> {
        let Some(table) = self.draft.tables.get_mut(table) else { return Ok(()) };
        if cut {
            self.ledger.notes.add(class::TEXT_CUT, table.name());
        }
        self.ledger.take(0, &[&text])?;
        table.comment = Some(text).filter(|text| !text.is_empty());
        Ok(())
    }

    /// `path` with the part that the last `USE` gives it.
    fn located(&self, mut path: Path) -> Path {
        let part = if self.source.dialect == Dialect::MySql { &mut path.schema } else { &mut path.database };
        if part.is_none() {
            part.clone_from(&self.used);
        }
        path
    }

    /// The table that `path` names.
    fn find(&mut self, path: &Path) -> Option<usize> {
        self.ledger.work.looked(3);
        self.draft.find(path)
    }

    /// Keeps `name` as one that is told and not drawn.
    fn pass_name(&mut self, name: &str) -> Result<(), Error> {
        let name = name.to_lowercase();
        self.ledger.take(KNOWN_BYTES, &[&name])?;
        self.passed.insert(name);
        Ok(())
    }

    /// Tells that `statement` changes a table the script has not made. One that is told already is no mistake.
    fn tell_unknown(&mut self, statement: &Statement, path: &Path) {
        if !self.passed.contains(&path.name.text.to_lowercase()) {
            self.ledger.tell_unknown_table(statement.first.start, statement.first.line, &path.written());
        }
    }

    /// Takes away the tables named at `cursor`.
    fn drop_tables(&mut self, mut cursor: Cursor<'_>) {
        cursor.take(&["IF", "EXISTS"]);
        while let Ok(path) = naming::path(&mut cursor, ProblemCode::NoTableName, 0) {
            let path = self.located(path);
            if let Some(table) = self.find(&path) {
                self.draft.forget(table);
            }
            if cursor.kind(0) != Some(Kind::Comma) {
                return;
            }
            cursor.skip(1);
        }
    }

    /// Keeps the name at `cursor`, when it stands alone, as the part that later names leave out.
    fn use_database(&mut self, cursor: Cursor<'_>) {
        if let ([token], true) = (cursor.tokens, naming::is_name(&cursor, 0)) {
            self.used = Some(cursor.name_of(token)).filter(|name| !name.text.is_empty());
        }
    }

    /// Tells a view, once for each name.
    fn view(&mut self, mut cursor: Cursor<'_>) -> Result<(), Error> {
        while !cursor.is_empty() && !cursor.take(&["VIEW"]) {
            cursor.skip(1);
        }
        cursor.take(&["IF", "NOT", "EXISTS"]);
        let Ok(path) = naming::path(&mut cursor, ProblemCode::NoTableName, 0) else { return Ok(()) };
        let whole = format!("{}\0{}", path.schema().unwrap_or_default(), path.name.text);
        self.ledger.take(KNOWN_BYTES, &[&whole])?;
        if self.views.insert(whole) {
            self.ledger.notes.add(class::VIEWS_PASSED, &path.name.text);
        }
        self.pass_name(&path.name.text)
    }
}
