//! `cargo xtask i18n fill <code> <FILE> --help` (or `--site`): the catalogs of the help and of the website written from numbered translations.
//!
//! A refused line stops the whole fill: nothing is written, and each refused line is named.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use diacraft_i18n::Catalogs;

use super::Site;
use super::entries::{self, Area, Entry};
use super::order::Order;
use super::select::Selection;
use super::sheet::window_terms;
use crate::code::i18n::catalog::read_bounded;
use crate::code::i18n::extract::{escape, unescape};
use crate::code::i18n::language;
use crate::code::i18n::width::{DESCRIPTION_WIDTHS, TITLE_WIDTH, width_units};
use crate::pages::help::translated::pieces::{self, Piece, Row};
use crate::pages::help::translated::rules;
use crate::pages::help::translated::window_words::WindowWords;

/// The most refused lines named at once; the others are counted.
const MOST_PROBLEMS: usize = 100;

/// A translation that a line of the file gives the piece of its number.
struct Answer {
    line: usize,
    entry: usize,
    translation: String,
}

/// What a fill would write: each catalog's text by its area and name, and what is wrong by the line of the file of translations.
#[derive(Default)]
struct Made {
    files: Vec<(Area, String, String)>,
    problems: Vec<(usize, String)>,
}

/// The new rows of one catalog: a piece by its context and English, with the line of the file of translations that gives it and the translation.
type Updates = BTreeMap<(String, String), (usize, String)>;

/// Writes the catalogs of `chosen` in the language `code` from the translations in `file`, and says where a translation has another word than the window's.
///
/// A piece that other topics hold too is written in the chosen ones alone, and a translation of a piece that none of them holds is refused. The catalogs of `chosen`
/// whose only fault is a row of a piece that is gone, or a lacking piece that is only names, are written again as well.
pub fn run(root: &Path, code: &str, file: &Path, chosen: &Selection, site: &Site<'_>) -> Result<Vec<String>, String> {
    language::known(root, code)?;
    let pages = site()?;
    let entries = entries::all(root, site)?;
    chosen.known(&entries)?;
    let order = Order::new(root, &entries, &pages)?;
    let text = read_bounded(file)?;
    let (answers, mut problems) = answers(&text, &entries);
    let mut changes = touched(&answers, &entries, chosen, &order, &mut problems);
    let mut made = Made { files: Vec::new(), problems };
    changes.extend(stale_catalogs(root, code, chosen, &order, &changes)?);
    for (area, name, updates) in &changes {
        catalog(root, code, *area, name, updates, &order, &mut made)?;
    }
    if !made.problems.is_empty() {
        return Err(refusal(made.problems));
    }
    for (area, name, text) in &made.files {
        write(root, code, *area, name, text)?;
    }
    let words = WindowWords::of(root, code)?;
    let names = pieces::stencil_names(root);
    let mut said = vec![format!("i18n fill: {code}: {} catalogs written from {} translations", made.files.len(), answers.len())];
    said.extend(other_words(&answers, &entries, &words, &names));
    Ok(said)
}

/// The catalogs of `chosen` that no answer changes and that yet have to be written again: they hold a row of a piece that is gone, or lack a piece that is only names.
fn stale_catalogs(
    root: &Path,
    code: &str,
    chosen: &Selection,
    order: &Order<'_>,
    changes: &[(Area, String, Updates)],
) -> Result<Vec<(Area, String, Updates)>, String> {
    let mut found = Vec::new();
    for (area, selected) in [(Area::Help, &chosen.help), (Area::Site, &chosen.site)] {
        let Some(selected) = selected else { continue };
        for name in order.names(area) {
            let answered = changes.iter().any(|(other, file, _)| *other == area && file == name);
            if answered || !(selected.is_empty() || selected.iter().any(|chosen| chosen == name)) {
                continue;
            }
            let Some(text) = entries::text(root, code, area, name)? else { continue };
            let differences = pieces::differences(&order.pieces(area, name), &pieces::rows(&text));
            let names = differences.new.iter().any(|piece| order.is_names(area, name, piece));
            if differences.changed.is_empty() && (!differences.stale.is_empty() || names) {
                found.push((area, name.to_owned(), Updates::new()));
            }
        }
    }
    Ok(found)
}

