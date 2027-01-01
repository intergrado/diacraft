//! How a writer shows a picture of the drawing, the PNG that stands for an SVG or WebP one included, and the
//! EMF that stands for a StarView metafile.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, RawAttrs};

use super::model::picture_type;

/// The picture a VSDX file shows for `media`: the PNG that stands for an SVG or WebP picture (the original rides as DiaCraft's
/// data, `carry.rs`), else the picture itself. A picture of those kinds with no stand-in is written as it is, and so is a TIFF, which such a
/// file holds itself: the PNG a drawing may hold for one is an `.odg` file's.
pub(in crate::write) fn shown<'a>(doc: &'a Document, media: &'a Arc<Media>) -> &'a Arc<Media> {
    doc.stand_ins.png_for_vsdx(media).unwrap_or(media)
}

/// The attributes of a picture's `ForeignData` as a writer gives them: its `CompressionType` when it has none, and for a picture a stand-in shows, a bitmap of the PNG
/// compression, or a metafile when an EMF stands for it, whatever the drawing says.
pub fn attrs_of(doc: &Document, attrs: &RawAttrs, media: &Arc<Media>) -> RawAttrs {
    let seen = shown(doc, media);
    if Arc::ptr_eq(seen, media) {
        return with_compression(attrs, picture_type(media).1);
    }
    let (kind, compression) = if picture_type(seen).0 == ".emf" { ("EnhMetaFile", None) } else { ("Bitmap", Some("PNG")) };
    if attrs.get("ForeignType") == Some(kind) && attrs.get("CompressionType") == compression {
        return attrs.clone();
    }
    let rest = attrs.iter().filter(|(name, _)| !matches!(*name, "ForeignType" | "CompressionType"));
    let said = std::iter::once(("ForeignType", kind)).chain(compression.map(|compression| ("CompressionType", compression)));
    RawAttrs::from_pairs(said.chain(rest))
}

/// The foreign data of a shape that shows `media` as its part says it, when that is another than the drawing's: with the relationship `id` that a picture which names none was given, and with the
/// writer's attributes. A picture that names a relationship keeps the file's attributes, but for one that a stand-in shows: its part holds the PNG, whatever the file said.
pub(in crate::write) fn as_written(doc: &Document, foreign: &ForeignData, media: &Arc<Media>, id: Option<&str>) -> Option<ForeignData> {
    if id.is_none() && Arc::ptr_eq(shown(doc, media), media) {
        return None;
    }
    let attrs = attrs_of(doc, &foreign.attrs, media);
    if id.is_none() && attrs == foreign.attrs {
        return None;
    }
    let mut written = foreign.clone();
    if let Some(id) = id {
        written.rel_id = Some(Arc::from(id));
    }
    written.attrs = attrs;
    Some(written)
}

/// The content type a picture's part is given: the type the model holds for it when a reader draws a picture of that type, else the type its bytes say it has. **A type the model claims that no
/// reader draws** (a manifest row that says `application/octet-stream` of a PNG) **would leave the picture undrawn, or an object's fallback unfound** (`shape.rs`, `resolve_picture`: the part is found
/// by its type), so the bytes are believed instead.
pub(in crate::write) fn picture_content_type(media: &Media) -> String {
    let (_, by_bytes) = picture_type(media);
    if media.content_type.is_empty() || !crate::read::shape::is_picture_type(&media.content_type) {
        return by_bytes.to_owned();
    }
    media.content_type.to_string()
}

/// The attributes of a picture's `ForeignData` with the `CompressionType` its content type calls for, when it has none (a PNG, a JPEG, a GIF or a TIFF names its own type).
/// A TIFF with no word shows as an empty frame in other programs, and a BMP with one is broken there, so a BMP gets none.
pub(in crate::write) fn with_compression(attrs: &RawAttrs, content_type: &str) -> RawAttrs {
    let mut out = attrs.clone();
    let word = match content_type {
        "image/png" => Some("PNG"),
        "image/jpeg" => Some("JPEG"),
        "image/gif" => Some("GIF"),
        "image/tiff" => Some("TIFF"),
        _ => None,
    };
    if let Some(word) = word
        && out.get("CompressionType").is_none()
        && out.get("ForeignType") == Some("Bitmap")
    {
        out.push("CompressionType", word);
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/from_model/picture_shown/tests.rs"]
mod tests;
