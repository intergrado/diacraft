//! `cargo xtask i18n sheet <code> <FILE> --help … --site …`: the pieces that a language's catalogs of the help and of the website lack, as a sheet to translate.

use std::collections::btree_map::Entry as Slot;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use diacraft_help::{Span, Target, md};

use super::Site;
use super::entries::{self, Area, Entry};
use super::held::Held;
use super::order::Order;
use super::select::Selection;
use crate::code::i18n::extract::escape;
use crate::code::i18n::language;
use crate::code::i18n::width::{DESCRIPTION_WIDTHS, TITLE_WIDTH};
use crate::pages::help::translated::pieces::{self, Differences, Piece};
use crate::pages::help::translated::window_words::{Place, WindowWords};

/// The most places of one word that a line names; the others are counted.
const MOST_PLACES: usize = 4;

/// The differences of the catalogs already looked at.
type Met = BTreeMap<(bool, String), Differences>;

/// Writes to `out` the sheet of the pieces that lack a row in a catalog of `chosen`, and says how many of them there are.
pub fn run(root: &Path, code: &str, out: &Path, chosen: &Selection, site: &Site<'_>) -> Result<String, String> {
    language::known(root, code)?;
    let pages = site()?;
    let entries = entries::all(root, site)?;
    chosen.known(&entries)?;
    let order = Order::new(root, &entries, &pages)?;
    let words = WindowWords::of(root, code)?;
    let names = pieces::stencil_names(root);
    let mut held = Held::new(root, code);
    let mut met = Met::new();
    let mut text = head(code);
    let mut count = 0usize;
    for (n, entry) in entries.iter().enumerate() {
        let files = order.with_words(entry, &chosen.files(entry));
        if files.is_empty() {
            continue;
        }
        let mut lacking = Vec::new();
        for file in &files {
            if held.translation(entry, file)?.is_none() {
                lacking.push(*file);
            }
        }
        let Some(first) = lacking.first() else { continue };
        let mut note = note(entry);
        if let Some(said) = elsewhere(entry, &files, &order, &mut held)? {
            note.push_str(&said);
        }
        if let Some(said) = changed(entry, first, &order, &mut held, &mut met)? {
            note.push_str(&said);
        }
        text.push_str(&format!("{}\t{}\t{}\t{}\n", n + 1, entry.kind, escape(&entry.english), escape(note.trim_start())));
        if entry.area == Area::Help {
            for term in window_terms(&entry.english) {
                text.push_str(&window_lines(&term, &words, &names));
            }
        }
        count += 1;
    }
    std::fs::write(out, text).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(format!("i18n sheet: {code} lacks {count} pieces; written to {}", out.display()))
}

/// The comment lines of one name that a piece says: a line for each word the window has for it, with the context and a file of each place that says it, and a
/// line for a name that the window shows in English. No line when the window has no word.
fn window_lines(term: &str, words: &WindowWords, names: &BTreeSet<String>) -> String {
    let mut text = String::new();
    for (word, places) in words.said(term) {
        text.push_str(&format!("# window: {} = {} [{}]\n", escape(term), escape(word), said_at(&places)));
    }
    if !text.is_empty() && names.contains(term) {
        let term = escape(term);
        text.push_str(&format!("# window: {term} is also the name of a stencil, which the window shows in English\n"));
    }
    text
}

/// The places of one word: the context of each and its first file.
fn said_at(places: &[&Place]) -> String {
    let mut out: Vec<String> = places.iter().take(MOST_PLACES).map(|place| said_in(place)).collect();
    if let Some(more) = places.len().checked_sub(MOST_PLACES).filter(|more| *more > 0) {
        out.push(format!("and {more} more"));
    }
    out.join("; ")
}

fn said_in(place: &Place) -> String {
    let context = if place.context.is_empty() { "no context" } else { &place.context };
    let mut files = place.files.split_whitespace();
    let Some(first) = files.next() else { return context.to_owned() };
    match files.count() {
        0 => format!("{context}: {first}"),
        more => format!("{context}: {first} (+{more})"),
    }
}

/// The names of the window that a piece says: its bold words and the words of its links to a control or a command.
pub fn window_terms(english: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut found = Vec::new();
    collect(&md::parse_inlines(english, 0, &mut problems), &mut found);
    let mut seen = BTreeSet::new();
    found.retain(|term| seen.insert(term.clone()));
    found
}

fn collect(spans: &[Span], found: &mut Vec<String>) {
    for span in spans {
        match span {
            Span::Strong(inner) => {
                found.push(plain(inner));
                collect(inner, found);
            }
            Span::Link { target: Target::Control(_) | Target::Command(_), text } => found.push(plain(text)),
            Span::Em(inner) => collect(inner, found),
            Span::Link { text, .. } => collect(text, found),
            Span::Text(_) | Span::Code(_) => {}
        }
    }
}

fn plain(spans: &[Span]) -> String {
    crate::pages::help::site_html::words(spans)
}

/// What the translator must know of the piece from its kind.
fn note(entry: &Entry) -> String {
    let (least, most) = DESCRIPTION_WIDTHS;
    match entry.kind.as_str() {
        "title" | "seo_title" if entry.area == Area::Help => format!("at most {TITLE_WIDTH} width units with \" · DiaCraft\""),
        "title" => format!("at most {TITLE_WIDTH} width units"),
        "description" => format!("{least} to {most} width units"),
        _ => String::new(),
    }
}

/// The translation that another of the files that hold the piece has, where it is words and no name.
fn elsewhere(entry: &Entry, files: &[&str], order: &Order<'_>, held: &mut Held<'_>) -> Result<Option<String>, String> {
    let all: Vec<&str> = entry.files.iter().map(String::as_str).collect();
    for file in order.with_words(entry, &all) {
        if files.contains(&file) && held.translation(entry, file)?.is_none() {
            continue;
        }
        if let Some(found) = held.translation(entry, file)? {
            return Ok(Some(format!(" translated in {file}: {found}")));
        }
    }
    Ok(None)
}

/// The old English and the old translation of a piece that changed, from the catalog `file`.
fn changed(entry: &Entry, file: &str, order: &Order<'_>, held: &mut Held<'_>, met: &mut Met) -> Result<Option<String>, String> {
    let found = match met.entry((entry.area == Area::Help, file.to_owned())) {
        Slot::Occupied(slot) => slot.into_mut(),
        Slot::Vacant(slot) => slot.insert(pieces::differences(&order.pieces(entry.area, file), held.rows(entry.area, file)?)),
    };
    let wanted = Piece { context: entry.context.clone(), english: entry.english.clone() };
    Ok(found
        .changed
        .iter()
        .find(|(piece, _)| *piece == wanted)
        .map(|(_, row)| format!(" changed from: {} old translation: {}", row.english, row.translation)))
}

/// The comment lines that say how to answer.
fn head(code: &str) -> String {
    format!(
        "# The work sheet of the help and of the website in `{code}`: the pieces that its catalogs lack.\n\
         # A line is: number, kind, English, note, separated by tabs.\n\
         # A line `# window:` says a word that the window has for a name in the piece above it, and in brackets the contexts and files where it says that word.\n\
         # The same English can stand for two things: take the word of the place that the piece speaks of, and keep a name that the window shows in English.\n\
         # Answer with lines number<TAB>translation in a file of your own, and give it to `cargo xtask i18n fill {code} FILE --help` (or `--site`).\n\
         # Keep every link, key and code span of the English text, and each placeholder such as {{a1}}…{{/a1}}. A translation takes the escapes \\n, \\t and \\\\.\n\
         # A number is the place of the piece: make the sheet again after a topic or a page changes.\n"
    )
}
