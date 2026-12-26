//! `cargo xtask i18n fill <code> <FILE>`: a language's catalog written from numbered translations.
//!
//! A refused line stops the whole fill: nothing is written, and each refused line is named.

use std::collections::BTreeMap;
use std::path::Path;

use diacraft_i18n::Catalogs;
use diacraft_i18n::limits::{MAX_CATALOG_BYTES, MAX_ROW_BYTES, MAX_ROWS};

use super::catalog::{Catalog, Key, read_bounded};
use super::extract::{PLURAL, Rows, escape, unescape};
use super::reasons::REASON_COUNT;
use super::{form, language};

/// The most refused lines named at once; the others are counted.
const MOST_PROBLEMS: usize = 100;

/// The most replaced rows named at once.
const MOST_REPLACED: usize = 20;

/// A line of the file of translations that keeps the form of its row.
struct Answer<'a> {
    line: usize,
    number: usize,
    key: &'a Key,
    /// The translation, as a catalog writes it.
    written: String,
}

/// Writes the catalog of `code` from the translations in `file`: the rows of the list in its order, the head comment kept, and no other row.
pub fn run(root: &Path, code: &str, file: &Path) -> Result<(), String> {
    language::known(root, code)?;
    let rows = super::listed(root)?;
    let listed: Vec<&Key> = rows.keys().collect();
    let text = read_bounded(file)?;
    let (answers, mut problems) = answers(code, &text, &listed);
    problems.extend(refused_by_reader(code, &answers));
    if !problems.is_empty() {
        return Err(refusal(problems));
    }
    let mut catalog = Catalog::read(root, code)?;
    let report = merge(&mut catalog, &rows, answers);
    check_size(&catalog)?;
    catalog.write(root, code)?;
    println!("i18n fill: {code}: {report}; {} of {} rows held", catalog.rows.len(), rows.len());
    Ok(())
}

/// The lines of `text` that answer a row of the list, and what is wrong with the others: the line's number and why.
fn answers<'a>(code: &str, text: &str, listed: &[&'a Key]) -> (Vec<Answer<'a>>, Vec<(usize, String)>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let mut given: BTreeMap<usize, usize> = BTreeMap::new();
    for (at, line) in text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate() {
        let at = at.saturating_add(1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match answer(code, at, line, listed) {
            Ok(answer) => match given.insert(answer.number, at) {
                Some(first) => problems.push((at, format!("the number {} is given twice, first on line {first}", answer.number))),
                None => found.push(answer),
            },
            Err(why) => problems.push((at, why)),
        }
    }
    (found, problems)
}

/// The answer of the line `line`, whose row has the number of its first column.
fn answer<'a>(code: &str, at: usize, line: &str, listed: &[&'a Key]) -> Result<Answer<'a>, String> {
    let columns: Vec<&str> = line.split('\t').collect();
    let [number, translation] = columns.as_slice() else {
        return Err("not `number<TAB>translation`".to_owned());
    };
    let number: usize = number.parse().map_err(|_| format!("`{number}` is not a number"))?;
    let key = number.checked_sub(1).and_then(|at| listed.get(at)).copied().ok_or_else(|| format!("no row of the list has the number {number}"))?;
    if translation.is_empty() {
        return Err("no translation".to_owned());
    }
    let read = unescape(translation)?;
    keeps_the_form(code, key, &read)?;
    Ok(Answer { line: at, number, key, written: escape(&read) })
}

/// Refuses a translation that does not keep the form of its English text. Each form of a count is held to the English form for the others.
fn keeps_the_form(code: &str, (context, english): &Key, translation: &str) -> Result<(), String> {
    let why = if context == PLURAL || context == REASON_COUNT {
        let other = english.split_once('|').map_or(english.as_str(), |(_, other)| other);
        translation.split('|').find_map(|one| form::refused(code, other, one))
    } else {
        form::refused(code, english, translation)
    };
    why.map_or(Ok(()), |why| Err(why.to_owned()))
}

/// What the programs' reader of catalogs leaves out, by the line each answer is on: another set of `{names}`, the wrong count of forms, a row too long.
fn refused_by_reader(code: &str, answers: &[Answer<'_>]) -> Vec<(usize, String)> {
    let mut problems = Vec::new();
    let mut read = Vec::new();
    let mut text = String::new();
    for answer in answers {
        let (context, english) = answer.key;
        let row = format!("{}\t{}\t{}\n", escape(context), escape(english), answer.written);
        if row.len() > MAX_ROW_BYTES {
            problems.push((answer.line, format!("the row is longer than the {MAX_ROW_BYTES} bytes a row may have")));
            continue;
        }
        text.push_str(&row);
        read.push(answer.line);
    }
    for problem in Catalogs::from_owned(code, &text).problems() {
        let (line, why) = place(&problem);
        let answered = line.checked_sub(1).and_then(|at| read.get(at)).copied().unwrap_or_default();
        problems.push((answered, why));
    }
    problems
}

/// The line and the words of a problem as the reader writes it: `…: line N: why`.
fn place(problem: &str) -> (usize, String) {
    let parts = problem.split_once("line ").and_then(|(_, rest)| rest.split_once(": "));
    parts.and_then(|(line, why)| Some((line.parse().ok()?, why.to_owned()))).unwrap_or_else(|| (0, problem.to_owned()))
}

/// The words of a fill that writes nothing, its lines in the file's order.
fn refusal(mut problems: Vec<(usize, String)>) -> String {
    problems.sort();
    let mut out = String::from("i18n fill: nothing is written");
    for (line, why) in problems.iter().take(MOST_PROBLEMS) {
        out.push_str(&format!("\n  line {line}: {why}"));
    }
    if let Some(more) = problems.len().checked_sub(MOST_PROBLEMS).filter(|more| *more > 0) {
        out.push_str(&format!("\n  and {more} more"));
    }
    out
}

/// Puts the answers into the catalog and takes out the rows that the list has not. The words say what changed, and which rows were replaced.
fn merge(catalog: &mut Catalog, rows: &Rows, answers: Vec<Answer<'_>>) -> String {
    let mut added = 0usize;
    let mut replaced = Vec::new();
    for answer in answers {
        match catalog.rows.insert(answer.key.clone(), answer.written.clone()) {
            None => added = added.saturating_add(1),
            Some(before) if before != answer.written => replaced.push(answer.key.1.clone()),
            Some(_) => {}
        }
    }
    let held = catalog.rows.len();
    catalog.rows.retain(|key, _| rows.contains_key(key));
    let taken = held.saturating_sub(catalog.rows.len());
    let mut words = format!("{added} rows added, {} replaced, {taken} taken out that the list has not", replaced.len());
    if !replaced.is_empty() {
        let named: Vec<String> = replaced.iter().take(MOST_REPLACED).map(|english| escape(english)).collect();
        words.push_str(&format!(" (replaced: {})", named.join(" | ")));
    }
    words
}

/// Refuses a catalog past the limits the programs hold it to.
fn check_size(catalog: &Catalog) -> Result<(), String> {
    let bytes = catalog.text().len();
    if bytes > MAX_CATALOG_BYTES || catalog.rows.len() > MAX_ROWS {
        return Err(format!(
            "i18n fill: nothing is written: the catalog would have {bytes} bytes and {} rows, past {MAX_CATALOG_BYTES} and {MAX_ROWS}",
            catalog.rows.len()
        ));
    }
    Ok(())
}
