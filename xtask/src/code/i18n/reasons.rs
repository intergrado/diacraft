//! The reasons a person can meet: why a command was refused, what is wrong with a file, what a save left out.
//!
//! The engine makes these texts in English, with their values in them, and gives them to programs as they are. The window finds the row whose text with places fits the finished
//! one (`diacraft_i18n::reason`), so the list has a row for each: the context [`REASON`] and the text with its places, or [`REASON_COUNT`] and the two texts of a count.
//! The rows come from the literals inside the reason calls of the engine and the window (`position`), from the errors that the files of [`ERROR_FILES`] define, and from the markers
//! `said!` and `counted!`. A text that names a parameter in backticks is met by programs alone and is no row, and so is a text of [`ENGLISH_FOLDER`].
//!
//! [`Reasons::read`] gives the rows and what is wrong with the texts that make none (`judge`). A text of a place in a `reasons-*.txt` of the not-yet lists makes no row
//! when something is wrong with it, and is not named.

mod judge;
mod lists;
mod position;
mod source;
mod template;
mod words;

pub use lists::Lists;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::areas::Line;
use super::extract::{Row, Rows, escape, unescape};
use source::Source;
use template::Template;
use words::{Words, says_something, written};

/// The context of a reason's row: its English is the text with its places.
pub const REASON: &str = "@msg";

/// The context of a reason with a count: its English is the text for one and the text for other numbers, joined by `|`.
pub const REASON_COUNT: &str = "@msgplural";

/// The files whose errors' own words are reasons, one path from the root on each line.
pub const ERROR_FILES: &str = "i18n/app/reasons.txt";

/// The folder of the texts that only programs meet, one on each line as the list writes a text, with the reason in a comment above.
pub const ENGLISH_FOLDER: &str = "i18n/app/english";

/// The sources whose reason calls are read. The files of [`ERROR_FILES`] are read beside them.
const SOURCES: &[&str] = &["crates/engine/src", "crates/ui-egui/src"];

/// The rows of the reasons of a tree, and what is wrong with the texts that make none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reasons {
    pub rows: Rows,
    pub problems: Vec<String>,
}

/// The texts of the English lists by their words, each with its line and whether a source holds it.
type EnglishTexts<'a> = BTreeMap<String, (&'a Line, bool)>;

impl Reasons {
    /// The reasons of the tree at `root`.
    pub fn read(root: &Path) -> Result<Reasons, String> {
        let lists = Lists::read(root)?;
        let held: Vec<&str> = SOURCES.iter().copied().filter(|place| root.join(place).exists()).collect();
        let mut files = super::read_under(root, &held)?;
        let own: BTreeSet<String> = files.iter().map(|(path, _)| path.clone()).collect();
        let defined: Vec<&Line> = lists.files.iter().filter(|line| !own.contains(&line.text)).collect();
        for line in defined {
            let text = std::fs::read_to_string(root.join(&line.text)).map_err(|e| format!("{}:{}: {}: {e}", line.list, line.number, line.text))?;
            files.push((line.text.clone(), text));
        }
        files.sort();
        Reasons::of(&files, &lists)
    }

    /// The reasons of `files` (path from the root, text), as `lists` say. An error is a line of a list that cannot be read.
    pub fn of(files: &[(String, String)], lists: &Lists) -> Result<Reasons, String> {
        let texts = texts(files, lists);
        let mut english = EnglishTexts::new();
        for line in &lists.english {
            let text = unescape(&line.text).map_err(|why| format!("{}:{}: {why}", line.list, line.number))?;
            english.insert(unnamed_of(&text), (line, false));
        }
        let mut reasons = Reasons::default();
        let mut named: BTreeMap<String, String> = BTreeMap::new();
        let mut waiting: BTreeSet<(&str, usize)> = BTreeSet::new();
        for words in &texts {
            if let Some((_, met)) = english.get_mut(&words.unnamed()) {
                *met = true;
                continue;
            }
            let faults = judge::faults(words);
            if faults.is_empty() {
                add_rows(&mut reasons.rows, &mut named, words);
            } else if let Some(line) = lists.waits(&words.path) {
                waiting.insert((line.list.as_str(), line.number));
            } else {
                let place = format!("{}:{}: `{}`", words.path, words.line, escape(&words.english()));
                reasons.problems.extend(faults.iter().map(|fault| format!("{place}: {fault}")));
            }
        }
        reasons.problems.extend(refused_by_reader(&reasons.rows));
        reasons.problems.extend(idle(lists, &waiting));
        reasons.problems.extend(
            english
                .values()
                .filter(|(_, met)| !met)
                .map(|(line, _)| format!("{}:{}: no source holds `{}`: take the line out", line.list, line.number, line.text)),
        );
        Ok(reasons)
    }
}

