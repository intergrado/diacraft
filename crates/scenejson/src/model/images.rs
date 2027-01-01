//! Referenced embedded picture admission. No URI is fetched and no source payload survives.
use super::cells::put;
use super::crop::{self, Crop};
use super::picture_kind::PictureKind;
use crate::{
    ErrorKind, ImportError,
    geom::PageTransform,
    json,
    scene::{Element, Scene, last_keys::LastKeys, memory},
    work::Budget,
};
use diacraft_container::base64::sextet;
use diacraft_doc::{ForeignData, Media, RawAttrs, Shape, ShapeType};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

#[derive(Deserialize)]
struct File<'a> {
    #[serde(rename = "dataURL", borrow)]
    url: std::borrow::Cow<'a, str>,
    #[serde(default, rename = "mimeType", borrow)]
    mime: std::borrow::Cow<'a, str>,
}

#[derive(Default)]
struct Totals {
    pixels: u64,
    bytes: usize,
}

/// A picture taken from the scene's files.
pub(crate) struct Picture {
    media: Arc<Media>,
    natural: Natural,
}

/// A picture's size in its own pixels, when its bytes state one.
type Natural = Option<(u32, u32)>;

pub(crate) type MediaTable = BTreeMap<String, Option<Picture>>;

pub(crate) fn base64_bound(n: usize) -> Option<usize> {
    n.checked_div(4)?.checked_mul(3)
}

fn pixels() -> ImportError {
    ImportError::new(ErrorKind::TooComplex, "scenejson_image_pixels", "the scene exceeds the image pixel limit")
}

fn b64(s: &str, b: &mut Budget<'_>) -> Result<Option<Vec<u8>>, ImportError> {
    if !s.len().is_multiple_of(4) {
        return Ok(None);
    }
    let max = base64_bound(s.len()).ok_or_else(ImportError::limit)?;
    // The allocation upper bound can include two padding bytes; the exact admitted size cannot.
    let padding = if s.ends_with("==") {
        2
    } else if s.ends_with('=') {
        1
    } else {
        0
    };
    let exact = max.checked_sub(padding).ok_or_else(ImportError::malformed)?;
    if exact > b.limits.max_image_bytes.min(16 << 20) {
        return Err(ImportError::limit());
    }
    b.charge(u64::try_from(s.len()).map_err(|_| ImportError::limit())?, u64::try_from(max).map_err(|_| ImportError::limit())?.saturating_mul(3))?;
    let mut out = Vec::new();
    out.try_reserve_exact(max).map_err(|_| memory())?;
    let total = s.len() / 4;
    for (i, c) in s.as_bytes().as_chunks::<4>().0.iter().enumerate() {
        let &[a, z, y, x] = c;
        let (Some(a), Some(z)) = (sextet(a), sextet(z)) else {
            return Ok(None);
        };
        let last = i + 1 == total;
        if y == b'=' {
            if !last || x != b'=' || z & 15 != 0 {
                return Ok(None);
            }
            out.push(a << 2 | z >> 4);
            continue;
        }
        let Some(y) = sextet(y) else {
            return Ok(None);
        };
        out.push(a << 2 | z >> 4);
        out.push(z << 4 | y >> 2);
        if x == b'=' {
            if !last || y & 3 != 0 {
                return Ok(None);
            }
            continue;
        }
        let Some(x) = sextet(x) else {
            return Ok(None);
        };
        out.push(y << 6 | x);
    }
    Ok(Some(out))
}

fn dimensions(bytes: &[u8]) -> Option<(&'static str, u32, u32)> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        if bytes.len() < 33 || bytes.get(8..16)? != b"\0\0\0\rIHDR" {
            return None;
        }
        let a: [u8; 4] = bytes.get(16..20)?.try_into().ok()?;
        let z: [u8; 4] = bytes.get(20..24)?.try_into().ok()?;
        return Some(("image/png", u32::from_be_bytes(a), u32::from_be_bytes(z)));
    }
    if bytes.starts_with(&[255, 216]) {
        let mut at = 2usize;
        while at < bytes.len() {
            if *bytes.get(at)? != 255 {
                return None;
            }
            at += 1;
            while bytes.get(at) == Some(&255) {
                at += 1;
            }
            let marker = *bytes.get(at)?;
            at += 1;
            if marker == 217 || marker == 218 {
                return None;
            }
            let &[a, z] = bytes.get(at..at.checked_add(2)?)?.as_array::<2>()?;
            let len = usize::from(u16::from_be_bytes([a, z]));
            if len < 2 {
                return None;
            }
            if matches!(marker,192..=195|197..=199|201..=203|205..=207) {
                let d = bytes.get(at..at.checked_add(len)?)?;
                let h = u32::from(u16::from_be_bytes([*d.get(3)?, *d.get(4)?]));
                let w = u32::from(u16::from_be_bytes([*d.get(5)?, *d.get(6)?]));
                return Some(("image/jpeg", w, h));
            }
            at = at.checked_add(len)?;
        }
    }
    None
}

