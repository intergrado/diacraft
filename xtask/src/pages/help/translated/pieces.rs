//! The pieces of a topic that take a translation, the rows of a catalog, and how the two meet.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use diacraft_help::catalog::segments;
use diacraft_help::tables::{split_tsv_row, unescape};
use diacraft_help::{Block, Span, Target, Topic, md, parse};

use crate::generators::stencils::{INDEX, listing};
use crate::pages::help::check;

/// A piece of a topic that takes a translation: what it is (a context of the catalogs) and its English.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Piece {
    pub context: String,
    pub english: String,
}

/// A row of a catalog that could be read, and the line it is on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub line: usize,
    pub context: String,
    pub english: String,
    pub translation: String,
}

/// How the pieces of a topic and the rows of its catalog meet where they do not fit each other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Differences {
    /// The pieces whose English changed: the new piece, and the row that still has the old one. They stand at the same place of the topic.
    pub changed: Vec<(Piece, Row)>,
    /// The pieces that have no row and no changed row.
    pub new: Vec<Piece>,
    /// The rows that have no piece and no changed piece.
    pub stale: Vec<Row>,
}

/// The topics of the help tree of the repository at `root`, by id, as the program reads them.
pub fn topics(root: &Path) -> Result<BTreeMap<String, Topic>, String> {
    let tree = check::read_tree(root)?;
    Ok(tree.topics.iter().filter_map(|(_, text)| parse(text).ok()).map(|parsed| (parsed.topic.header.id.clone(), parsed.topic)).collect())
}

/// The pieces of a topic, each once, in the order of the topic.
pub fn of(topic: &Topic) -> Vec<Piece> {
    let mut seen = BTreeSet::new();
    segments(topic)
        .into_iter()
        .map(|segment| Piece { context: segment.context.to_owned(), english: segment.source })
        .filter(|piece| seen.insert(piece.clone()))
        .collect()
}

/// The rows of the catalog `text` that have three columns that can be read.
pub fn rows(text: &str) -> Vec<Row> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|(n, line)| {
            let columns = split_tsv_row(line);
            let [context, english, translation] = columns.as_slice() else { return None };
            Some(Row { line: n + 1, context: (*context).to_owned(), english: unescape(english)?, translation: unescape(translation)? })
        })
        .collect()
}

/// Where the `pieces` of a topic and the `rows` of its catalog do not fit: a row whose English is in no piece is put together with a piece that has no row when
/// the two have the same context and stand between the same rows that fit.
pub fn differences(pieces: &[Piece], rows: &[Row]) -> Differences {
    let places: BTreeMap<(&str, &str), usize> =
        pieces.iter().enumerate().map(|(n, piece)| ((piece.context.as_str(), piece.english.as_str()), n)).collect();
    let fits: Vec<Option<usize>> = rows.iter().map(|row| places.get(&(row.context.as_str(), row.english.as_str())).copied()).collect();
    let taken: BTreeSet<usize> = fits.iter().flatten().copied().collect();
    let mut open: Vec<usize> = (0..pieces.len()).filter(|n| !taken.contains(n)).collect();
    let mut out = Differences::default();
    for (at, row) in rows.iter().enumerate() {
        if fits.get(at).copied().flatten().is_some() {
            continue;
        }
        let after = fits.get(..at).unwrap_or_default().iter().flatten().max().copied();
        let before = fits.get(at + 1..).unwrap_or_default().iter().flatten().min().copied();
        let pair = open.iter().position(|&n| {
            after.is_none_or(|after| n > after)
                && before.is_none_or(|before| n < before)
                && pieces.get(n).is_some_and(|piece| piece.context == row.context)
        });
        match pair.and_then(|pair| pieces.get(open.remove(pair))) {
            Some(piece) => out.changed.push((piece.clone(), row.clone())),
            None => out.stale.push(row.clone()),
        }
    }
    out.new = open.into_iter().filter_map(|n| pieces.get(n).cloned()).collect();
    out
}

/// The titles of the built-in stencils, which are names: none when the repository has no index of them.
pub fn stencil_names(root: &Path) -> BTreeSet<String> {
    listing::read(&root.join(INDEX)).map(|listed| listed.into_iter().map(|stencil| stencil.title).collect()).unwrap_or_default()
}

/// Whether the `piece` of `topic` holds only names ([`names_only`]). A title or a heading in the words of a stencil's name is that name over the shapes of a stencil alone.
/// Anywhere else it says what the text under it is about, such as "Resources", and is translated.
pub fn is_names(topic: &Topic, piece: &Piece, stencils: &BTreeSet<String>) -> bool {
    let heads = matches!(piece.context.as_str(), "title" | "seo_title" | "heading");
    if heads && !stands_over_shapes(topic, &piece.english) {
        return names_only(&piece.english, &BTreeSet::new());
    }
    names_only(&piece.english, stencils)
}

/// Whether a piece holds only names, which every language says as the English does: a code span, a file type, a row of names of stencils. `stencils` are those names.
pub fn names_only(english: &str, stencils: &BTreeSet<String>) -> bool {
    let mut problems = Vec::new();
    let mut words = String::new();
    visible(&md::parse_inlines(english, 0, &mut problems), &mut words);
    words.split([',', ';', '·', '/']).map(str::trim).all(|item| stencils.contains(item) || item.split_whitespace().all(is_name))
}

/// Whether each heading of `topic` with the words `english` has the shapes of a stencil under it, before the next heading. No heading with these words has none.
fn stands_over_shapes(topic: &Topic, english: &str) -> bool {
    let blocks = &topic.doc.blocks;
    let mut met = false;
    for (at, block) in blocks.iter().enumerate() {
        if !matches!(block, Block::Heading { text, .. } if text.source == english) {
            continue;
        }
        let mut under = blocks.iter().skip(at + 1).take_while(|block| !matches!(block, Block::Heading { .. }));
        if !under.any(|block| matches!(block, Block::Shapes { .. })) {
            return false;
        }
        met = true;
    }
    met
}

/// The words of `spans` that a translator would read: code spans are not, nor the words of a link to a stencil, which are the stencil's name.
fn visible(spans: &[Span], out: &mut String) {
    for span in spans {
        match span {
            Span::Text(text) => out.push_str(text),
            Span::Code(_) | Span::Link { target: Target::Stencil(_), .. } => {}
            Span::Strong(inner) | Span::Em(inner) => visible(inner, out),
            Span::Link { text, .. } => visible(text, out),
        }
    }
}

/// Whether a word is a name: a file type such as `.svg` or `SVG`, or a word with no letter.
fn is_name(word: &str) -> bool {
    let word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '.');
    let abbreviation = word.len() <= 5 && word.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    word.starts_with('.') || !word.chars().any(char::is_alphabetic) || abbreviation
}