/// The words of every reason of `files`, in the order of the files. A constant that stands for a reason gives its text.
fn texts(files: &[(String, String)], lists: &Lists) -> Vec<Words> {
    let mut texts = Vec::new();
    let mut constants: BTreeMap<String, Vec<Words>> = BTreeMap::new();
    let mut named: Vec<(&str, String)> = Vec::new();
    for (path, text) in files {
        let defines_errors = lists.files.iter().any(|line| line.text == *path);
        let found = Source::read(path, text, defines_errors).found();
        texts.extend(found.reasons);
        for (name, words) in found.constants {
            constants.entry(name).or_default().push(words);
        }
        named.extend(found.named.into_iter().map(|name| (path.as_str(), name)));
    }
    let says = |words: &&Words| words.forms.iter().all(|form| form.words().any(says_something) && !form.names_a_parameter());
    let meant: BTreeMap<(&str, usize), &Words> = named
        .iter()
        .filter_map(|(path, name)| constant(constants.get(name)?, path))
        .filter(says)
        .map(|words| ((words.path.as_str(), words.line), words))
        .collect();
    texts.extend(meant.into_values().cloned());
    texts.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    texts
}

/// The constant a file at `path` means by a name that `held` define: its own, else the only one of its crate.
fn constant<'a>(held: &'a [Words], path: &str) -> Option<&'a Words> {
    let of_the_crate = |words: &&Words| crate_of(&words.path) == crate_of(path);
    held.iter().find(|words| words.path == path).or_else(|| {
        let mut others = held.iter().filter(of_the_crate);
        others.next().filter(|_| others.next().is_none())
    })
}

/// The folder of the crate that holds the file at `path`.
fn crate_of(path: &str) -> &str {
    path.split_once("/src/").map_or(path, |(folder, _)| folder)
}

/// Puts the rows of `words` into `rows`. Two texts that differ in the names of their places alone are one row, with the names of the first; `named` holds them.
fn add_rows(rows: &mut Rows, named: &mut BTreeMap<String, String>, words: &Words) {
    let context = if words.forms.len() > 1 { REASON_COUNT } else { REASON };
    for forms in words.rows().unwrap_or_default() {
        let english = named.entry(written(&forms, Template::unnamed)).or_insert_with(|| written(&forms, Template::english)).clone();
        let row: &mut Row = rows.entry((context.to_owned(), english)).or_default();
        row.places.insert(words.path.clone());
        row.notes.extend(words.notes.iter().cloned());
    }
}

/// The text of a line of the English lists with its places unnamed.
fn unnamed_of(text: &str) -> String {
    Template::formatted(text).unnamed()
}

/// The lines of the not-yet lists that no text under them needs. `waiting` holds the lines that one does.
fn idle(lists: &Lists, waiting: &BTreeSet<(&str, usize)>) -> Vec<String> {
    let needed = |line: &&Line| !waiting.contains(&(line.list.as_str(), line.number));
    let said = |line: &Line| format!("{}:{}: nothing is wrong with a reason under `{}`: take the line out", line.list, line.number, line.text);
    lists.not_yet.iter().filter(needed).map(said).collect()
}

/// The rows that the programs' reader of catalogs leaves out, each tried with its English text as its translation.
fn refused_by_reader(rows: &Rows) -> Vec<String> {
    let listed: Vec<_> = rows.iter().collect();
    let line = |((context, english), _): &(&(String, String), &Row)| {
        let english = escape(english);
        format!("{}\t{english}\t{english}\n", escape(context))
    };
    let catalog: String = listed.iter().map(line).collect();
    let problems = diacraft_i18n::Catalogs::from_owned("de", &catalog).problems();
    problems
        .into_iter()
        .map(|problem| {
            let (number, why) = problem.split_once("line ").and_then(|(_, rest)| rest.split_once(": ")).unwrap_or(("", problem.as_str()));
            let row = number.parse::<usize>().ok().and_then(|number| number.checked_sub(1)).and_then(|at| listed.get(at));
            match row {
                Some(((_, english), row)) => {
                    let place = row.places.first().map_or("", String::as_str);
                    format!("{place}: no catalog can hold `{}`: {why}", escape(english))
                }
                None => format!("no catalog can hold a reason: {why}"),
            }
        })
        .collect()
}