// Conservative bounds for the pinned decoder: four components, padded coefficient planes,
// row/upsampling buffers (including noncanonical component order), APP copies and output.
// A thin picture costs more than its visible pixels; each scan can revisit the padded planes.
fn admit_jpeg(bytes: &[u8], width: u32, height: u32, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let encoded = u64::try_from(bytes.len()).map_err(|_| ImportError::limit())?;
    b.charge(encoded, 0)?;
    // Raw SOS pairs conservatively include markers inside metadata; no scan is missed.
    let scans = u64::try_from(bytes.windows(2).filter(|pair| *pair == [255, 218]).count()).map_err(|_| ImportError::limit())?.max(1);
    let (work, scratch) = jpeg_decode_budget(width, height, encoded, scans).ok_or_else(ImportError::limit)?;
    b.charge(work, scratch)
}

pub(crate) fn jpeg_decode_budget(width: u32, height: u32, encoded: u64, scans: u64) -> Option<(u64, u64)> {
    let (w, h) = (u64::from(width), u64::from(height));
    let pw = w.div_ceil(32).checked_mul(32)?;
    let ph = h.div_ceil(24).checked_mul(24)?.max(h.div_ceil(32).checked_mul(32)?);
    let grid = pw.checked_mul(ph)?;
    let pixels = w.checked_mul(h)?;
    let scratch = pixels
        .checked_mul(4)
        .and_then(|n| n.checked_add(grid.checked_mul(8)?))
        .and_then(|n| n.checked_add(pw.checked_mul(2304)?))
        .and_then(|n| n.checked_add(encoded.checked_mul(5)?))
        .and_then(|n| n.checked_add(256 << 10))?;
    let work = grid.checked_mul(4).and_then(|n| n.checked_mul(scans.max(1))).and_then(|n| n.checked_add(pixels.checked_mul(16)?))?;
    Some((work, scratch))
}

fn valid(bytes: &[u8], mime: &str, dimensions: (u32, u32), b: &mut Budget<'_>) -> Result<bool, ImportError> {
    if mime == "image/png" {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_ignore_text_chunk(true);
        decoder.set_ignore_iccp_chunk(true);
        decoder.set_limits(png::Limits { bytes: usize::try_from(b.limits.max_live_bytes.min(512 << 20)).map_err(|_| ImportError::limit())? });
        let Ok(mut reader) = decoder.read_info() else {
            return Ok(false);
        };
        let Some(size) = reader.output_buffer_size() else {
            return Ok(false);
        };
        b.charge(1, u64::try_from(size).map_err(|_| ImportError::limit())?)?;
        let mut buf = Vec::new();
        buf.try_reserve_exact(size).map_err(|_| memory())?;
        buf.resize(size, 0);
        Ok(reader.next_frame(&mut buf).is_ok())
    } else {
        let options = zune_core::options::DecoderOptions::default().jpeg_set_out_colorspace(zune_core::colorspace::ColorSpace::RGBA);
        let mut decoder = zune_jpeg::JpegDecoder::new_with_options(zune_core::bytestream::ZCursor::new(bytes), options);
        if decoder.decode_headers().is_err() || decoder.dimensions() != Some((dimensions.0 as usize, dimensions.1 as usize)) {
            return Ok(false);
        }
        let expected = u64::from(dimensions.0).checked_mul(u64::from(dimensions.1)).and_then(|n| n.checked_mul(4)).ok_or_else(ImportError::limit)?;
        let expected = usize::try_from(expected).map_err(|_| ImportError::limit())?;
        if decoder.output_buffer_size() != Some(expected) {
            return Ok(false);
        }
        let mut output = Vec::new();
        output.try_reserve_exact(expected).map_err(|_| memory())?;
        output.resize(expected, 0);
        Ok(decoder.decode_into(&mut output).is_ok())
    }
}