/// The lines of `text` that answer a piece, and what is wrong with the others: the line's number and why.
fn answers(text: &str, entries: &[Entry]) -> (Vec<Answer>, Vec<(usize, String)>) {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let mut given: BTreeMap<usize, usize> = BTreeMap::new();
    for (at, line) in text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate() {
        let at = at + 1;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match answer(at, line, entries) {
            Ok(answer) => match given.insert(answer.entry, at) {
                Some(first) => problems.push((at, format!("the number {} is given twice, first on line {first}", answer.entry + 1))),
                None => found.push(answer),
            },
            Err(why) => problems.push((at, why)),
        }
    }
    (found, problems)
}

/// The answer of the line `line`, whose piece has the number of its first column.
fn answer(at: usize, line: &str, entries: &[Entry]) -> Result<Answer, String> {
    let columns: Vec<&str> = line.split('\t').collect();
    let [number, translation] = columns.as_slice() else { return Err("not `number<TAB>translation`".to_owned()) };
    let number: usize = number.parse().map_err(|_| format!("`{number}` is not a number"))?;
    let entry = number.checked_sub(1).filter(|&n| n < entries.len()).ok_or_else(|| format!("no piece has the number {number}"))?;
    let translation = unescape(translation)?;
    if translation.trim().is_empty() {
        return Err("no translation".to_owned());
    }
    Ok(Answer { line: at, entry, translation })
}

/// The catalogs of `chosen` that the answers change, each with the translations of its pieces: the context and the English, and the answer's line and translation. A piece
/// that stands in several of them is in each, but where it is only a name. An answer for a piece in none of them is a problem.
fn touched(
    answers: &[Answer],
    entries: &[Entry],
    chosen: &Selection,
    order: &Order<'_>,
    problems: &mut Vec<(usize, String)>,
) -> Vec<(Area, String, Updates)> {
    let mut found: BTreeMap<(bool, String), Updates> = BTreeMap::new();
    for answer in answers {
        let Some(entry) = entries.get(answer.entry) else { continue };
        let files = chosen.files(entry);
        if files.is_empty() {
            problems.push((answer.line, "the piece stands in no topic and no page that was named".to_owned()));
        }
        let words = order.with_words(entry, &files);
        for file in if words.is_empty() { files } else { words } {
            let updates = found.entry((entry.area == Area::Help, file.to_owned())).or_default();
            updates.insert((entry.context.clone(), entry.english.clone()), (answer.line, answer.translation.clone()));
        }
    }
    found.into_iter().map(|((help, file), updates)| (if help { Area::Help } else { Area::Site }, file, updates)).collect()
}

/// The catalog `name` with its new rows in the order of its pieces, and what is wrong with it.
fn catalog(root: &Path, code: &str, area: Area, name: &str, updates: &Updates, order: &Order<'_>, made: &mut Made) -> Result<(), String> {
    let old = entries::text(root, code, area, name)?;
    let rows = old.as_deref().map(pieces::rows).unwrap_or_default();
    let mut text = old.as_deref().map_or_else(|| new_head(area), head_of);
    let mut lines: BTreeMap<usize, usize> = BTreeMap::new();
    let mut line = text.lines().count();
    for piece in order.pieces(area, name) {
        let update = updates.get(&(piece.context.clone(), piece.english.clone()));
        let translation = update
            .map(|(_, translation)| translation.clone())
            .or_else(|| old_of(&rows, &piece.context, &piece.english))
            .or_else(|| order.is_names(area, name, &piece).then(|| piece.english.clone()));
        let Some(translation) = translation else { continue };
        line += 1;
        if let Some((answered, _)) = update {
            lines.insert(line, *answered);
        }
        text.push_str(&format!("{}\t{}\t{}\n", piece.context, escape(&piece.english), escape(&translation)));
    }
    match area {
        Area::Help => {
            let Some(topic) = order.topic(name) else { return Ok(()) };
            made.problems.extend(rules::problems(topic, &text).into_iter().filter_map(|(at, why)| Some((*lines.get(&at)?, why))));
        }
        Area::Site => made.problems.extend(site_problems(code, &text, &lines, order, updates)),
    }
    made.files.push((area, name.to_owned(), text));
    Ok(())
}

