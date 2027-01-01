//! The pieces of the website that a catalog may translate, as `cargo xtask i18n` reads them: of each English page the site tool translates, of the header and
//! footer of the help's pages, and the words the tool writes itself.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use roxmltree::{Document, ParsingOptions};
use xtask::code::i18n::pages::{SitePage, SitePiece};
use xtask::pages::help::site::{MARK, is_redirect};
use xtask::pages::help::translated::language::Language;

use super::lines::{self, TOOL_CONTEXT, TOOL_WORDS};
use super::segments::{Field, Piece, Segments};

/// The name of the catalog of the words every page shares.
const COMMON: &str = "common";

/// How much of a page is read to see whether the help made it.
const HEAD_BYTES: usize = 256;

/// The pages of the website of the repository at `root` that a catalog translates, in the order of their names, then the shared ones.
pub(in crate::site) fn read(root: &Path) -> Result<Vec<SitePage>, String> {
    let folder = root.join("site");
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let languages: BTreeSet<String> = Language::all(root)?.into_iter().map(|language| language.code).collect();
    let mut pages = Vec::new();
    let mut shared: Vec<SitePiece> = Vec::new();
    for name in crate::site::inventory(&folder)? {
        let Some(stem) = name.strip_suffix(".html") else { continue };
        if name == "404.html" || name.split_once('/').is_some_and(|(first, _)| languages.contains(first)) {
            continue;
        }
        let path = folder.join(&name);
        let source = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if is_redirect(&source) || super::is_translation(&source) {
            continue;
        }
        let help = source.as_bytes().windows(MARK.len()).take(HEAD_BYTES).any(|window| window == MARK.as_bytes());
        let source = lines::strip(&source);
        let found = pieces_of(&name, &source)?;
        if help {
            // The head and the main part are the topic's, which its own catalog translates.
            let (body, main) = (source.find("<body").unwrap_or_default(), words_of_help(&source));
            shared.extend(found.into_iter().filter(|(at, _)| *at >= body && !main.contains(at)).map(|(_, piece)| piece));
        } else {
            pages.push(SitePage { name: stem.to_owned(), pieces: found.into_iter().map(|(_, piece)| piece).collect() });
        }
    }
    shared.extend(TOOL_WORDS.iter().map(|english| SitePiece { english: (*english).to_owned(), context: TOOL_CONTEXT, kind: "text", required: true }));
    let mut seen = BTreeSet::new();
    shared.retain(|piece| seen.insert((piece.context, piece.english.clone())));
    pages.push(SitePage { name: COMMON.to_owned(), pieces: shared });
    Ok(pages)
}

/// The part of a help page whose words the help's own catalogs give: its main part, up to the closing band.
pub(super) fn words_of_help(source: &str) -> std::ops::Range<usize> {
    let Some(start) = source.find("<main id=\"main\">") else { return 0..0 };
    let rest = source.get(start..).unwrap_or_default();
    let end = rest.find("<section class=\"closing").or_else(|| rest.find("</main>"));
    start..start.saturating_add(end.unwrap_or(rest.len()))
}

/// The pieces of the page, each with where it is.
fn pieces_of(name: &str, source: &str) -> Result<Vec<(usize, SitePiece)>, String> {
    let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
    let doc = Document::parse_with_options(source, options).map_err(|e| format!("{name}: {e}"))?;
    Ok(Segments::of(&doc, source).pieces.iter().map(|piece| (piece.range.start, site_piece(piece))).collect())
}

fn site_piece(piece: &Piece) -> SitePiece {
    let kind = match piece.field {
        Field::Title => "title",
        Field::Description => "description",
        Field::Other if piece.template.is_some() => "text",
        Field::Other => "attribute",
    };
    SitePiece { english: piece.english.clone(), context: "", kind, required: piece.section.is_none_or(|section| section == 0) }
}
