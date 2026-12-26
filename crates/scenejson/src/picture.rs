//! Read the scene inside a picture. Only the tagged payload is decoded. The caller still has
//! the original picture if the envelope or the scene is damaged.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_container::{
    Work, XmlLimits, inflate, png_text,
    xml::ParseOptions,
    xml_scan::{self, TagKind},
};
use serde::Deserialize;

use crate::write::carrier::{MAX_PICTURE_BYTES, SCENE_TYPE};
use crate::{Form, ImportError, Limits, ReadWork, json};

/// The scene's wrapper, borrowed from the file until the reader has reserved room.
#[derive(Debug, Clone, Copy)]
pub enum Picture<'a> {
    Png(&'a [u8]),
    Svg(&'a [u8]),
    LegacySvg(&'a [u8]),
}

#[derive(Deserialize)]
struct Envelope {
    encoding: String,
    compressed: bool,
    encoded: String,
}

impl Picture<'_> {
    pub fn form(self) -> &'static str {
        match self {
            Self::Png(_) => "png",
            Self::Svg(_) | Self::LegacySvg(_) => "svg",
        }
    }

    /// Decode the envelope within the room left beside the picture. The caller charges the
    /// resulting bytes against the scene reader's allowance for as long as it holds them.
    pub fn decode(self, limits: &Limits) -> Result<Vec<u8>, ImportError> {
        let size = match self {
            Self::Png(data) | Self::Svg(data) | Self::LegacySvg(data) => data.len(),
        };
        // At peak the decoded wrapper, its UTF-8 spelling, JSON scratch and the binary string
        // coexist. Leave room for the inflater's scratch, even on a short input.
        let peak = (size as u64).saturating_mul(8).saturating_add(256 << 10);
        if size > (64 << 20) || size as u64 > limits.max_work {
            return Err(ImportError::limit());
        }
        if peak > limits.live_bytes() {
            return Err(ImportError::live_memory());
        }
        let decoded;
        let bytes = match self {
            Self::Png(data) => data,
            Self::Svg(data) | Self::LegacySvg(data) => {
                decoded = STANDARD.decode(data).map_err(|_| ImportError::malformed())?;
                decoded.as_slice()
            }
        };
        let scene = if crate::sniff(bytes) == Some(Form::Scene) {
            if bytes.len() > limits.max_file_bytes.min(64 << 20) {
                return Err(ImportError::limit());
            }
            let mut plain = Vec::new();
            plain.try_reserve_exact(bytes.len()).map_err(|_| ImportError::live_memory())?;
            plain.extend_from_slice(bytes);
            plain
        } else {
            unpack(bytes, matches!(self, Self::LegacySvg(_)), limits, peak)?
        };
        if crate::sniff(&scene) != Some(Form::Scene) {
            return Err(ImportError::malformed());
        }
        Ok(scene)
    }
}

/// A picture with a scene marker. A malformed payload still belongs to its picture.
pub fn find(bytes: &[u8]) -> Option<Picture<'_>> {
    if bytes.len() > MAX_PICTURE_BYTES {
        return None;
    }
    if bytes.starts_with(b"\x89PNG") {
        return png_text::find(bytes, SCENE_TYPE.as_bytes()).map(Picture::Png);
    }
    if !json::clean(bytes).trim_ascii_start().starts_with(b"<") || !bytes.windows(SCENE_TYPE.len()).any(|w| w == SCENE_TYPE.as_bytes()) {
        return None;
    }
    if !bytes.split(|&b| b == b'<').skip(1).all(short_tag) {
        return None;
    }
    let options = ParseOptions { allow_external_doctype: true, ..Default::default() };
    let mut metadata = None;
    let mut found = None;
    xml_scan::scan_tags_with(bytes, &XmlLimits::default(), options, &mut Work::default(), |tag| {
        match (tag.depth, tag.kind, tag.name) {
            (0, _, "svg") => {}
            (0, _, _) => return Err(()),
            (1, TagKind::Open, "metadata") => metadata = Some(tag.end),
            (1, TagKind::Close, "metadata") => {
                if let Some(at) = metadata.take()
                    && let Some(text) = bytes.get(at..tag.start).and_then(payload)
                {
                    found = Some(if found.is_some() { Picture::Svg(&[]) } else { text });
                }
            }
            _ => {}
        }
        Ok(())
    })
    .ok()?;
    found
}