/// The pictures the elements name, each decoded. Of an id or a field written twice the last counts, and `repeated` is set.
pub(crate) fn decode_referenced(bytes: &[u8], scene: &Scene, repeated: &mut bool, b: &mut Budget<'_>) -> Result<MediaTable, ImportError> {
    let mut referenced = BTreeSet::new();
    for e in scene.elements.iter().filter(|e| !e.deleted && e.kind == "image") {
        if let Some(id) = &e.file {
            b.charge(1, 512)?;
            referenced.insert(id.as_str());
        }
    }
    let root = LastKeys::of(&["files"], bytes)?;
    let files = match root.value(bytes, "files") {
        None | Some(b"null") => return Ok(MediaTable::new()),
        Some(files) => files,
    };
    // The last entry of each id an image names, at the place the id is first met.
    let mut entries = Vec::new();
    let mut places = BTreeMap::new();
    json::object(files, |id, range| {
        b.lookup(id.len(), referenced.len())?;
        if !referenced.contains(id) {
            return Ok(());
        }
        let raw = files.get(range).ok_or_else(ImportError::malformed)?;
        let fields = last_fields(raw, b)?;
        *repeated |= fields.repeated;
        if let Some(&at) = places.get(id) {
            *repeated = true;
            if let Some(entry) = entries.get_mut(at) {
                *entry = (id.to_owned(), raw, fields);
            }
        } else {
            b.charge(1, 1024)?;
            places.insert(id.to_owned(), entries.len());
            entries.try_reserve(1).map_err(|_| memory())?;
            entries.push((id.to_owned(), raw, fields));
        }
        Ok(())
    })?;
    let mut table = MediaTable::new();
    let mut totals = Totals::default();
    for (at, (id, raw, fields)) in entries.into_iter().enumerate() {
        let index = at.checked_add(1).ok_or_else(ImportError::limit)?;
        let picture = entry(&id, raw, &fields, index, b, &mut totals)?;
        table.insert(id, picture);
    }
    Ok(table)
}

/// The last `dataURL` and `mimeType` of an entry of `files`, each value held to its cap as it is walked.
fn last_fields(raw: &[u8], b: &Budget<'_>) -> Result<LastKeys, ImportError> {
    let mut last = LastKeys::new(&["dataURL", "mimeType"]);
    json::object(raw, |key, span| {
        if matches!(key, "dataURL" | "mimeType") {
            json::capped_string(
                raw.get(span.clone()).ok_or_else(ImportError::malformed)?,
                if key == "mimeType" { 256 } else { (b.limits.max_image_bytes.min(16 << 20) / 3 + 1).saturating_mul(4).saturating_add(64) },
            )?;
        }
        last.see(key, span);
        Ok(())
    })?;
    Ok(last)
}

fn entry(id: &str, raw: &[u8], fields: &LastKeys, index: usize, b: &mut Budget<'_>, totals: &mut Totals) -> Result<Option<Picture>, ImportError> {
    let plain;
    let raw = if fields.repeated {
        let size = u64::try_from(raw.len()).map_err(|_| ImportError::limit())?;
        b.charge(size, size)?;
        plain = fields.object(raw)?;
        plain.as_slice()
    } else {
        raw
    };
    let Ok(file) = serde_json::from_slice::<File<'_>>(raw) else {
        return Ok(None);
    };
    let Some((claimed, encoded)) = PictureKind::of_address(&file.url) else {
        return Ok(None);
    };
    let Some(data) = b64(encoded, b)? else {
        return Ok(None);
    };
    let Some((kind, natural)) = shown(claimed, &data, b, totals)? else {
        return Ok(None);
    };
    if kind != claimed || file.mime != kind.content_type() {
        b.note("image_mime_mismatch", id)?;
    }
    b.model(u64::try_from(data.len()).map_err(|_| ImportError::limit())?.saturating_add(2048))?;
    let part = format!("scene/picture{index}.{}", kind.extension());
    let media = Media { part: Arc::from(part), content_type: Arc::from(kind.content_type()), bytes: Arc::from(data) };
    Ok(Some(Picture { media: Arc::new(media), natural }))
}

