//! The picture a frame shows, put on the shape with the box that the crop of its style gives it.

use std::sync::Arc;

use diacraft_doc::ForeignData;

use super::super::put;
use super::super::shape_state::ShapeRead;
use crate::error::OdgError;
use crate::package::picturetype::crop::{Clip, Crop};
use crate::read::Reader;
use crate::read::values::cells;

/// The four cells of a picture's box, and the cell of the frame each is a share of.
const BOX: [(&str, &str); 4] = [("ImgWidth", "Width"), ("ImgOffsetX", "Width"), ("ImgHeight", "Height"), ("ImgOffsetY", "Height")];

/// Puts `foreign` on the shape, and the four cells of its box where its style crops it: formulas of the frame with the number worked out, so that a resize keeps the crop.
pub(super) fn put_picture(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, foreign: ForeignData) -> Result<(), OdgError> {
    if let Some(shares) = shares_of_box(r, state, &foreign) {
        for ((name, of), share) in BOX.into_iter().zip(shares) {
            // Six places; a share that comes to nothing is written without a sign.
            let share = (share * 1e6).round() / 1e6;
            let share = if share == 0.0 { 0.0 } else { share };
            let frame = state.sheet.cells.get(of);
            let side = frame.and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
            let unit = frame.and_then(|c| c.unit.clone());
            let cell = r.forms.cell(&format!("{of}*{}", cells::number(share).text()), side * share, unit.as_deref());
            put(r, &mut state.sheet, name, cell)?;
        }
    }
    state.shape.foreign = Some(Arc::new(foreign));
    Ok(())
}

/// The shares of the frame that the box of the picture is. Only the frame's own automatic graphic style crops; a crop that cannot be made is warned of, and the file keeps it.
fn shares_of_box(r: &mut Reader, state: &ShapeRead<'_, '_, '_, '_>, foreign: &ForeignData) -> Option<[f64; 4]> {
    let own = state.graphic.and_then(|g| state.cx.set.get(g)).filter(|s| !s.common && !s.default)?;
    let said = own.picture.clip.as_deref()?;
    let media = foreign.picture.as_ref()?;
    let crop = match Crop::parse(said) {
        Clip::Cut(crop) => crop,
        Clip::Nothing => return None,
        Clip::Unreadable => {
            r.warn("picture_crop_unreadable", || {
                "a picture's crop cannot be read, so the whole picture is shown; the file keeps the crop".to_owned()
            });
            return None;
        }
    };
    let Some(size) = state.cx.shared.own_sizes.of_media(r, media) else {
        r.warn("picture_crop_size_unknown", || "a picture's own size cannot be read, so its crop is not shown; the file keeps the crop".to_owned());
        return None;
    };
    let shares = crop.shares(size);
    if shares.is_none() {
        r.warn("picture_crop_nothing_left", || {
            "a picture's crop leaves nothing of it, so the whole picture is shown; the file keeps the crop".to_owned()
        });
    }
    shares
}
