//! The see-through fills the EMF lays over pictures, each held with the pictures it lies over, to be mixed into their pixels:
//! a WMF has no see-through record.

use diacraft_metafile::{BitmapItem, Drawn, Picture};
use diacraft_render::export::ExportError;
use kurbo::{BezPath, Rect, Shape as _};

use super::bitmap::{self, Tint};
use super::units::Units;

/// Most times the tints of one picture are held against its bitmaps.
const MAX_TINT_LOOKS: u64 = 10_000_000;

/// The see-through pixels the EMF lays over pictures, and the pictures each lies over.
pub(super) struct Tints {
    tints: Vec<Tint>,
    /// By the item of a picture, the tints over it, and by the item of a tint, whether it lies over a picture.
    over: Vec<Vec<usize>>,
    used: Vec<bool>,
}

impl Tints {
    /// Each see-through pixel drawn over pictures before it is mixed into them; one that lies over none is a picture of its own.
    pub(super) fn find(picture: &Picture, units: Units, clips: &[Vec<(BezPath, bool)>]) -> Result<Tints, ExportError> {
        let mut found = Tints { tints: Vec::new(), over: vec![Vec::new(); picture.items.len()], used: vec![false; picture.items.len()] };
        let mut pictures: Vec<(usize, Rect)> = Vec::new();
        let mut looks = 0u64;
        for (at, item) in picture.items.iter().enumerate() {
            let Drawn::Bitmap(b) = &item.drawn else { continue };
            let clip = clips.get(item.clip as usize).map(Vec::as_slice).unwrap_or_default();
            let area = quad_path(b, units);
            let shows = clip.iter().fold(area.bounding_box(), |shows, (path, _)| shows.intersect(path.bounding_box()));
            let Some(color) = bitmap::tint_color(b) else {
                pictures.push((at, shows));
                continue;
            };
            looks = looks.saturating_add(pictures.len() as u64);
            if looks > MAX_TINT_LOOKS {
                return Err(ExportError::TooLarge("the WMF picture has too many see-through fills over pictures".to_owned()));
            }
            let mut mixed = false;
            for (under, _) in pictures.iter().filter(|(_, b)| b.intersect(shows).area() > 0.0) {
                if let Some(list) = found.over.get_mut(*under) {
                    list.push(found.tints.len());
                    mixed = true;
                }
            }
            if mixed {
                found.tints.push(Tint { color, area, clip: clip.to_vec() });
                if let Some(used) = found.used.get_mut(at) {
                    *used = true;
                }
            } else {
                pictures.push((at, shows));
            }
        }
        Ok(found)
    }

    pub(super) fn used(&self, item: usize) -> bool {
        self.used.get(item).copied().unwrap_or(false)
    }

    pub(super) fn over(&self, item: usize) -> Vec<&Tint> {
        self.over.get(item).into_iter().flatten().filter_map(|t| self.tints.get(*t)).collect()
    }
}

/// The parallelogram a bitmap covers, in units.
fn quad_path(b: &BitmapItem, units: Units) -> BezPath {
    let [ul, ur, ll] = b.quad.map(|q| units.point(q));
    let mut out = BezPath::new();
    out.move_to(ul);
    out.line_to(ur);
    out.line_to(ur + (ll - ul));
    out.line_to(ll);
    out.close_path();
    out
}