/// What a picture's kind and natural size are, held to the limits, or `None` for bytes that are no picture to show. A PNG or
/// a JPEG is decoded, and is taken for what its bytes are; of the other kinds the type it was given must be borne out by its
/// first bytes.
fn shown(claimed: PictureKind, data: &[u8], b: &mut Budget<'_>, totals: &mut Totals) -> Result<Option<(PictureKind, Natural)>, ImportError> {
    if claimed == PictureKind::Svg {
        if !diacraft_doc::standin::is_svg(data) {
            return Ok(None);
        }
        // A drawing states no number of pixels: only its bytes are held to a limit.
        caps(0, 0, data.len(), totals, b)?;
        return Ok(Some((claimed, None)));
    }
    if let Some(raster) = claimed.raster() {
        let Some((w, h)) = raster.is(data).then(|| raster.size(data)).flatten() else {
            return Ok(None);
        };
        caps(w, h, data.len(), totals, b)?;
        return Ok(Some((claimed, Some((w, h)))));
    }
    let Some((mime, w, h)) = dimensions(data) else {
        return Ok(None);
    };
    if w == 0 || h == 0 {
        return Ok(None);
    }
    let count = caps(w, h, data.len(), totals, b)?;
    // Include decoder scratch before headers or pixels can allocate.
    if mime == "image/jpeg" {
        admit_jpeg(data, w, h, b)?;
    } else {
        b.charge(count.saturating_mul(16), count.checked_mul(24).and_then(|n| n.checked_add(256 << 10)).ok_or_else(ImportError::limit)?)?;
    }
    if !valid(data, mime, (w, h), b)? {
        return Ok(None);
    }
    Ok(PictureKind::of_content_type(mime).map(|kind| (kind, Some((w, h)))))
}

fn caps(w: u32, h: u32, len: usize, totals: &mut Totals, b: &Budget<'_>) -> Result<u64, ImportError> {
    let count = u64::from(w).checked_mul(u64::from(h)).ok_or_else(pixels)?;
    totals.pixels = totals.pixels.checked_add(count).ok_or_else(pixels)?;
    if count > b.limits.max_image_pixels.min(16_777_216) || totals.pixels > b.limits.max_total_image_pixels.min(67_108_864) {
        return Err(pixels());
    }
    totals.bytes = totals.bytes.checked_add(len).ok_or_else(ImportError::limit)?;
    if totals.bytes > b.limits.max_media_bytes.min(64 << 20) {
        return Err(ImportError::limit());
    }
    Ok(count)
}

pub(super) fn build(e: &Element, id: u32, place: &PageTransform, table: &MediaTable, b: &mut Budget<'_>) -> Result<Shape, ImportError> {
    let Some(picture) = e.file.as_ref().and_then(|id| table.get(id)).and_then(Option::as_ref) else {
        let mut shape = super::shapes::build(e, id, place, b)?;
        b.note("image_unavailable", &e.id)?;
        shape.text =
            Some(Arc::new(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars(Arc::from("Unavailable image"))], ..Default::default() }));
        return Ok(shape);
    };
    let mut shape = super::shapes::build(e, id, place, b)?;
    shape.kind = ShapeType::Foreign;
    shape.text = None;
    b.model(4096)?;
    let compression = PictureKind::of_content_type(&picture.media.content_type).and_then(PictureKind::compression);
    shape.foreign = Some(Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")].into_iter().chain(compression.map(|c| ("CompressionType", c)))),
        picture: Some(Arc::clone(&picture.media)),
        ..Default::default()
    }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (key, value) in [("FlipX", e.scale.first()), ("FlipY", e.scale.get(1))] {
        put(&mut sheet.cells, key, if value.copied().flatten().is_some_and(|n| n < 0.) { 1. } else { 0. }, None, b)?;
    }
    put(&mut sheet.cells, "LinePattern", 0., None, b)?;
    put(&mut sheet.cells, "FillPattern", 0., None, b)?;
    if matches!(e.opacity,crate::setting::Setting::Number(n) if (0.0..100.0).contains(&n)) {
        b.note("image_opacity_approximated", &e.id)?;
    }
    if !matches!(e.crop, crate::setting::Setting::Missing | crate::setting::Setting::Null) {
        match e.crop_rect.map_or(Crop::Unusable, |rect| Crop::of(rect, picture.natural)) {
            Crop::Whole => {}
            Crop::Part(shares) => crop::write(&mut sheet.cells, shares, [e.width / 96.0, e.height / 96.0], b)?,
            Crop::Unusable => b.note("image_crop_approximated", &e.id)?,
        }
    }
    if rounded(e) {
        b.note("image_corners_approximated", &e.id)?;
    }
    Ok(shape)
}

/// Whether the editor rounds the corners of the picture, which no picture shape here does.
fn rounded(e: &Element) -> bool {
    matches!(e.roundness, crate::setting::Setting::Object)
        && e.corner.kind.and_then(|kind| crate::paint::radius_on(e.width.min(e.height), kind, e.corner.value)).is_some_and(|r| r > 0.)
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/scenejson/src/model/images/kani_proofs.rs"]
mod kani_proofs;
