//! The scene inside a picture that shows it: where a PNG or an SVG carries it, and what it unpacks to.
//!
//! A picture without a scene is `None` from [`find`]. One whose carrier is there and cannot be read is found, and [`Picture::decode`] refuses it.
use std::borrow::Cow;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_container::{Work, inflate, png_text};

use crate::scene::last_keys::LastKeys;
use crate::write::carrier::{MAX_PICTURE_BYTES, SCENE_TYPE};
use crate::{ErrorKind, Form, ImportError, Limits};

/// The class of the refusal of a scene that is there in the picture, and is damaged or cut short.
pub const DAMAGED: &str = "scenejson_picture_damaged";

/// The keys of the envelope that are read.
const ENVELOPE: &[&str] = &["encoding", "compressed", "encoded"];

const SVG_TYPE: &[u8; 44] = b"payload-type:application/vnd.excalidraw+json";
const SVG_VERSION: &[u8; 21] = b"<!-- payload-version:";
const SVG_START: &[u8; 22] = b"<!-- payload-start -->";
const SVG_END: &[u8; 20] = b"<!-- payload-end -->";

/// What a picture carries, as its file holds it. It is empty when the carrier is cut short or its checksum is wrong, and no scene is.
#[derive(Debug, Clone, Copy)]
pub enum Picture<'a> {
    /// The text of a PNG's chunk, one byte to a character.
    Png(&'a [u8]),
    /// The Base64 text of an SVG, whose bytes are one character each.
    Svg(&'a [u8]),
    /// The Base64 text of an SVG of the first version, whose bytes are UTF-8.
    LegacySvg(&'a [u8]),
}

impl Picture<'_> {
    /// The kind of the picture: `png` or `svg`.
    pub fn form(self) -> &'static str {
        match self {
            Self::Png(_) => "png",
            Self::Svg(_) | Self::LegacySvg(_) => "svg",
        }
    }

    /// The JSON of the scene. The caps of a scene file hold for what the picture carries and for what it unpacks to, and the live memory for both.
    pub fn decode(self, limits: &Limits) -> Result<Vec<u8>, ImportError> {
        let cap = limits.max_file_bytes.min(64 << 20);
        let size = match self {
            Self::Png(text) => text.len(),
            Self::Svg(text) | Self::LegacySvg(text) => text.len() / 4 * 3,
        };
        if size > cap {
            return Err(too_large());
        }
        // At most three times the text is held: a Base64 text without its blanks and its bytes, or the text and its two-byte letters.
        if size as u64 > limits.live_bytes() / 3 {
            return Err(ImportError::live_memory());
        }
        let text = match self {
            Self::Png(text) => Cow::Borrowed(text),
            Self::Svg(text) | Self::LegacySvg(text) => Cow::Owned(unbased(text)?),
        };
        let keys = LastKeys::of(ENVELOPE, &text).map_err(|_| damaged())?;
        let scene = match keys.value(&text, "encoded") {
            // An older picture carries the scene itself.
            None => plain(text)?,
            Some(encoded) => {
                if keys.value(&text, "encoding") != Some(br#""bstring""#) {
                    return Err(damaged());
                }
                let bytes = letters(encoded, matches!(self, Self::LegacySvg(_)))?;
                if keys.value(&text, "compressed") == Some(b"true") {
                    drop(text);
                    inflated(&bytes, cap, limits.live_bytes())?
                } else {
                    bytes
                }
            }
        };
        if crate::sniff(&scene) == Some(Form::Scene) { Ok(scene) } else { Err(damaged()) }
    }
}

/// The scene that `bytes`, a PNG or an SVG, carries.
pub fn find(bytes: &[u8]) -> Option<Picture<'_>> {
    if bytes.len() > MAX_PICTURE_BYTES {
        return None;
    }
    if bytes.starts_with(b"\x89PNG") {
        return png_text::first(bytes, SCENE_TYPE.as_bytes()).map(Picture::Png);
    }
    // The comments count wherever they stand: the source editor has put them in `metadata` and straight in the root.
    after(bytes, SVG_TYPE)?;
    // A text that names the type and starts no payload is a picture of its own.
    let rest = after(bytes, SVG_START)?;
    let text = rest.array_windows().position(|w| w == SVG_END).and_then(|end| rest.get(..end)).unwrap_or_default().trim_ascii();
    let legacy = after(bytes, SVG_VERSION).is_none_or(|version| version.starts_with(b"1 -->"));
    Some(if legacy { Picture::LegacySvg(text) } else { Picture::Svg(text) })
}

/// The refusal of a scene that is there in the picture, and is damaged or cut short.
pub fn damaged() -> ImportError {
    ImportError::new(
        ErrorKind::Malformed,
        DAMAGED,
        "the scene inside the picture is damaged or cut short; the picture itself can be inserted into a drawing",
    )
}

