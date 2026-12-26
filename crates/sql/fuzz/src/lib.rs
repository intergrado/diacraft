//! The law of the SQL reader for any bytes, and the scripts the fuzzer's bytes stand for. The crate's tests include this file (`integration-tests/crates/sql/it/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]

pub mod scripts;

use diacraft_sql::{CASES_KEPT, Dialect, Encoding, Error, ForeignKey, Limits, ReadOptions, Schema, Table, Work, read_counted};

/// The limits of the runs: small, so that a short script passes each of them.
const SMALL: Limits = Limits {
    file_bytes: 1 << 20,
    tables: 12,
    table_columns: 9,
    columns: 40,
    foreign_keys: 10,
    table_foreign_keys: 4,
    table_keys: 3,
    key_columns: 3,
    name_chars: 12,
    text_chars: 16,
    comment_bytes: 20,
    statement_tokens: 160,
    problems: 6,
    memory: 8 << 20,
};

/// The words a byte below their number stands for: the language's own, its quotes and comments, and the commands of the dumps.
const WORDS: [&str; 128] = [
    "CREATE ",
    "TABLE ",
    "ALTER ",
    "ADD ",
    "DROP ",
    "COLUMN ",
    "CONSTRAINT ",
    "PRIMARY KEY ",
    "UNIQUE ",
    "FOREIGN KEY ",
    "REFERENCES ",
    "INDEX ",
    "KEY ",
    "CHECK ",
    "NOT ",
    "NULL ",
    "DEFAULT ",
    "ON DELETE ",
    "ON UPDATE ",
    "CASCADE ",
    "SET ",
    "MATCH FULL ",
    "IF ",
    "EXISTS ",
    "OR REPLACE ",
    "TEMP ",
    "GLOBAL ",
    "VIRTUAL ",
    "LIKE ",
    "INHERITS ",
    "PARTITION OF ",
    "OF ",
    "AS ",
    "SELECT ",
    "VIEW ",
    "FUNCTION ",
    "TRIGGER ",
    "BEGIN ",
    "END ",
    "CASE ",
    "LOOP ",
    "COMMENT ",
    "IS ",
    "USE ",
    "MODIFY ",
    "TYPE ",
    "FIRST ",
    "AFTER ",
    "RENAME ",
    "USING ",
    "WHERE ",
    "FOR ",
    "WITH ",
    "GENERATED ",
    "ALWAYS ",
    "IDENTITY ",
    "COLLATE ",
    "DEFINER = ",
    "EXEC ",
    "sp_addextendedproperty ",
    "'MS_Description', ",
    "'SCHEMA', ",
    "'TABLE', ",
    "'COLUMN', ",
    "@name = ",
    "COPY ",
    "FROM stdin",
    "\n\\.\n",
    "\nGO\n",
    "\n/\n",
    "\nDELIMITER ;;\n",
    "\nDELIMITER ;\n",
    "\n\\x\n",
    "\n.x\n",
    "PRAGMA ",
    "INSERT INTO ",
    "(",
    ")",
    ",",
    ";",
    ".",
    "=",
    "::",
    "[",
    "]",
    "[]",
    "'",
    "\"",
    "`",
    "''",
    "\\",
    "$$",
    "$a$",
    "$",
    "/*",
    "*/",
    "/*!50000 ",
    "/*M! ",
    "--",
    "-- x\n",
    "#",
    "\n",
    "\r",
    " ",
    "E'",
    "N'",
    "q'[",
    "]'",
    "U&\"",
    "_utf8'",
    "1",
    "20 ",
    "a",
    "b ",
    "A ",
    "\"a\" ",
    "t ",
    "u ",
    "s.",
    "a int ",
    "b text ",
    "(a) ",
    "(a, b) ",
    "CREATE TABLE t (",
    "CREATE TABLE u (a int, b int, ",
    "ALTER TABLE t ",
    "\u{e9}",
    "\u{202e}",
];

/// The text the fuzzer's bytes stand for: a word for a byte below their number, else the byte.
fn spelled(data: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    for byte in data.iter().take(4_096) {
        match WORDS.get(usize::from(*byte)) {
            Some(word) => text.extend_from_slice(word.as_bytes()),
            None => text.push(*byte),
        }
    }
    text
}

/// Reads the scripts `data` stands for: the bytes themselves, their words, and one of the specification's scripts with their words put in at a place the first two bytes pick.
pub fn exercise(data: &[u8]) {
    check_all(data);
    let Some(([pick, place], rest)) = data.split_first_chunk::<2>() else { return };
    let words = spelled(rest);
    check_all(&words);
    let Some(script) = scripts::ALL.get(usize::from(*pick) % scripts::ALL.len()) else { return };
    let (before, after) = script.as_bytes().split_at(script.len() * usize::from(*place) / 256);
    check_all(&[before, &words, after].concat());
}

