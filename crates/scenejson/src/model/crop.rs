//! A crop as cells of the picture: the picture is larger than the box and offset in it, so that only the cropped part
//! fills the box. The cells are formulas of the box, so that a resize keeps the crop.

use super::cells::formula;
use crate::{ImportError, scene::CropRect, work::Budget};
use diacraft_doc::Cells;

/// The most a side or an offset of the picture may be, as a share of the box's side: past it a crop is a sliver of no use.
const MAX_SHARE: f64 = 1e4;

/// How far the natural size a crop names may be from the picture's own, in pixels.
const NATURAL_SLACK: f64 = 1.0;

/// The cells a crop writes, each a share of this side of the box.
const CELLS: [(&str, &str); 4] = [("ImgWidth", "Width"), ("ImgHeight", "Height"), ("ImgOffsetX", "Width"), ("ImgOffsetY", "Height")];

/// What a crop comes to.
pub(super) enum Crop {
    /// The whole picture: there is nothing to write.
    Whole,
    /// The picture's width, height, offset across and offset up, as shares of the box.
    Part([f64; 4]),
    /// A crop that names no part of this picture.
    Unusable,
}

impl Crop {
    /// What `rect` comes to for a picture of the natural size `natural`, when the picture states one.
    pub fn of(rect: CropRect, natural: Option<(u32, u32)>) -> Crop {
        let sized = |named: f64, own: u32| (named - f64::from(own)).abs() <= NATURAL_SLACK;
        let sides = [rect.width, rect.height, rect.natural_width, rect.natural_height];
        if sides.iter().any(|&side| side <= 0.0) || natural.is_some_and(|(w, h)| !sized(rect.natural_width, w) || !sized(rect.natural_height, h)) {
            return Crop::Unusable;
        }
        let shares = [
            rect.natural_width / rect.width,
            rect.natural_height / rect.height,
            -rect.x / rect.width,
            // The crop is told from the top and the offset from the bottom.
            -(rect.natural_height - rect.y - rect.height) / rect.height,
        ];
        if shares.iter().any(|share| !share.is_finite() || share.abs() > MAX_SHARE) {
            return Crop::Unusable;
        }
        let whole = [1.0, 1.0, 0.0, 0.0];
        if shares.iter().zip(whole).all(|(share, whole)| (share - whole).abs() < 1e-9) { Crop::Whole } else { Crop::Part(shares) }
    }
}

/// Writes the cells of a picture that fills a box of `width` by `height` inches with the part that `shares` say.
pub(super) fn write(cells: &mut Cells, shares: [f64; 4], [width, height]: [f64; 2], budget: &mut Budget<'_>) -> Result<(), ImportError> {
    for ((name, side), share) in CELLS.into_iter().zip(shares) {
        // Nine places, as a formula's share is written; a share of nothing is not written as minus nothing.
        let share = diacraft_doc::round9(share) + 0.0;
        let length = if side == "Width" { width } else { height };
        formula(cells, name, &format!("{side}*{share}"), length * share, budget)?;
    }
    Ok(())
}