fn too_large() -> ImportError {
    ImportError::new(ErrorKind::TooLarge, "scenejson_too_large", "the scene exceeds the input byte limit")
}

/// What follows the first `mark` in `text`.
fn after<'a, const N: usize>(text: &'a [u8], mark: &[u8; N]) -> Option<&'a [u8]> {
    text.array_windows().position(|w| w == mark).and_then(|at| text.get(at + N..))
}

/// Room for `size` bytes, or the refusal for memory.
fn room_for(size: usize) -> Result<Vec<u8>, ImportError> {
    let mut out = Vec::new();
    out.try_reserve_exact(size).map_err(|_| ImportError::live_memory())?;
    Ok(out)
}

/// The bytes of a Base64 text, whatever blanks and line ends it is broken by.
fn unbased(text: &[u8]) -> Result<Vec<u8>, ImportError> {
    let mut whole = room_for(text.len())?;
    whole.extend(text.iter().filter(|b| !b.is_ascii_whitespace()));
    let size = base64::decoded_len_estimate(whole.len());
    let mut out = room_for(size)?;
    out.resize(size, 0);
    let made = STANDARD.decode_slice(&whole, &mut out).map_err(|_| damaged())?;
    out.truncate(made);
    Ok(out)
}

/// A scene's own text: UTF-8, or one byte to a character when it is no UTF-8.
fn plain(text: Cow<'_, [u8]>) -> Result<Vec<u8>, ImportError> {
    if std::str::from_utf8(&text).is_ok() {
        return match text {
            Cow::Owned(text) => Ok(text),
            Cow::Borrowed(text) => {
                let mut out = room_for(text.len())?;
                out.extend_from_slice(text);
                Ok(out)
            }
        };
    }
    let mut out = room_for(text.len().saturating_mul(2))?;
    for &byte in text.iter() {
        out.extend_from_slice(char::from(byte).encode_utf8(&mut [0; 2]).as_bytes());
    }
    Ok(out)
}

/// The bytes that `raw`, a JSON string, holds one to a character. The text around it is UTF-8, or one byte to a character.
fn letters(raw: &[u8], utf8: bool) -> Result<Vec<u8>, ImportError> {
    let text = raw.strip_prefix(b"\"").and_then(|text| text.strip_suffix(b"\"")).ok_or_else(damaged)?;
    let mut out = room_for(text.len())?;
    let mut rest = text.iter().copied();
    while let Some(byte) = rest.next() {
        let letter = match byte {
            b'\\' => escaped(&mut rest),
            // The two bytes of a character from U+0080 to U+00FF; one past it stands for no byte.
            0xC2 | 0xC3 if utf8 => rest.next().filter(|low| low & 0xC0 == 0x80).map(|low| (byte & 3) << 6 | low & 0x3F),
            0x80.. if utf8 => None,
            _ => Some(byte),
        };
        out.push(letter.ok_or_else(damaged)?);
    }
    Ok(out)
}

/// The byte that an escape of a JSON string stands for, past its backslash.
fn escaped(rest: &mut impl Iterator<Item = u8>) -> Option<u8> {
    match rest.next()? {
        same @ (b'"' | b'\\' | b'/') => Some(same),
        b'b' => Some(8),
        b't' => Some(b'\t'),
        b'n' => Some(b'\n'),
        b'f' => Some(12),
        b'r' => Some(b'\r'),
        b'u' => {
            let mut number = 0u16;
            for _ in 0..4 {
                number = number << 4 | u16::from(diacraft_color::hex_digit(rest.next()?)?);
            }
            u8::try_from(number).ok()
        }
        _ => None,
    }
}

/// The text packed in `bytes`, a zlib or a gzip stream, of at most `cap` bytes and within `room`.
fn inflated(bytes: &[u8], cap: usize, room: u64) -> Result<Vec<u8>, ImportError> {
    let (cap, beside) = (cap as u64, room.saturating_sub((bytes.len() + inflate::CHUNK) as u64));
    // While the text grows, up to half of it is held twice.
    let max_out = cap.min(beside / 3 * 2);
    // The caps alone hold: a page of one repeated letter packs a thousand to one, and DiaCraft writes such a picture.
    let within = inflate::Limits { max_out, ratio: None };
    let unpack = if bytes.starts_with(&[0x1F, 0x8B]) { inflate::gzip } else { inflate::zlib };
    unpack(bytes, &within, &mut Work::default()).map_err(|error| match error {
        inflate::InflateError::Damaged => damaged(),
        inflate::InflateError::TooLarge { .. } if max_out == cap => too_large(),
        _ => ImportError::live_memory(),
    })
}