/// Holds the law for `bytes` in each dialect, with the dialect told, and in a chosen encoding.
pub fn check_all(bytes: &[u8]) {
    check(bytes, None, None);
    for dialect in Dialect::ALL {
        check(bytes, Some(dialect), None);
    }
    check(bytes, None, Some(Encoding::Utf8));
    check(bytes, None, Some(Encoding::Utf16));
}

/// What holds for every script: it is read the same twice, in steps bounded by its size, into tables inside the limits or a refusal in words.
fn check(bytes: &[u8], dialect: Option<Dialect>, encoding: Option<Encoding>) {
    let options = ReadOptions { dialect, encoding, stop: None };
    let mut work = Work::default();
    let found = read_counted(bytes, &options, &SMALL, &mut work);
    assert_eq!(found, read_counted(bytes, &options, &SMALL, &mut Work::default()), "the same bytes are read the same");
    // Windows-1252 text may be three times as long as its bytes.
    let most = 48 * bytes.len() as u64 + 64;
    assert!(work.bytes <= most && work.looks <= most, "{work:?} for {} bytes", bytes.len());
    match found {
        Ok(schema) => {
            assert!(!schema.tables.is_empty() && dialect.is_none_or(|chosen| schema.dialect == chosen && !schema.detected));
            check_schema(&schema);
        }
        Err(Error::NoTables(schema)) => {
            assert!(schema.tables.is_empty() && schema.foreign_keys.is_empty());
            check_schema(&schema);
        }
        Err(error) => {
            assert!(!error.to_string().is_empty() && !matches!(error, Error::Stopped));
            assert!(error != Error::OutOfMemory || bytes.len() > 1 << 14, "a short script fits in {} bytes", SMALL.memory);
        }
    }
}

fn check_schema(schema: &Schema) {
    assert!(schema.tables.len() <= SMALL.tables && schema.tables.iter().map(|table| table.columns.len()).sum::<usize>() <= SMALL.columns);
    schema.tables.iter().for_each(check_table);
    assert!(schema.foreign_keys.len() <= SMALL.foreign_keys && schema.foreign_keys.is_sorted_by_key(|key| key.child));
    schema.foreign_keys.iter().for_each(|key| check_key(schema, key));
    assert!(schema.problems.len() <= SMALL.problems && schema.problem_count >= schema.problems.len() as u64);
    assert!(schema.problems.is_sorted_by_key(|problem| (problem.line, problem.column)), "{:?}", schema.problems);
    for problem in &schema.problems {
        assert!(problem.line >= 1 && problem.column >= 1);
        check_text(&problem.found, 40);
    }
    for (class, noted) in schema.notes.iter() {
        assert!(noted.count >= noted.cases.len() as u64 && noted.cases.len() <= CASES_KEPT, "{class}: {noted:?}");
    }
}

fn check_table(table: &Table) {
    assert!(table.line >= 1 && !table.name.is_empty() && table.columns.len() <= SMALL.table_columns);
    [&table.schema, &table.database].into_iter().flatten().chain([&table.name]).for_each(|name| check_text(name, SMALL.name_chars));
    for column in &table.columns {
        assert!(!column.name.is_empty());
        check_text(&column.name, SMALL.name_chars);
        check_text(&column.data_type, SMALL.text_chars);
        column.default.iter().for_each(|text| check_text(text, SMALL.text_chars));
        assert!(column.comment.as_ref().is_none_or(|comment| !comment.is_empty() && comment.len() <= SMALL.comment_bytes));
    }
    for key in table.unique_keys.iter().chain([&table.primary_key]) {
        assert!(key.len() <= SMALL.key_columns && key.iter().all(|place| *place < table.columns.len()));
    }
    assert!(table.unique_keys.len() <= SMALL.table_keys && table.unique_keys.iter().all(|key| !key.is_empty()));
    assert!(table.primary_key.iter().all(|place| table.columns.get(*place).is_some_and(|column| column.required)));
}

fn check_key(schema: &Schema, key: &ForeignKey) {
    let Some(child) = schema.tables.get(key.child) else { panic!("the child of {key:?}") };
    assert!(key.line >= 1 && !key.columns.is_empty() && key.columns.len() <= SMALL.key_columns);
    assert!(key.columns.iter().all(|place| *place < child.columns.len()));
    assert!(key.parent_places.is_empty() || key.parent_places.len() == key.columns.len());
    let parent = key.parent.map(|at| schema.tables.get(at).map_or(0, |table| table.columns.len()));
    assert!(parent != Some(0) || key.parent_places.is_empty());
    assert!(key.parent_places.iter().all(|place| parent.is_some_and(|columns| *place < columns)));
}

/// Text that reaches a drawing has no character that ends a line or turns the text round.
fn check_text(text: &str, most: usize) {
    assert!(text.chars().count() <= most, "{text:?} is longer than {most} characters");
    assert!(!text.chars().any(|c| c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')), "{text:?}");
}
