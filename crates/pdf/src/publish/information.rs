//! What a published file says of itself: its information dictionary, its XMP and its language.

use craft_pdf::write::Metadata;
use diacraft_doc::Document;
use diacraft_doc::lang::{Tag, stated_language};

use super::PublishOptions;
use super::dates::dates;

/// The longest language tag written.
const MAX_LANGUAGE: usize = 35;

/// The information of a file of `doc` with `options`. No date: the same drawing gives the same bytes. An archive file has to state its dates, which are the drawing's own, and has a title
/// whether the properties are asked for or not: the drawing's, else the name in the contents list.
pub(super) fn information(options: &PublishOptions, doc: &Document) -> Metadata {
    let mut metadata = Metadata { creator: "DiaCraft".to_owned(), producer: "DiaCraft".to_owned(), ..Metadata::default() };
    if let Some(properties) = &options.properties {
        metadata.title = held(&properties.title);
        metadata.description = held(&properties.subject);
        metadata.keywords = held(&properties.keywords).into_iter().collect();
        metadata.authors = held(&properties.author).into_iter().collect();
    }
    if options.archive {
        metadata.title = metadata.title.or_else(|| held(&doc.title)).or_else(|| held(&options.contents));
        (metadata.created, metadata.modified) = dates(&doc.props);
    }
    metadata
}

/// The language of a published `doc`: the one asked for, else the one the drawing states. Never a guess.
pub(super) fn language(asked: Option<&str>, doc: &Document) -> Option<String> {
    language_tag(asked).or_else(|| language_tag(stated_language(doc).as_ref().map(Tag::as_str)))
}

/// `language` when it looks like a language tag: letters, digits and hyphens.
fn language_tag(language: Option<&str>) -> Option<String> {
    let tag = language?;
    let right = tag.len() <= MAX_LANGUAGE && tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    (right && !tag.is_empty()).then(|| tag.to_owned())
}

/// A property as the file can hold it, without the control characters XML cannot; `None` when nothing but white space is left.
fn held(text: &str) -> Option<String> {
    let kept: String =
        text.chars().filter(|&c| matches!(c, '\t' | '\n' | '\r') || !(c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))).collect();
    (!kept.trim().is_empty()).then_some(kept)
}
