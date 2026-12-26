//! How a writer shows a picture of the drawing, the PNG that stands for an SVG or WebP one included.

use std::sync::Arc;

use diacraft_doc::{Document, Media, RawAttrs};

use super::model::picture_type;

/// The picture a VSDX file shows for `media`: the PNG that stands for an SVG or WebP picture (the original rides as DiaCraft's
/// data, `carry.rs`), else the picture itself. A picture of those kinds with no stand-in is written as it is.
pub(in crate::write) fn shown<'a>(doc: &'a Document, media: &'a Arc<Media>) -> &'a Arc<Media> {
    doc.stand_ins.png(media).unwrap_or(media)
}

/// The attributes of a picture's `ForeignData` as a writer gives them: its `CompressionType` when it has none, and for a picture a stand-in shows, a bitmap of the PNG
/// compression whatever the drawing says.
pub(in crate::write) fn attrs_of(doc: &Document, attrs: &RawAttrs, media: &Arc<Media>) -> RawAttrs {
    let seen = shown(doc, media);
    if Arc::ptr_eq(seen, media) {
        return with_picture_compression(attrs, media);
    }
    if attrs.get("ForeignType") == Some("Bitmap") && attrs.get("CompressionType") == Some("PNG") {
        return attrs.clone();
    }
    let rest = attrs.iter().filter(|(name, _)| !matches!(*name, "ForeignType" | "CompressionType"));
    RawAttrs::from_pairs([("ForeignType", "Bitmap"), ("CompressionType", "PNG")].into_iter().chain(rest))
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

/// The attributes written for a direct picture on a new relationship. An explicit `CompressionType` stays as it is.
pub fn with_picture_compression(attrs: &RawAttrs, media: &Media) -> RawAttrs {
    with_compression(attrs, picture_type(media).1)
}

/// The attributes of a picture's `ForeignData` with the `CompressionType` its content type calls for, when it has none (a PNG, a JPEG or a GIF names its own type).
pub(in crate::write) fn with_compression(attrs: &RawAttrs, content_type: &str) -> RawAttrs {
    let mut out = attrs.clone();
    let word = match content_type {
        "image/png" => Some("PNG"),
        "image/jpeg" => Some("JPEG"),
        "image/gif" => Some("GIF"),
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
