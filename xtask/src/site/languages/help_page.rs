//! A page of the help in a language: the help's generator makes it from the translated topic, and here its header, its footer and its closing band take the
//! words of the language's shared catalog, and its links go to the language's own pages.

use std::collections::BTreeMap;

use roxmltree::{Document, ParsingOptions};

use super::Languages;
use super::addresses::Addresses;
use super::edits::Edits;
use super::lines;
use super::page::put;
use super::pieces::words_of_help;
use super::segments::{Piece, Segments};
use crate::site::settings::Settings;

impl Languages {
    /// The page `source` of the site, as the help made it, with the words and the links of the language whose folder it is in; an English page as it is.
    /// `english` are the English pages there are, by name.
    pub(in crate::site) fn translate_help_page(
        &self,
        settings: &Settings,
        english: &BTreeMap<String, String>,
        source: &str,
        name: &str,
    ) -> Result<String, String> {
        let Some((language, rest)) = self.of(name) else { return Ok(source.to_owned()) };
        let source = lines::strip(source);
        let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
        let doc = Document::parse_with_options(&source, options).map_err(|e| format!("{name}: {e}"))?;
        let mut edits = Edits::default();
        Addresses { language, english, settings, name: rest }.edit(&doc, &source, &mut edits);
        let segments = Segments::of(&doc, &source);
        for &(at, said) in &segments.legal {
            if !said {
                edits.insert(at, " lang=\"en\"");
            }
        }
        // The head's and the main part's words are the topic's; a page that the help did not make, the changelog for What's New, is translated whole.
        let main = if source.contains(xtask::pages::help::site::MARK) { words_of_help(&source) } else { 0..0 };
        // The attributes first: the placeholders of a run of text stand for elements that hold them.
        let attributes = segments.pieces.iter().filter(|piece| piece.template.is_none());
        let texts = segments.pieces.iter().filter(|piece| piece.template.is_some());
        for piece in attributes.chain(texts).filter(|piece: &&Piece| !main.contains(&piece.range.start)) {
            if let Some((_, words)) = language.word(rest, "", &piece.english) {
                put(name, piece, words, &source, &mut edits)?;
            }
        }
        Ok(edits.apply(&source))
    }
}
