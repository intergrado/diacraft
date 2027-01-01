//! A run's glyphs in the frame its text is written in: where each stands.

use std::ops::Range;

use craft_pdf::write::backend as krilla;
use diacraft_render::{PlacedGlyph, TextRun};
use krilla::geom::Point;
use krilla::text::{GlyphId, KrillaGlyph};

use super::SAME_HEIGHT;

/// The largest coordinate of a glyph, in points.
const MAX_PLACE: f64 = 1.0e9;

/// The run's numbers in the text's frame: x right in points over the stretch, y down in points.
pub(super) struct RunFrame<'r, 'a> {
    pub(super) run: &'r TextRun<'a>,
    /// Points to an inch.
    pub(super) k: f64,
    /// The em in points.
    pub(super) font_size: f64,
    /// The baseline in the block's frame, in inches up.
    pub(super) baseline: f64,
}

impl RunFrame<'_, '_> {
    /// How far above the baseline `g` stands, in inches.
    fn rise(&self, g: &PlacedGlyph) -> f64 {
        let rise = g.y - self.baseline;
        if rise.abs() < SAME_HEIGHT { 0.0 } else { rise }
    }

    /// Where `g` stands along the baseline. The slant leans the whole frame about the baseline, and the renderer each glyph about its own origin: a raised glyph is
    /// set back by what the lean will move it.
    fn along(&self, g: &PlacedGlyph) -> f64 {
        (g.x - self.run.slant * self.rise(g)) * self.k / self.run.x_scale
    }

    /// Where the run starts, and the writer's glyphs of it, each with its advance to the next, its rise and its bytes of the block's text, which `ranges` holds in the
    /// order of the glyphs. `None` when a place is too large for a content stream.
    #[expect(clippy::cast_possible_truncation, reason = "glyph places, advances and rises are finite and below 1e9 after the checks above")]
    pub(super) fn glyphs(&self, ranges: Vec<Range<usize>>) -> Option<(Point, Vec<KrillaGlyph>)> {
        let xs: Vec<f64> = self.run.glyphs.iter().map(|g| self.along(g)).collect();
        if !xs.iter().all(|x| x.abs() < MAX_PLACE) {
            return None;
        }
        let mut out = Vec::with_capacity(xs.len());
        for (i, ((g, x), range)) in self.run.glyphs.iter().zip(&xs).zip(ranges).enumerate() {
            // Each glyph's advance is the distance to the next one's origin, in ems, so the writer's pen stands exactly where the layout put each.
            let next = xs.get(i + 1).copied().unwrap_or(x + g.advance * self.k / self.run.x_scale);
            let advance = (next - x) / self.font_size;
            let rise = self.rise(g) * self.k;
            if !rise.is_finite() || rise.abs() >= MAX_PLACE {
                return None;
            }
            let rise_em = rise / self.font_size;
            if !(advance.is_finite() && advance.abs() < MAX_PLACE && rise_em.is_finite() && rise_em.abs() < MAX_PLACE) {
                return None;
            }
            out.push(KrillaGlyph::new(GlyphId::new(g.gid), advance as f32, 0.0, rise_em as f32, 0.0, range, None));
        }
        let y = -self.baseline * self.k;
        if !y.is_finite() || y.abs() >= MAX_PLACE {
            return None;
        }
        let start = Point::from_xy(xs.first().copied().unwrap_or(0.0) as f32, y as f32);
        Some((start, out))
    }
}
