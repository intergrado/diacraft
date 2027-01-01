//! The words of What's New in each published language: `i18n/help/<code>/whats-new.tsv`, which nobody writes.
//!
//! The site's tool gives the changelog page in the language, from `i18n/site/<code>/changelog.tsv`. Its release sections are turned into the topic's
//! Markdown as the English ones are, and each segment that the language has words for is a row, also when they are the English ones (`BPMN`). The header and the
//! first paragraph take the phrases of the language's shared catalog. A file type stands for the name of a program where the English notes say it so. A row that the
//! program would skip, or that still holds another product's name, is left out: its piece stays English.

use std::collections::BTreeSet;
use std::path::Path;

use diacraft_help::MAX_CATALOG_BYTES;
use diacraft_help::catalog::{Catalog, Segment, segments, translate};

use super::{CHANGELOG, ID, REWRITES, SITE, WHATS_NEW, core_of, dotted, draft, read_changelog, version_of};
use crate::code::i18n::extract::escape;
use crate::pages::help::site::{Finish, Wording, phrases};
use crate::pages::help::translated::CATALOGS;
use crate::pages::help::translated::language::Language;
use crate::pages::help::translated::pieces;
use crate::release::brands;

/// The folder of the website's catalogs.
const SITE_CATALOGS: &str = "i18n/site";

/// The first line of the file, which says who makes it.
const HEAD: &str = "# Made by `cargo xtask help --write` from i18n/site/<code>/changelog.tsv and the changelog page. Do not edit.\n";

/// The English notes that a language's are held against.
struct English {
    changelog: String,
    /// The version as the topic names it.
    version: String,
    /// The topic as the program has it.
    topic: String,
    /// The topic with the names of other programs as the changelog says them: what a page of a language says where it has no words.
    unwritten: String,
}

impl English {
    fn read(root: &Path) -> Result<English, String> {
        let changelog = read_changelog(root)?;
        let version = version_of(root)?;
        let (topic, unwritten) = (draft(&changelog, &version, true)?, draft(&changelog, &version, false)?);
        // The header's words name the version as the topic does: without what follows a `-`.
        let version = core_of(&version).map_or(version, dotted);
        Ok(English { changelog, version, topic, unwritten })
    }
}

/// Writes the files that differ from what the words make, and names them.
pub fn write(root: &Path, finish: &Finish<'_>) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for (file, made) in expected(root, finish)? {
        let path = root.join(&file);
        if std::fs::read_to_string(&path).ok().as_deref() == Some(made.as_str()) {
            continue;
        }
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("help: cannot make {}: {e}", folder.display()))?;
        }
        std::fs::write(&path, made).map_err(|e| format!("help: cannot write {file}: {e}"))?;
        written.push(file);
    }
    Ok(written)
}

/// A line for each file of What's New that is not what the tool makes.
pub fn stale(root: &Path, finish: &Finish<'_>) -> Result<Vec<String>, String> {
    let made = expected(root, finish)?;
    let mut found = Vec::new();
    for language in Language::all(root)? {
        let file = file_of(&language.code);
        let held = std::fs::read_to_string(root.join(&file)).ok().map(|text| text.replace("\r\n", "\n"));
        let wanted = made.iter().find(|(name, _)| *name == file).map(|(_, text)| text.as_str());
        if held.as_deref() != wanted {
            found.push(format!("{file}: is not what the tool makes of the changelog's words: run `cargo xtask help --write`, or delete it"));
        }
    }
    Ok(found)
}

fn file_of(code: &str) -> String {
    format!("{CATALOGS}/{code}/{ID}.tsv")
}

/// The file of each published language that has words for the changelog, and its text.
fn expected(root: &Path, finish: &Finish<'_>) -> Result<Vec<(String, String)>, String> {
    let mut made = Vec::new();
    let mut english: Option<English> = None;
    for language in Language::all(root)?.iter().filter(|language| language.published) {
        let code = &language.code;
        let folder = root.join(SITE_CATALOGS).join(code);
        let words = folder.join("changelog.tsv");
        if !words.is_file() {
            continue;
        }
        if english.is_none() {
            english = Some(English::read(root)?);
        }
        let Some(english) = &english else { continue };
        let page = in_language(finish(&english.changelog, &format!("{code}/changelog.html"))?, code);
        let other = draft(&page, &english.version, false)?;
        let mut same = same_words(&read(&words)?);
        let shared = folder.join("common.tsv");
        if shared.is_file() {
            same.extend(same_words(&read(&shared)?));
        }
        if let Some(text) = catalog(code, english, &other, &Wording::of(root, code)?, &same)? {
            made.push((file_of(code), text));
        }
    }
    Ok(made)
}

