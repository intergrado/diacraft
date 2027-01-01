//! The ticks and numbers of one ruler as they were last made, kept while what they were made of stays: the view standing still paints them again and makes nothing.

use std::sync::Arc;

use egui::epaint::Mesh;
use egui::{Color32, Context, Id, Pos2, Rect};

use super::{RulerAxis, Side};

/// The rulers kept for the places they were last asked at.
const MOST_RULERS: usize = 16;

/// What a ruler's ticks and numbers are made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct RulerKey {
    pub side: Side,
    /// How far into the ruler the glyphs of its numbers reach, in points.
    pub depth: f32,
    pub axis: RulerAxis,
    /// The ruler's density (`XRulerDensity` or `YRulerDensity`).
    pub density: f64,
    /// Where the ruler is on the screen.
    pub strip: Rect,
    /// Where the page's lower left corner is on the screen, and the screen points to a paper inch: the view.
    pub zero: Pos2,
    pub scale: f64,
    pub ppp: f32,
    /// The colour of a tick at a number, and of one between.
    pub colours: (Color32, Color32),
}

/// A ruler's ticks as one mesh and its numbers with the place on the screen each stands at, along the ruler.
pub(super) struct RulerCache {
    key: RulerKey,
    pub mesh: Arc<Mesh>,
    pub numbers: Vec<(f32, String)>,
}

impl RulerCache {
    fn is_of(&self, key: &RulerKey) -> bool {
        self.key == *key
    }
}

/// What was drawn for `key` under `id`: the one kept, or one `make` draws now and keeps with the last [`MOST_RULERS`] rulers.
pub(super) fn ruler_cache(ctx: &Context, id: Id, key: RulerKey, make: impl FnOnce() -> (Mesh, Vec<(f32, String)>)) -> Arc<RulerCache> {
    let mut kept = ctx.data(|d| d.get_temp::<Vec<Arc<RulerCache>>>(id)).unwrap_or_default();
    if let Some(at) = kept.iter().position(|kept| kept.is_of(&key)) {
        let cache = kept.remove(at);
        kept.insert(0, Arc::clone(&cache));
        ctx.data_mut(|d| d.insert_temp(id, kept));
        return cache;
    }
    let (mesh, numbers) = make();
    let cache = Arc::new(RulerCache { key, mesh: Arc::new(mesh), numbers });
    kept.insert(0, Arc::clone(&cache));
    kept.truncate(MOST_RULERS);
    ctx.data_mut(|d| d.insert_temp(id, kept));
    cache
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/grid/ruler_cache/tests.rs"]
mod tests;
