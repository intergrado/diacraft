//! Where the parts of a picture of shapes alone stand on it.

use kurbo::Rect;

use super::Placed;

/// The clear pixels between two parts, so that a picture that is drawn between two pixels takes nothing of the part beside it.
const GAP: f64 = 2.0;

/// The side of a tile of the rasteriser, in pixels. It makes the picture of a blur from a tile's edge on and halves it from there, so a blur has the same pixels in two places that
/// are whole tiles apart, and others in any two places else.
const TILE: f64 = 4.0;

/// The size of a picture of parts, and where each part stands on it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sheet {
    pub width: u32,
    pub height: u32,
    /// For each part, in order: `None` for one that paints nothing.
    pub places: Vec<Option<Placed>>,
}

impl Sheet {
    /// Lays `boxes`, in whole pixels of the view, onto a picture in rows, the highest first, each part whole tiles away from its place in the view.
    /// `None` where the picture would be more than `most` pixels wide or high.
    pub(crate) fn pack(boxes: &[Option<Rect>], most: u32) -> Option<Sheet> {
        let mut order: Vec<(usize, Rect)> = boxes.iter().enumerate().filter_map(|(at, found)| Some((at, (*found)?))).collect();
        // Parts of one height stand side by side, so a row wastes little.
        order.sort_by(|(_, a), (_, b)| b.height().total_cmp(&a.height()));
        let widest = order.iter().map(|(_, part)| part.width()).fold(1.0, f64::max);
        let area: f64 = order.iter().map(|(_, part)| (part.width() + GAP) * (part.height() + GAP)).sum();
        // About as wide as high, and never narrower than the widest part.
        let room = area.sqrt().ceil().max(widest).min(f64::from(most));
        let mut places = vec![None; boxes.len()];
        let (mut x, mut y, mut row, mut width) = (0.0, 0.0, 0.0_f64, 1.0_f64);
        for (at, part) in order {
            if x > 0.0 && on_the_tiles(x, part.x0) + part.width() > room {
                (x, y, row) = (0.0, y + row + GAP, 0.0);
            }
            let on_picture = part.with_origin((on_the_tiles(x, part.x0), on_the_tiles(y, part.y0)));
            if let Some(place) = places.get_mut(at) {
                *place = Some(Placed { on_picture, in_view: part });
            }
            width = width.max(on_picture.x1);
            row = row.max(on_picture.y1 - y);
            x = on_picture.x1 + GAP;
        }
        let height = (y + row).max(1.0);
        let fits = |side: f64| side.is_finite() && side <= f64::from(most);
        // Whole numbers of at least 1 and at most `most`.
        (fits(width) && fits(height)).then_some(Sheet { width: width as u32, height: height as u32, places })
    }
}

/// The first place from `from` on that is whole tiles away from `seen`.
fn on_the_tiles(from: f64, seen: f64) -> f64 {
    from + (seen - from).rem_euclid(TILE)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/frames/pieces/sheet/tests.rs"]
mod tests;