/// The changelog page of a language with its links as the English page has them, so that a translation changes no link.
fn in_language(page: String, code: &str) -> String {
    page.replace(&format!("href=\"/{code}/"), "href=\"/").replace(&format!("href=\"{SITE}/{code}/"), &format!("href=\"{SITE}/"))
}

/// The text of a catalog, which is refused past the bytes that a catalog may have.
fn read(path: &Path) -> Result<String, String> {
    let bytes = std::fs::metadata(path).map_err(|e| format!("help: cannot read {}: {e}", path.display()))?.len();
    if bytes > MAX_CATALOG_BYTES as u64 {
        return Err(format!("help: {}: more than {MAX_CATALOG_BYTES} bytes", path.display()));
    }
    std::fs::read_to_string(path).map_err(|e| format!("help: cannot read {}: {e}", path.display()))
}

/// The English texts of a catalog that the language says with the same words.
fn same_words(catalog: &str) -> BTreeSet<String> {
    pieces::rows(catalog).into_iter().filter(|row| row.english == row.translation).map(|row| row.english).collect()
}

/// The rows of the topic's catalog: the English topic's segments against those of the language's, one by one. `same` are the texts that the language says with the English
/// words. `None` when the language has words for no segment.
fn catalog(code: &str, english: &English, other: &str, said: &Wording, same: &BTreeSet<String>) -> Result<Option<String>, String> {
    let parsed =
        |text: &str| diacraft_help::parse(text).map(|parsed| parsed.topic).map_err(|p| format!("help: {WHATS_NEW} in {code}: line {}", p.line));
    let topic = parsed(&english.topic)?;
    let (source, unwritten, translated) = (segments(&topic), segments(&parsed(&english.unwritten)?), segments(&parsed(other)?));
    let shape = |all: &[Segment]| all.iter().map(|segment| segment.context).collect::<Vec<_>>();
    if shape(&source) != shape(&translated) {
        return Err(format!("help: {CHANGELOG} in {code} has not the shape of the English page: check its rows in i18n/site/{code}/changelog.tsv"));
    }
    let mut rows = Vec::new();
    for ((from, unwritten), to) in source.iter().zip(&unwritten).zip(&translated) {
        let (to, has_words) = match header_words(from, &english.version, said) {
            Some(words) => (words, false),
            None if to.source == unwritten.source => (from.source.clone(), same.contains(&to.source)),
            None => (rewritten(&to.source), true),
        };
        if (has_words || to != from.source) && brands::scan_text(&file_of(code), &to).is_empty() {
            rows.push((from.context, from.source.as_str(), to));
        }
    }
    let mut seen = BTreeSet::new();
    rows.retain(|(context, source, _)| seen.insert((*context, *source)));
    // A row the program would skip is left out, so that the piece stays English.
    let line_of = |row: &(&str, &str, String)| format!("{}\t{}\t{}\n", row.0, escape(row.1), escape(&row.2));
    let all: String = rows.iter().map(line_of).collect();
    let skipped: BTreeSet<String> = translate(&topic, &Catalog::parse(&all, false).0).skipped.into_iter().map(|(label, _)| label).collect();
    let kept: String = rows.iter().filter(|row| !skipped.contains(&label(row.0, row.1))).map(line_of).collect();
    Ok((!kept.is_empty()).then(|| format!("{HEAD}{kept}")))
}

/// `words` with the file type for the name of a program, by the rewrites of the English notes: only the one that is no phrase finds a place in another language.
fn rewritten(words: &str) -> String {
    REWRITES.iter().fold(words.to_owned(), |words, (from, to)| words.replace(from, to))
}

/// The words of a segment of the topic's header or first paragraph, which the tool writes and the changelog does not: the shared catalog's phrase.
fn header_words(segment: &Segment, version: &str, said: &Wording) -> Option<String> {
    let phrase = match segment.context {
        "title" => phrases::WHATS_NEW,
        "summary" => phrases::WHATS_NEW_SUMMARY,
        "keywords" => phrases::WHATS_NEW_KEYWORDS,
        "para" if segment.source == phrases::WHATS_NEW_INTRO.replace("{version}", version) => phrases::WHATS_NEW_INTRO,
        _ => return None,
    };
    Some(said.phrase(phrase).replace("{version}", version))
}

/// The name that `translate` gives a skipped segment.
fn label(context: &str, source: &str) -> String {
    format!("{context}: {}", source.chars().take(60).collect::<String>())
}
