//! One run of a laid-out block painted: as text in the stretches the target can write, and as the outlines of its glyphs elsewhere.

use std::ops::Range;

use diacraft_color::Rgba;
use diacraft_text::{GlyphRun, PlacedGlyph};
use kurbo::{Affine, Rect, Shape as _};

use super::alpha_of;
use crate::frames::frame::Frame;
use crate::frames::limits::{MAX_GLYPHS_PER_BLOCK, WORK_PER_GLYPH};
use crate::frames::skips::SkipKind;
use crate::painting::effects::three_d::Homography;
use crate::painting::target::{Paint, Refused, Target, TextRun, TextSource};

/// What a run is to a target that writes text.
enum Offer<'a> {
    /// Letters to offer it.
    Letters(TextRun<'a>),
    /// Wholly outside the target: nothing is left to draw.
    Outside,
    /// No letters it can be offered: outlines.
    Declined,
}

/// Where a run's block lies: its frame to paper inches, and what a 3-D turn in perspective then does to the page.
pub(super) type Place<'a> = (Affine, Option<&'a Homography>);

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Paints `run`. With a `source` it is offered to the target as text: each stretch the target can write ([`Target::text_stretches`]) is text, and each piece between two
    /// of them is outlines and counted as such. They are painted left to right, so that letters that overlap lie as they do in a run painted whole. False when
    /// the frame has no work left.
    pub(super) fn paint_run(
        &mut self,
        run: &GlyphRun,
        source: Option<TextSource<'_>>,
        place: Place<'_>,
        glyphs: &mut usize,
        who: &dyn Fn() -> String,
    ) -> bool {
        let Some(source) = source else {
            return self.paint_outlines(run, &run.glyphs, place, glyphs, who);
        };
        let all = run.glyphs.len();
        let text = match self.offer_of(run, source, place.0, *glyphs) {
            Offer::Letters(text) => text,
            Offer::Outside => {
                *glyphs += all;
                return true;
            }
            Offer::Declined => return self.paint_unwritten(run, 0..all, place, glyphs, who),
        };
        // How many of the glyphs are painted. A stretch the target declines after all goes with the outlines after it.
        let mut painted = 0;
        for stretch in self.canvas.text_stretches(&text) {
            if stretch.start < painted || stretch.end > all || stretch.is_empty() {
                continue;
            }
            if !self.paint_unwritten(run, painted..stretch.start, place, glyphs, who) {
                return false;
            }
            painted = stretch.start;
            if self.canvas.text_run(&text.part(stretch.clone())) {
                *glyphs += stretch.len();
                painted = stretch.end;
            }
        }
        self.paint_unwritten(run, painted..all, place, glyphs, who)
    }

    /// What `run` is to the target. A made-up weight or slant goes with the letters, for the target to write as its format can: they stay text,
    /// so they can be selected and searched. A run with no face and one that would pass the glyph budget are not offered.
    fn offer_of<'r>(&self, run: &'r GlyphRun, source: TextSource<'r>, to_paper: Affine, glyphs: usize) -> Offer<'r> {
        // A letter on its side (vertical text) is no `<text>`: a target sets that upright.
        let plain = !run.turned
            && run.embolden.is_finite()
            && run.embolden >= 0.0
            && run.slant.is_finite()
            && run.x_scale.is_finite()
            && run.x_scale > 0.0
            && run.size.is_finite()
            && run.size > 0.0;
        if !plain || run.face.is_null() || run.glyphs.is_empty() || glyphs.saturating_add(run.glyphs.len()) > MAX_GLYPHS_PER_BLOCK {
            return Offer::Declined;
        }
        // Where the run can reach: its glyphs' points, an em to every side (a glyph's origin is on the baseline, and it may be wide).
        let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for g in &run.glyphs {
            x0 = x0.min(g.x);
            y0 = y0.min(g.y);
            x1 = x1.max(g.x + g.advance.abs());
            y1 = y1.max(g.y);
        }
        let reach = Rect::new(x0 - run.size, y0 - run.size, x1 + run.size * 2.0, y1 + run.size * 2.0);
        match self.canvas.check(&(to_paper * reach.to_path(0.1)), 0.0) {
            Ok(true) => {}
            Ok(false) => return Offer::Outside,
            Err(Refused::OutOfRange) => return Offer::Declined,
        }
        Offer::Letters(TextRun {
            face: &run.face,
            size: run.size,
            x_scale: run.x_scale,
            embolden: run.embolden,
            slant: run.slant,
            color: Rgba { a: alpha_of(run.color.a, run.opacity), ..run.color },
            by_hand: run.by_hand,
            glyphs: &run.glyphs,
            source,
            to_paper,
        })
    }

    /// Paints the glyphs of `range`, letters that were to be text, as outlines and counts them. False when the frame has no work left.
    fn paint_unwritten(&mut self, run: &GlyphRun, range: Range<usize>, place: Place<'_>, glyphs: &mut usize, who: &dyn Fn() -> String) -> bool {
        let Some(placed) = run.glyphs.get(range).filter(|placed| !placed.is_empty()) else {
            return true;
        };
        self.cx.note(SkipKind::TextAsOutlines, || format!("{}: letters written as outlines", who()));
        self.paint_outlines(run, placed, place, glyphs, who)
    }

    /// Paints `placed`, glyphs of `run`, as outlines. False when the frame has no work left.
    fn paint_outlines(
        &mut self,
        run: &GlyphRun,
        placed: &[PlacedGlyph],
        (to_paper, post): Place<'_>,
        glyphs: &mut usize,
        who: &dyn Fn() -> String,
    ) -> bool {
        // The glyphs are work, counted before they are painted: the same block in a thousand shapes is laid out once and painted a
        // thousand times.
        let painted = placed.len().min(MAX_GLYPHS_PER_BLOCK.saturating_sub(*glyphs));
        if !self.charge((painted as u64).saturating_mul(WORK_PER_GLYPH), who) {
            return false;
        }
        let combined = self.glyph_outlines(run, placed, glyphs, who);
        if combined.is_empty() {
            return true;
        }
        let paper = to_paper * combined;
        let Some(paper) = (match post {
            None => Some(paper),
            Some(warp) => warp.warp(&paper),
        }) else {
            return true;
        };
        let color = Rgba { a: alpha_of(run.color.a, run.opacity), ..run.color };
        if self.fill_checked(&paper, color, who) && run.embolden > 0.0 {
            let stroke = kurbo::Stroke::new(run.embolden).with_join(kurbo::Join::Round).with_caps(kurbo::Cap::Round);
            self.canvas.stroke(&paper, &stroke, &Paint::Solid(color));
        }
        true
    }
}
