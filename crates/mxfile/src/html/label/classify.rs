//! What a tag's name says of an element (the table of S-R25).

use super::el::El;

/// How an element that is dropped is skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    /// It has no content: its tag is all there is.
    Void,
    /// Its content is text, to the end tag of its name: `script`, `style`, `iframe`, `textarea`.
    Raw,
    /// Its content is markup, to the end tag that closes it, elements of its own name inside it counted.
    Nested,
}

/// An element that is dropped with what is inside it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Dropping {
    pub(super) name: &'static str,
    pub(super) mode: Mode,
    /// Whether it is counted in `drawio_label_content_dropped`.
    pub(super) counted: bool,
}

/// What a tag's name says.
pub(super) enum Class {
    Kept(El),
    Br,
    Hr,
    Drop(Dropping),
    Other,
}

impl Dropping {
    /// Whether what is dropped is a picture.
    pub(super) fn is_picture(self) -> bool {
        matches!(self.name, "img" | "svg" | "object" | "embed" | "canvas")
    }
}

/// What `name` (as written, in any case) is.
pub(super) fn classify(name: &str) -> Class {
    let mut buf = [0u8; 10];
    let Some(dst) = buf.get_mut(..name.len()) else { return Class::Other };
    for (d, s) in dst.iter_mut().zip(name.bytes()) {
        *d = s.to_ascii_lowercase();
    }
    let Ok(lower) = std::str::from_utf8(dst) else { return Class::Other };
    match lower {
        "br" => Class::Br,
        "hr" => Class::Hr,
        _ => kept(lower).map_or_else(|| dropped_of(lower), Class::Kept),
    }
}

/// The level of a heading tag `h1` to `h6`, and 0 for any other name.
pub(super) fn heading_level(name: &str) -> usize {
    match name.as_bytes() {
        [b'h' | b'H', digit @ b'1'..=b'6'] => usize::from(digit.saturating_sub(b'0')),
        _ => 0,
    }
}

/// The element that is followed.
fn kept(lower: &str) -> Option<El> {
    Some(match lower {
        "b" => El::B,
        "strong" => El::Strong,
        "i" => El::I,
        "em" => El::Em,
        "u" => El::U,
        "ins" => El::Ins,
        "s" => El::S,
        "strike" => El::Strike,
        "del" => El::Del,
        "sub" => El::Sub,
        "sup" => El::Sup,
        "font" => El::Font,
        "span" => El::Span,
        "a" => El::A,
        "code" => El::Code,
        "tt" => El::Tt,
        "samp" => El::Samp,
        "kbd" => El::Kbd,
        "small" => El::Small,
        "big" => El::Big,
        "div" => El::Div,
        "p" => El::P,
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => El::Heading,
        "blockquote" => El::Blockquote,
        "figure" => El::Figure,
        "center" => El::Center,
        "pre" => El::Pre,
        "ul" | "menu" | "dir" => El::Ul,
        "ol" => El::Ol,
        "li" => El::Li,
        "dl" => El::Dl,
        "dt" => El::Dt,
        "dd" => El::Dd,
        "table" => El::Table,
        "thead" | "tbody" | "tfoot" => El::Section,
        "tr" => El::Tr,
        "td" | "th" => El::Cell,
        "address" | "article" | "aside" | "details" | "figcaption" | "footer" | "header" | "main" | "nav" | "section" | "summary" => El::Block,
        _ => return None,
    })
}

/// An element that is dropped, or one that is not named.
fn dropped_of(lower: &str) -> Class {
    let (name, mode, counted) = match lower {
        "script" => ("script", Mode::Raw, false),
        "style" => ("style", Mode::Raw, false),
        "template" => ("template", Mode::Nested, false),
        "noscript" => ("noscript", Mode::Nested, false),
        "img" => ("img", Mode::Void, true),
        "input" => ("input", Mode::Void, true),
        "embed" => ("embed", Mode::Void, true),
        "svg" => ("svg", Mode::Nested, true),
        "math" => ("math", Mode::Nested, true),
        "iframe" => ("iframe", Mode::Raw, true),
        "object" => ("object", Mode::Nested, true),
        "video" => ("video", Mode::Nested, true),
        "audio" => ("audio", Mode::Nested, true),
        "canvas" => ("canvas", Mode::Nested, true),
        "form" => ("form", Mode::Nested, true),
        "button" => ("button", Mode::Nested, true),
        "select" => ("select", Mode::Nested, true),
        "textarea" => ("textarea", Mode::Raw, true),
        _ => return Class::Other,
    };
    Class::Drop(Dropping { name, mode, counted })
}
