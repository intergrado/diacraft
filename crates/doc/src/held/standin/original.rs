//! A kind of picture that a PNG stands in for.

use crate::parts::shape::Media;
use std::borrow::Cow;

/// The SVG namespace.
const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// The most bytes of a text looked through for its root element.
const ROOT_HEAD_BYTES: usize = 64 * 1024;

/// The most attributes of a root element looked through for its namespace.
const ROOT_ATTRS: usize = 256;

/// A kind of picture that a PNG stands in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Original {
    Svg,
    Webp,
    Tiff,
    /// A picture in a format that nothing here draws, such as a metafile of LibreOffice's own. The page shows a placeholder, and a VSDX file, which holds no such picture, shows it too
    /// ([`Original::for_vsdx`]). An `.odg` file holds the picture alone.
    Undrawn,
}

impl Original {
    /// The media type.
    pub fn media_type(self) -> &'static str {
        match self {
            Original::Svg => "image/svg+xml",
            Original::Webp => "image/webp",
            Original::Tiff => "image/tiff",
            Original::Undrawn => "application/octet-stream",
        }
    }

    /// The extension of a file or a part of this kind.
    pub fn extension(self) -> &'static str {
        match self {
            Original::Svg => "svg",
            Original::Webp => "webp",
            Original::Tiff => "tif",
            Original::Undrawn => "bin",
        }
    }

    /// Whether the page draws such a picture from its own bytes and a VSDX file holds it as it is: the PNG that stands for it is then for an
    /// `.odg` file alone.
    pub fn drawn_from_its_bytes(self) -> bool {
        self == Original::Tiff
    }

    /// What the bytes alone say.
    pub fn of_bytes(bytes: &[u8]) -> Option<Original> {
        if is_webp(bytes) {
            Some(Original::Webp)
        } else if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
            Some(Original::Tiff)
        } else if is_svg(bytes) {
            Some(Original::Svg)
        } else {
            None
        }
    }

    /// What a picture is: by its bytes, or an SVG by the type it was given when its bytes are text of XML (an SVG whose root is not `svg` is
    /// still one a person was told they have: it is carried, and a placeholder stands in for it). Bytes of another picture format are that
    /// format whatever type is claimed.
    pub fn of_media(media: &Media) -> Option<Original> {
        Original::of_bytes(&media.bytes).or_else(|| {
            let claimed = media.content_type.split(';').next().unwrap_or_default().trim();
            (claimed.eq_ignore_ascii_case(Original::Svg.media_type()) && looks_like_xml(&media.bytes)).then_some(Original::Svg)
        })
    }

    /// What a picture of an `.odg` is to a VSDX file, which shows a PNG in its place: an SVG, a WebP, or one in a format that nothing here draws. `None` for a picture that such a file holds as it is.
    pub fn for_vsdx(media: &Media) -> Option<Original> {
        match Original::of_media(media) {
            Some(kind) => (!kind.drawn_from_its_bytes()).then_some(kind),
            None => (!is_drawn(&media.bytes)).then_some(Original::Undrawn),
        }
    }
}

/// Whether the bytes begin as a PNG, a JPEG, a GIF, a BMP, an EMF or a WMF does: the formats that a page draws and a VSDX file holds, beside a TIFF.
fn is_drawn(bytes: &[u8]) -> bool {
    let bitmap = bytes.starts_with(b"\x89PNG") || bytes.starts_with(&[0xFF, 0xD8]) || bytes.starts_with(b"GIF8") || bytes.starts_with(b"BM");
    let metafile = bytes.get(40..44) == Some(b" EMF") || matches!(bytes, [0xD7, 0xCD, 0xC6, 0x9A, ..] | [1 | 2, 0, 9, 0, ..]);
    bitmap || metafile
}

/// Whether the bytes begin a RIFF file of the form `WEBP`.
pub fn is_webp(bytes: &[u8]) -> bool {
    bytes.get(..4) == Some(b"RIFF".as_slice()) && bytes.get(8..12) == Some(b"WEBP".as_slice())
}

/// Whether the bytes are text whose root element is `svg` in the SVG namespace, or `svg` with no prefix and no namespace.
pub fn is_svg(bytes: &[u8]) -> bool {
    head(bytes).is_some_and(|text| root_is_svg(&text))
}

/// Whether the bytes could be XML text: after a byte order mark and white space, `<`.
fn looks_like_xml(bytes: &[u8]) -> bool {
    head(bytes).is_some_and(|text| text.trim_ascii_start().first() == Some(&b'<'))
}

