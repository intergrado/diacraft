//! DiaCraft's reader of SQL scripts.
//!
//! [`read`] reads the tables a script makes into a [`Schema`]: their columns, types, keys and comments in plain values, and the foreign keys once the whole script is read. The dialect
//! decides how the text is cut into words and statements ([`Dialect`]); a statement that says nothing of a table is passed over and counted. The crate knows nothing of DiaCraft's document,
//! which the engine makes from what it reads, and it runs, opens and connects to nothing a script names.
//!
//! **Scripts are hostile.** Every limit is a number in [`Limits`], and memory is counted before it is taken. A mistake costs its element and is a [`Problem`] with its line. Nothing here
//! recurses, and each byte is looked at a bounded number of times ([`Work`] counts them).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod notes;

mod budget;
mod clean;
mod dialect;
mod draft;
mod error;
mod ledger;
mod lex;
mod limits;
mod options;
mod parse;
mod path;
mod phrase;
mod places;
mod problem;
mod resolve;
mod schema;
mod source;
mod split;
mod work;

pub use diacraft_data::Encoding;
pub use dialect::Dialect;
pub use error::Error;
pub use limits::Limits;
pub use notes::{CASES_KEPT, Noted, Notes};
pub use options::ReadOptions;
pub use problem::{Problem, ProblemCode};
pub use schema::{Action, Column, ForeignKey, Passed, Schema, Table};
pub use work::Work;

use std::borrow::Cow;

use diacraft_data::{Decoded, decode_text};

use draft::Draft;
use ledger::Ledger;
use notes::class;
use parse::Reading;
use source::Source;
use split::Splitter;

/// Reads the tables of the script `bytes` hold.
///
/// # Errors
/// A refusal: the script makes no table, is no text, or passes a limit of the whole read.
pub fn read(bytes: &[u8], options: &ReadOptions<'_>, limits: &Limits) -> Result<Schema, Error> {
    read_counted(bytes, options, limits, &mut Work::default())
}

/// [`read`], which also adds to `work` what the read cost, refused or not.
///
/// # Errors
/// Those of [`read`].
pub fn read_counted(bytes: &[u8], options: &ReadOptions<'_>, limits: &Limits, work: &mut Work) -> Result<Schema, Error> {
    let mut ledger = Ledger::new(limits);
    let read = read_script(bytes, options, limits, &mut ledger);
    work.add(&ledger.work);
    read
}

fn read_script(bytes: &[u8], options: &ReadOptions<'_>, limits: &Limits, ledger: &mut Ledger) -> Result<Schema, Error> {
    if bytes.len() > limits.file_bytes {
        return Err(Error::TooLarge { limit: limits.file_bytes });
    }
    ledger.budget.take(bytes.len())?;
    let decoded = decode_text(bytes, options.encoding, ledger.budget.left()).map_err(|_| Error::OutOfMemory)?;
    if let Cow::Owned(text) = &decoded.text {
        ledger.budget.take(text.len())?;
    }
    if decoded.text.contains('\0') {
        return Err(Error::NotText);
    }
    note_encoding(&decoded, ledger);
    let dialect = options.dialect.unwrap_or_else(|| dialect::detect(&decoded.text, ledger));
    ledger.notes.add(class::DIALECT_USED, dialect.name());
    let draft = read_statements(Source { text: &decoded.text, dialect }, options, limits, ledger)?;
    let (tables, foreign_keys) = resolve::resolve(draft, ledger)?;
    let schema = Schema {
        dialect,
        detected: options.dialect.is_none(),
        encoding: decoded.encoding,
        tables,
        foreign_keys,
        problem_count: ledger.problems.count(),
        problems: ledger.problems.take(&decoded.text),
        passed: ledger.passed,
        notes: std::mem::take(&mut ledger.notes),
    };
    if schema.tables.is_empty() { Err(Error::NoTables(Box::new(schema))) } else { Ok(schema) }
}

/// Reads the statements of `source` one after another into the tables they make.
fn read_statements(source: Source<'_>, options: &ReadOptions<'_>, limits: &Limits, ledger: &mut Ledger) -> Result<Draft, Error> {
    let mut splitter = Splitter::new(source, limits.statement_tokens);
    let mut reading = Reading::new(source, limits, ledger);
    loop {
        if options.stop.is_some_and(|stop| stop()) {
            return Err(Error::Stopped);
        }
        let Some(statement) = splitter.next(reading.ledger)? else { return Ok(reading.draft) };
        reading.statement(&statement, splitter.tokens())?;
    }
}

/// Tells an encoding that was guessed, and the lines of the bytes that are not valid in the one the script is read in.
fn note_encoding(decoded: &Decoded<'_>, ledger: &mut Ledger) {
    ledger.notes.count(class::ENCODING_GUESSED, u64::from(decoded.guessed));
    for (line, _) in places::places(&decoded.text, decoded.invalid_at.iter().copied()) {
        ledger.notes.add(class::TEXT_NOT_VALID, &line.to_string());
    }
    let more = decoded.invalid.saturating_sub(decoded.invalid_at.len());
    ledger.notes.count(class::TEXT_NOT_VALID, u64::try_from(more).unwrap_or(u64::MAX));
}
