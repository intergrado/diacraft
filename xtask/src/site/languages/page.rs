//! One page of a language, made from the English page as `--write` keeps it.

use std::collections::{BTreeMap, BTreeSet};

use roxmltree::{Document, ParsingOptions};
use xtask::code::i18n::width::{DESCRIPTION_WIDTHS, TITLE_WIDTH, width_units};

use super::Languages;
use super::addresses::Addresses;
use super::edits::Edits;
use super::language::Language;
use super::lines::{self, Decoration};
use super::segments::{Field, Piece, Segments};
use super::template::escape;
use crate::site::seo;
use crate::site::settings::Settings;

/// The sentence a page of a language has above the sections of older releases that it shows in English.
pub(super) const OLDER_IN_ENGLISH: &str = "Older versions are listed in English.";

/// What a page of a language is made from.
pub(super) struct Page<'a> {
    pub(super) languages: &'a Languages,
    pub(super) language: &'a Language,
    pub(super) settings: &'a Settings,
    /// The English pages there are, by name.
    pub(super) english: &'a BTreeMap<String, String>,
    /// The English page's name.
    pub(super) name: &'a str,
}

/// A page of a language, and what was found in making it.
#[derive(Default)]
pub(super) struct Made {
    pub(super) html: String,
    /// The pieces that have no row and show in English, in the order of the page: where each is, and the release section it is in.
    pub(super) missing: Vec<(usize, Option<usize>, String)>,
    /// The rows that gave a piece its words: whether the shared catalog's, and the piece's English.
    pub(super) used: Vec<(bool, String)>,
}

impl Page<'_> {
    /// The page of the language, from the English page `source`.
    pub(super) fn make(&self, source: &str) -> Result<Made, String> {
        let source = lines::strip(source);
        let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
        let doc = Document::parse_with_options(&source, options).map_err(|e| format!("{}: {e}", self.name))?;
        let mut edits = Edits::default();
        self.head(&doc, &mut edits)?;
        Addresses { language: self.language, english: self.english, settings: self.settings, name: self.name }.edit(&doc, &source, &mut edits);
        let segments = Segments::of(&doc, &source);
        for &(at, said) in &segments.legal {
            if !said {
                edits.insert(at, " lang=\"en\"");
            }
        }
        let mut made = Made::default();
        let english = self.english_sections(&segments);
        // The attributes first: the placeholders of a run of text stand for elements that hold them.
        let attributes = segments.pieces.iter().filter(|piece| piece.template.is_none());
        for piece in attributes.chain(segments.pieces.iter().filter(|piece| piece.template.is_some())) {
            if !piece.section.is_some_and(|at| english.contains(&at)) {
                self.piece(piece, &source, &mut edits, &mut made)?;
            }
        }
        self.mark_english(&segments, &english, &source, &mut edits);
        made.missing.sort_by_key(|(at, _, _)| *at);
        let body = edits.apply(&source);
        let url = format!("{}/{}/{}", self.settings.domain, self.language.code(), lines::route(self.name));
        let page = seo::render(&body, self.settings, self.name, &url)?;
        let decoration = Decoration {
            languages: self.languages,
            settings: self.settings,
            name: self.name,
            current: Some(self.language),
            behind: !made.missing.is_empty(),
        };
        made.html = lines::decorate(&page, &decoration);
        Ok(made)
    }

    /// The root says the language and that the tool made the page; the page's own address is the language's.
    fn head(&self, doc: &Document<'_>, edits: &mut Edits) -> Result<(), String> {
        let root = doc.root_element();
        let lang = root.attributes().find(|attribute| attribute.name() == "lang");
        let lang = lang.ok_or_else(|| format!("{}: <html> has no lang", self.name))?;
        edits.replace(lang.range(), format!("lang=\"{}\" dir=\"ltr\" data-translated=\"\"", self.language.tag()));
        let url = format!("{}/{}/{}", self.settings.domain, self.language.code(), lines::route(self.name));
        for node in doc.descendants().filter(|node| node.is_element()) {
            let holds = match node.tag_name().name() {
                "link" if node.attribute("rel") == Some("canonical") => "href",
                "meta" if node.attribute("property") == Some("og:url") => "content",
                _ => continue,
            };
            if let Some(value) = node.attributes().find(|attribute| attribute.name() == holds) {
                edits.replace(value.range_value(), url.as_str());
            }
        }
        Ok(())
    }

    /// Puts the words of one piece in its place, or notes that there are none.
    fn piece(&self, piece: &Piece, source: &str, edits: &mut Edits, made: &mut Made) -> Result<(), String> {
        let Some((shared, words)) = self.language.word(self.name, "", &piece.english) else {
            made.missing.push((piece.range.start, piece.section, piece.english.clone()));
            return Ok(());
        };
        put(&format!("{}/{}", self.language.code(), self.name), piece, words, source, edits)?;
        made.used.push((shared, piece.english.clone()));
        Ok(())
    }

    /// The sections of older releases that stay English, by their places: those with a piece that has no word of the language. A heading that an older section shares
    /// with the newest one, or with the shared catalog, is no translation of the section.
    fn english_sections(&self, segments: &Segments) -> BTreeSet<usize> {
        let lacking = segments.pieces.iter().filter(|piece| self.language.word(self.name, "", &piece.english).is_none());
        lacking.filter_map(|piece| piece.section.filter(|&at| at > 0)).collect()
    }

    /// Says in the markup of each of the sections `english` that it is English, and has one sentence above the first.
    fn mark_english(&self, segments: &Segments, english: &BTreeSet<usize>, source: &str, edits: &mut Edits) {
        let mut said = false;
        for &at in english {
            let Some(section) = segments.sections.get(at) else { continue };
            edits.insert(section.start.saturating_add("<section".len()), " lang=\"en\"");
            if !said {
                said = true;
                let line = source.get(..section.start).and_then(|before| before.rfind('\n')).map_or(0, |end| end.saturating_add(1));
                let indent = source.get(line..section.start).unwrap_or_default();
                let words = lines::tool_word(self.language, OLDER_IN_ENGLISH);
                let tag = self.language.tag();
                edits.insert(line, format!("{indent}<p class=\"kept-english\" data-generated=\"i18n\" lang=\"{tag}\">{}</p>\n", escape(words)));
            }
        }
    }
}

/// Puts the `words` of a piece in its place in the page `at`, as its markup takes them.
pub(super) fn put(at: &str, piece: &Piece, words: &str, source: &str, edits: &mut Edits) -> Result<(), String> {
    let filled = match &piece.template {
        None => escape(words),
        Some(template) => {
            template.fill(words, |range| edits.slice(source, range)).map_err(|why| format!("{at}: {why} (English: {})", piece.english))?
        }
    };
    width(at, piece.field, words)?;
    edits.replace(piece.range.clone(), filled);
    Ok(())
}

/// A translated title or description is of a width that a result of a search shows whole, as the English ones are.
fn width(at: &str, field: Field, words: &str) -> Result<(), String> {
    let units = width_units(words);
    let (least, most) = DESCRIPTION_WIDTHS;
    match field {
        Field::Title if units > TITLE_WIDTH => Err(format!("{at}: the title is {units} width units wide, over {TITLE_WIDTH}: {words}")),
        Field::Description if !(least..=most).contains(&units) => {
            Err(format!("{at}: the description is {units} width units wide, not {least} to {most}: {words}"))
        }
        _ => Ok(()),
    }
}