/// What the catalog of a page would be refused for: a row the reader leaves out, and a title or a description of a width that a result of a search cuts.
fn site_problems(code: &str, text: &str, lines: &BTreeMap<usize, usize>, order: &Order<'_>, updates: &Updates) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for problem in Catalogs::from_owned(code, text).problems() {
        let parts = problem.split_once("line ").and_then(|(_, rest)| rest.split_once(": "));
        if let Some((line, why)) = parts
            && let Some(answered) = line.parse().ok().and_then(|line: usize| lines.get(&line))
        {
            out.push((*answered, why.to_owned()));
        }
    }
    let (least, most) = DESCRIPTION_WIDTHS;
    for ((context, english), (line, translation)) in updates {
        let entry = order.entry(Area::Site, &Piece { context: context.clone(), english: english.clone() });
        let units = width_units(translation);
        match entry.map(|entry| entry.kind.as_str()) {
            Some("title") if units > TITLE_WIDTH => out.push((*line, format!("the title is {units} width units wide, over {TITLE_WIDTH}"))),
            Some("description") if !(least..=most).contains(&units) => {
                out.push((*line, format!("the description is {units} width units wide, not {least} to {most}")));
            }
            _ => {}
        }
    }
    out
}

/// The translation that the catalog has of a piece already.
fn old_of(rows: &[Row], context: &str, english: &str) -> Option<String> {
    rows.iter().find(|row| row.context == context && row.english == english).map(|row| row.translation.clone())
}

/// The comment lines at the head of a catalog.
fn head_of(text: &str) -> String {
    text.lines().take_while(|line| line.is_empty() || line.starts_with('#')).map(|line| format!("{line}\n")).collect()
}

fn new_head(area: Area) -> String {
    let what = match area {
        Area::Help => "a help topic",
        Area::Site => "the website",
    };
    format!("# Translations of {what}: context, English and translation, separated by tabs.\n")
}

fn write(root: &Path, code: &str, area: Area, name: &str, text: &str) -> Result<(), String> {
    let path = root.join(entries::folder(area)).join(code).join(format!("{name}.tsv"));
    let show = |why: std::io::Error| format!("{}: {why}", path.display());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(show)?;
    }
    std::fs::write(&path, text).map_err(show)
}

/// The places where a translation has none of the window's words for a name it says, nor the English of a name that the window shows in English.
fn other_words(answers: &[Answer], entries: &[Entry], words: &WindowWords, names: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for answer in answers {
        let Some(entry) = entries.get(answer.entry).filter(|entry| entry.area == Area::Help) else { continue };
        let said = answer.translation.to_lowercase();
        for term in window_terms(&entry.english) {
            let offered: Vec<&str> = words.said(&term).into_iter().map(|(word, _)| word).collect();
            let kept = names.contains(&term) && said.contains(&term.to_lowercase());
            if !offered.is_empty() && !kept && !offered.iter().any(|word| said.contains(&word.to_lowercase())) {
                let offered: Vec<String> = offered.iter().map(|word| format!("\"{word}\"")).collect();
                out.push(format!("i18n fill: line {}: the window says {} for \"{term}\"", answer.line, offered.join(" or ")));
            }
        }
    }
    out
}

/// The words of a fill that writes nothing, its lines in the file's order.
fn refusal(mut problems: Vec<(usize, String)>) -> String {
    problems.sort();
    problems.dedup();
    let mut out = String::from("i18n fill: nothing is written");
    for (line, why) in problems.iter().take(MOST_PROBLEMS) {
        out.push_str(&format!("\n  line {line}: {why}"));
    }
    if let Some(more) = problems.len().checked_sub(MOST_PROBLEMS).filter(|more| *more > 0) {
        out.push_str(&format!("\n  and {more} more"));
    }
    out
}