/// The head of the bytes as UTF-8 text's bytes: as they are, or made of UTF-16 when they begin with its byte order mark. Bytes that are not XML
/// at all (a first byte other than white space and `<`) are told by that byte alone, so a walk over many pictures costs them nothing.
fn head(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    let head = bytes.get(..bytes.len().min(ROOT_HEAD_BYTES))?;
    let utf16 = |big: bool, body: &[u8]| {
        let units = body.as_chunks::<2>().0.iter().map(|&pair| if big { u16::from_be_bytes(pair) } else { u16::from_le_bytes(pair) });
        char::decode_utf16(units).map_while(Result::ok).collect::<String>().into_bytes()
    };
    match head {
        [0xFF, 0xFE, body @ ..] => Some(Cow::Owned(utf16(false, body))),
        [0xFE, 0xFF, body @ ..] => Some(Cow::Owned(utf16(true, body))),
        _ => {
            let body = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
            (body.trim_ascii_start().first() == Some(&b'<')).then_some(Cow::Borrowed(body))
        }
    }
}

/// Where `needle` first stands in `hay`.
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// What follows everything that may stand before the root of the XML text `text` (white space, the declaration, instructions, comments and a document type), and whether a
/// document type declares entities. `None` where one of these does not end. The walk is linear: each round passes what it looked through.
fn after_prolog(mut text: &[u8]) -> Option<(&[u8], bool)> {
    let mut entities = false;
    loop {
        text = text.trim_ascii_start();
        let end: &[u8] = if text.starts_with(b"<?") {
            b"?>"
        } else if text.starts_with(b"<!--") {
            b"-->"
        } else if text.starts_with(b"<!") {
            // A document type with declarations of its own ends at the bracket that closes them; an empty list may have space before the `>`.
            let at = text.iter().position(|&b| b == b'[' || b == b'>')?;
            let empty = text.get(at.saturating_add(1)..).is_some_and(|rest| rest.trim_ascii_start().first() == Some(&b']'));
            if text.get(at) == Some(&b'[') && !empty { b"]>" } else { b">" }
        } else {
            return Some((text, entities));
        };
        let at = find(text, end)?;
        entities |= text.get(..at).is_some_and(|passed| passed.starts_with(b"<!D") && find(passed, b"<!ENTITY").is_some());
        text = text.get(at.saturating_add(end.len())..)?;
    }
}

/// Whether the root element of the XML text `text` is SVG's.
fn root_is_svg(text: &[u8]) -> bool {
    let Some((text, entities)) = after_prolog(text) else { return false };
    let Some(tag) = text.strip_prefix(b"<") else { return false };
    let space_or_end = |b: &u8| b.is_ascii_whitespace() || *b == b'>' || *b == b'/';
    let at = tag.iter().position(space_or_end).unwrap_or(tag.len());
    let Some((name, mut rest)) = tag.split_at_checked(at) else { return false };
    let colon = name.iter().position(|&b| b == b':');
    let (prefix, local) = match colon {
        Some(at) => (name.get(..at).unwrap_or_default(), name.get(at.saturating_add(1)..).unwrap_or_default()),
        None => (&[][..], name),
    };
    if local != b"svg" || rest.is_empty() {
        return false;
    }
    let declaration = if prefix.is_empty() { b"xmlns".to_vec() } else { [b"xmlns:", prefix].concat() };
    for _ in 0..ROOT_ATTRS {
        rest = rest.trim_ascii_start();
        if matches!(rest.first(), None | Some(b'>' | b'/')) {
            break;
        }
        let Some(eq) = rest.iter().position(|&b| b == b'=') else { return false };
        let (attr, after) =
            (rest.get(..eq).unwrap_or_default().trim_ascii_end(), rest.get(eq.saturating_add(1)..).unwrap_or_default().trim_ascii_start());
        let Some((&quote, value)) = after.split_first().filter(|(q, _)| matches!(q, b'"' | b'\'')) else { return false };
        let Some(close) = value.iter().position(|&b| b == quote) else { return false };
        if attr == declaration.as_slice() {
            let value = value.get(..close);
            // An entity of the document type is an SVG too: the reader that opens it says why it is refused.
            let named_by_entity = entities && value.is_some_and(|value| value.starts_with(b"&"));
            return value == Some(SVG_NS.as_bytes()) || (prefix.is_empty() && value == Some(b"".as_slice())) || named_by_entity;
        }
        rest = value.get(close.saturating_add(1)..).unwrap_or_default();
    }
    // No declaration: a root with no prefix is read as SVG, a prefixed one names no namespace.
    prefix.is_empty()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/held/standin/original/tests.rs"]
mod tests;