/// The XML scanner holds open element names and can copy a mismatched closing tag for an error.
/// Bound both before recognition, without limiting image data in attributes. A literal `<` inside
/// a comment or CDATA is conservatively checked too.
fn short_tag(after_open: &[u8]) -> bool {
    if matches!(after_open.first(), Some(b'!' | b'?')) {
        return true;
    }
    let closing = after_open.starts_with(b"/");
    for &byte in after_open.iter().take(1025) {
        match byte {
            b'>' => return true,
            b'\'' | b'"' => return false,
            b' ' | b'\t' | b'\r' | b'\n' if !closing => return true,
            _ => {}
        }
    }
    false
}

/// The metadata uses a sequence of XML comments followed by the Base64 payload.
fn payload(bytes: &[u8]) -> Option<Picture<'_>> {
    let rest = bytes.trim_ascii().strip_prefix(b"<!-- payload-type:")?.strip_prefix(SCENE_TYPE.as_bytes())?.strip_prefix(b" -->")?;
    let rest = rest.trim_ascii_start();
    let (legacy, content) = if let Some(v2) = rest.strip_prefix(b"<!-- payload-version:2 -->") {
        (false, v2)
    } else {
        (true, rest.strip_prefix(b"<!-- payload-version:1 -->").unwrap_or(rest))
    };
    let Some(text) = content.trim_ascii().strip_prefix(b"<!-- payload-start -->").and_then(|s| s.trim_ascii().strip_suffix(b"<!-- payload-end -->"))
    else {
        return Some(Picture::Svg(&[]));
    };
    Some(if legacy { Picture::LegacySvg(text.trim_ascii()) } else { Picture::Svg(text.trim_ascii()) })
}

/// Each Latin-1 character represents one byte, including those above 127. The JSON string
/// may escape a byte, so convert the characters back to bytes only after parsing it.
fn unpack(bytes: &[u8], utf8: bool, limits: &Limits, peak: u64) -> Result<Vec<u8>, ImportError> {
    let mut latin = String::new();
    let text = if utf8 {
        std::str::from_utf8(bytes).map_err(|_| ImportError::malformed())?
    } else {
        latin.try_reserve_exact(bytes.len().saturating_mul(2)).map_err(|_| ImportError::live_memory())?;
        latin.extend(bytes.iter().copied().map(char::from));
        latin.as_str()
    };
    let wrapper = Limits { max_file_bytes: 64 << 20, max_json_depth: limits.max_json_depth.min(8), ..limits.clone() };
    json::preflight(text.as_bytes(), &wrapper, &mut ReadWork::default())?;
    let envelope: Envelope = serde_json::from_str(text).map_err(|_| ImportError::malformed())?;
    if envelope.encoding != "bstring" {
        return Err(ImportError::malformed());
    }
    drop(latin);
    let mut packed = Vec::new();
    packed.try_reserve_exact(envelope.encoded.len()).map_err(|_| ImportError::live_memory())?;
    for ch in envelope.encoded.chars() {
        packed.push(u8::try_from(ch).map_err(|_| ImportError::malformed())?);
    }
    let cap = limits.max_file_bytes.min(64 << 20) as u64;
    if !envelope.compressed {
        return if packed.len() as u64 <= cap { Ok(packed) } else { Err(ImportError::limit()) };
    }
    let allowed = cap.min(limits.max_work);
    let max_out = allowed.min(limits.live_bytes().saturating_sub(peak));
    let within = inflate::Limits { max_out, ratio: Some((1 << 20, 512)) };
    inflate::zlib(&packed, &within, &mut Work::default()).map_err(|e| match e {
        inflate::InflateError::OutOfMemory => ImportError::live_memory(),
        inflate::InflateError::TooLarge { .. } if max_out < allowed => ImportError::live_memory(),
        inflate::InflateError::Damaged => ImportError::malformed(),
        _ => ImportError::limit(),
    })
}
