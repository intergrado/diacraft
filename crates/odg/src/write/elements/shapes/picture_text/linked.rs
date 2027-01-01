//! A picture that the drawing links to and does not hold: its `draw:image` names the address, and that address is all there is of the picture. A shape that shows one is
//! written as a frame, as a picture that is held is, and its image names the address again.

use diacraft_doc::{Shape, ShapeType};

use crate::write::elements::picture::{XLINK_URI, out_of_the_package};
use crate::write::elements::picture_words::is_object_frame;
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::image_attrs;
use crate::write::splice::{escape_value, has_bad_char};

use super::super::{Editor, WriteError, is_new_picture};

/// Where the picture of `shape` is linked to, as its file spelled the address. `None` for a picture that is held, for the frame of an object, for a line or a group, and for an address that no
/// file can hold.
pub(in crate::write) fn address(shape: &Shape) -> Option<&str> {
    if shape.kind != ShapeType::Foreign || !shape.children.is_empty() || shape.sheet.cells.has_end("BeginX") || is_object_frame(shape) {
        return None;
    }
    not_held(shape)
}

/// What the image of `shape` names, when the drawing holds no picture of it: a picture that is linked, or one that the file of an object names and does not have, as other programs write one.
pub(in crate::write) fn not_held(shape: &Shape) -> Option<&str> {
    let foreign = shape.foreign.as_deref().filter(|foreign| foreign.picture.is_none())?;
    foreign.ext.get()?.odf.raw.get("xlink:href").filter(|address| !address.is_empty() && !has_bad_char(address))
}

/// Whether `shape` shows a picture, one that the drawing holds or one that it links to.
pub(in crate::write) fn shows_picture(shape: &Shape) -> bool {
    is_new_picture(shape) || address(shape).is_some()
}

/// The `draw:image` of the picture that `shape` links to at `address`, with the other attributes its file gave it; `close` is the end of the element. **In a package a path that names no entry of it
/// is a file beside the document**, and is written as a link out of the package: a flat drawing says such a file with the bare path.
pub(super) fn image(ed: &mut Editor<'_, '_>, shape: &Shape, address: &str, pfx: &Pfx, close: &str) -> Result<String, WriteError> {
    let stays = ed.flat || ed.pictures.as_deref().is_none_or(|book| book.holds_name(address)) || ed.picture_of_the_model(address)?.is_some();
    let outside = if stays { None } else { out_of_the_package(address) };
    let (attrs, left) = image_attrs(shape, pfx);
    ed.kept.left_attrs = ed.kept.left_attrs.saturating_add(left);
    let address = escape_value(outside.as_deref().unwrap_or(address), b'"');
    Ok(format!("<{}:image xmlns:xlink=\"{XLINK_URI}\" xlink:href=\"{address}\"{attrs}{close}", pfx.draw))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/picture_text/linked/tests.rs"]
mod tests;
