//! The copies of a master's tile that a fill pattern or a line pattern draws, counted and charged before they are drawn.

use std::borrow::Cow;

use diacraft_color::Rgba;
use diacraft_doc::Master;
use kurbo::{Affine, BezPath};

use super::{Frame, Outlines};
use crate::cells::style::LineLook;
use crate::frames::limits::{
    MAX_BENT_POINTS, MAX_PATTERN_COPIES, MAX_PATTERN_PIECES, MAX_PATTERN_PIECES_PER_FRAME, MAX_STROKE_PX, WORK_PER_BENT_POINT, WORK_PER_DRAWN_SHAPE,
    WORK_PER_END_ROW, WORK_PER_PATTERN_COPY,
};
use crate::frames::skips::SkipKind;
use crate::painting::fill::custom_pattern::{self, Along, Laid, Mark, OnLine, Part, Tile, TileColours, Tiling, Why};
use crate::painting::line::dash;
use crate::painting::line::line_paint::LinePaint;
use crate::painting::line::shaft::Shaft;
use crate::painting::target::{Paint, Refused, Target};

/// What a copy of a pattern's tile is painted with.
enum Ink<'p> {
    /// Its shapes' own colours, black and white standing for the fill colors of the shape (a fill pattern).
    Fill(TileColours),
    /// The line's paint, a stroke of no weight of its own at the line's `width`. A shape of another colour than black keeps it under the alpha `own`, and takes the line's paint too where that is `None` (a layer's
    /// colour paints all of a line).
    Line { paint: &'p LinePaint, width: f64, own: Option<u8> },
}

/// The copies of a line pattern's tile on a line.
pub(super) struct LineTiles {
    pub(super) tile: Tile,
    pub(super) copies: Vec<Laid>,
    /// Whether they lie on top of the line, which is drawn in its own look under them.
    pub(super) on_top: bool,
    /// Whether the pattern keeps its own size with the page (*Scaled*).
    pub(super) scaled: bool,
}

impl Ink<'_> {
    /// What a mark whose own colour is `own` is painted with.
    fn paint(&self, own: Rgba, mark: Mark) -> Cow<'_, LinePaint> {
        let colour = match self {
            Ink::Fill(colours) => colours.of(own, mark),
            Ink::Line { own: Some(alpha), .. } if (own.r, own.g, own.b) != (0, 0, 0) => {
                Rgba { a: u8::try_from(u16::from(own.a) * u16::from(*alpha) / 255).unwrap_or(u8::MAX), ..own }
            }
            Ink::Line { paint, .. } => return Cow::Borrowed(paint),
        };
        Cow::Owned(LinePaint::solid(colour))
    }
}

impl<'f, 'a, T: Target> Frame<'f, 'a, '_, T> {
    /// The master `used` names, for a pattern of the kind `kind` reads from its flags (`custom_pattern.rs`), what it says there, and the work of building it.
    pub(super) fn pattern_master<M>(&self, used: Option<&std::sync::Arc<str>>, kind: fn(u32) -> Option<M>) -> Result<(&'f Master, M, u64), Why> {
        let cx = self.cx;
        let master = custom_pattern::find(cx, used)?;
        let mode = kind(master.pattern_flags.unwrap_or(0)).ok_or(Why::NotThatKind)?;
        let counted = custom_pattern::count(cx, master)?;
        let units =
            (counted.shapes as u64).saturating_mul(WORK_PER_DRAWN_SHAPE).saturating_add((counted.rows as u64).saturating_mul(WORK_PER_END_ROW));
        Ok((master, mode, units))
    }

    /// The tile of the master `used` names, built and charged as work, and what its flags say.
    pub(super) fn pattern_tile<M>(
        &mut self,
        used: Option<&std::sync::Arc<str>>,
        kind: fn(u32) -> Option<M>,
        who: &dyn Fn() -> String,
    ) -> Result<(Tile, M), Why> {
        let cx = self.cx;
        let (master, mode, units) = self.pattern_master(used, kind)?;
        if !self.charge(units, who) {
            return Err(Why::Budget);
        }
        let tile = custom_pattern::build(cx, master, self.limits.max_rows.saturating_sub(self.rows))?;
        self.rows = self.rows.saturating_add(tile.rows);
        Ok((tile, mode))
    }

    /// Charges `copies` copies of a master of `rows_each` rows before they are drawn, within the copies and the rows a shape draws and the frame's count of them.
    pub(super) fn charge_copies(&mut self, rows_each: usize, copies: usize, who: &dyn Fn() -> String) -> Result<(), Why> {
        let (pieces, units) = copies_work(rows_each, copies)?;
        if self.pattern_pieces.saturating_add(pieces) > MAX_PATTERN_PIECES_PER_FRAME {
            return Err(Why::TooMany);
        }
        if !self.charge(units, who) {
            return Err(Why::Budget);
        }
        self.pattern_pieces = self.pattern_pieces.saturating_add(pieces);
        Ok(())
    }

    /// A fill whose pattern is a master, with the two fill colors of the shape: one that cannot be drawn paints the first and says why. One the
    /// budget has no room for draws nothing.
    pub(super) fn paint_custom(
        &mut self,
        used: Option<&std::sync::Arc<str>>,
        (fore, back): (Rgba, Rgba),
        outlines: Outlines<'_>,
        paper: &BezPath,
        to_paper: Affine,
        who: &dyn Fn() -> String,
    ) {
        match self.custom_fill(used, TileColours { first: fore, second: back }, outlines, paper, to_paper, who) {
            Ok(()) | Err(Why::Budget) => {}
            Err(why) => {
                self.cx.note(SkipKind::CustomPattern, || format!("{}: fill pattern 254 painted plain: {}", who(), why.words()));
                self.canvas.fill(paper, &Paint::Solid(fore), true);
            }
        }
    }

    /// A fill whose pattern is a master: the copies of its tile that cover the fill (`outlines`, in the shape's frame, which `to_paper` takes to paper inches), clipped to `paper`,
    /// each shape in its own colours, but black and white, which stand for `colours`.
    fn custom_fill(
        &mut self,
        used: Option<&std::sync::Arc<str>>,
        colours: TileColours,
        (local, wobbled): Outlines<'_>,
        paper: &BezPath,
        to_paper: Affine,
        who: &dyn Fn() -> String,
    ) -> Result<(), Why> {
        let (tile, mode) = self.pattern_tile(used, custom_pattern::fill_mode, who)?;
        // The part of the shape's frame the target shows: only the copies there are drawn.
        let view = self.canvas.paper_view().filter(|_| to_paper.determinant().abs() > 1.0e-18).map(|v| to_paper.inverse().transform_rect_bbox(v));
        // One centred or stretched copy is placed by the true path's box. Repeated copies are laid from the shape's origin whatever the box, and have to reach as far as a sketch's outline does.
        let laid = match (mode.0, wobbled) {
            (Tiling::Repeat, Some(wobbled)) => wobbled,
            _ => local,
        };
        let copies = tile.fill_copies(mode, self.page_now.scale, laid.control_box(), view)?;
        self.charge_copies(tile.rows_each(), copies.len(), who)?;
        self.canvas.push_clip(paper);
        for copy in &copies {
            self.draw_parts(&tile.parts, to_paper * *copy, &Ink::Fill(colours), who);
        }
        self.canvas.pop_clip();
        Ok(())
    }

    /// Paints the shaft of a line along `shaft` (paper inches): `strokes`, in `paint`, on the middles of the pixels when `snap`. A master as the pattern is drawn in
    /// place of the stroke, or on top of it. One that cannot be is a solid line, and the frame says why.
    pub(super) fn paint_shaft(
        &mut self,
        line: &LineLook,
        shaft: &BezPath,
        strokes: &Shaft,
        paint: &LinePaint,
        (widths, page_scale, snap): (dash::Widths, f64, bool),
        who: &dyn Fn() -> String,
    ) {
        if shaft.is_empty() {
            return;
        }
        let mut tiles = None;
        if line.pattern == 254 {
            match self.charged_tiles(line, shaft, (page_scale, widths.unit), paint, who) {
                Ok(laid) => tiles = Some(laid),
                Err(Why::Budget) => return,
                Err(why) => self.cx.note(SkipKind::CustomPattern, || format!("{}: line pattern 254 drawn solid: {}", who(), why.words())),
            }
        }
        if tiles.as_ref().is_none_or(|tiles| tiles.on_top) {
            let snapped = if snap { dash::on_pixel_middles(shaft, self.canvas.to_px()) } else { None };
            self.stroke_shaft(snapped.as_ref().unwrap_or(shaft), strokes, paint);
        }
        if let Some(tiles) = tiles {
            let own = (!line.layered).then_some(line.color.a);
            let ink = Ink::Line { paint, width: self.weightless_width(tiles.scaled, widths.drawn), own };
            for copy in &tiles.copies {
                let (parts, place) = copy.parts(&tiles.tile);
                self.draw_parts(parts, place, &ink, who);
            }
        }
    }

    /// [`Frame::line_tiles`] with the drawing of them in `paint` charged.
    fn charged_tiles(
        &mut self,
        line: &LineLook,
        shaft: &BezPath,
        size: (f64, f64),
        paint: &LinePaint,
        who: &dyn Fn() -> String,
    ) -> Result<LineTiles, Why> {
        let tiles = self.line_tiles(line, shaft, size, who)?;
        self.charge_copies(tiles.tile.rows_each(), tiles.copies.len(), who)?;
        if self.charge(paint.tile_work(&tiles.tile, &tiles.copies), who) { Ok(tiles) } else { Err(Why::Budget) }
    }

    /// The copies of the tile of a line whose pattern is a master, along `shaft` (paper inches), built but not charged as drawn. `size` is the page's scale and how thick the line is, in
    /// paper inches.
    pub(super) fn line_tiles(&mut self, line: &LineLook, shaft: &BezPath, size: (f64, f64), who: &dyn Fn() -> String) -> Result<LineTiles, Why> {
        let (tile, mode) = self.pattern_tile(line.pattern_use.as_ref(), custom_pattern::line_mode, who)?;
        let mut room = MAX_BENT_POINTS;
        let copies = OnLine::of(&tile, mode, size.0 * line.pattern_factor, size.1)?.copies(shaft, self.tile_tolerance(), &mut room);
        // The points of the bent copies are known once they are made, and are held to their number: they are charged whatever came of the line.
        if !self.charge(((MAX_BENT_POINTS - room) as u64).saturating_mul(WORK_PER_BENT_POINT), who) {
            return Err(Why::Budget);
        }
        let copies = copies?;
        Ok(LineTiles { tile, copies, on_top: mode.0 == Along::OnTop, scaled: mode.1 })
    }

    /// How true a line is followed by the copies of its pattern's tile, in paper inches: a quarter of a pixel of the target, and never finer than a ten-thousandth of an inch.
    pub(super) fn tile_tolerance(&self) -> f64 {
        (0.25 / self.px_per_inch.max(1.0e-9)).max(1.0e-4)
    }

    /// The width of a stroke of no weight of its own in a piece of a line pattern: the line's, `of_the_line`, and in a scaled pattern a hairline.
    pub(super) fn weightless_width(&self, scaled: bool, of_the_line: f64) -> f64 {
        if scaled { dash::Widths::of(0.0, self.hairline()).drawn } else { of_the_line }
    }

    /// The width a stroke of a piece of a line pattern is drawn at: its own where it has a weight, on paper whatever the line's weight and the size of the piece, at `scale` times it (as a
    /// shadow scales its lines) and no thinner than the target can show. One of no weight is `of_the_line` wide.
    pub(super) fn piece_width(&self, weight: f64, scale: f64, of_the_line: f64) -> f64 {
        if weight > 0.0 { dash::Widths::of(weight * scale, self.hairline()).drawn } else { of_the_line }
    }

    /// The shapes of one copy of a tile, placed on paper by `place`: each one's fill and outline, in the paint `ink` says.
    fn draw_parts(&mut self, parts: &[Part], place: Affine, ink: &Ink<'_>, who: &dyn Fn() -> String) {
        let ppi = self.px_per_inch.max(1.0e-9);
        for part in parts {
            let width = match ink {
                Ink::Fill(_) => dash::Widths::of(part.weight, self.hairline()).drawn,
                Ink::Line { width, .. } => self.piece_width(part.weight, 1.0, *width),
            };
            let (fill, stroke) = (part.fill_colour.map(|own| ink.paint(own, Mark::Fill)), part.stroke_colour.map(|own| ink.paint(own, Mark::Line)));
            if let Some(paint) = fill.filter(|_| !part.fill.is_empty()) {
                let path = place * part.fill.clone();
                match self.canvas.check(&path, 0.0) {
                    Ok(true) => paint.fill(self.canvas, &path, true),
                    Ok(false) => {}
                    Err(Refused::OutOfRange) => self.cx.note(SkipKind::OutOfRange, || format!("{}: a copy of a pattern's tile", who())),
                }
            }
            if let Some(paint) = stroke.filter(|_| !part.stroke.is_empty()) {
                let width = width.min(MAX_STROKE_PX / ppi);
                let path = place * part.stroke.clone();
                match self.canvas.check(&path, width * ppi) {
                    Ok(true) => {
                        let (cap, join) = dash::cap_and_join(part.cap);
                        let pen = kurbo::Stroke::new(width).with_caps(cap).with_join(join).with_miter_limit(dash::MITRE_LIMIT);
                        paint.stroke(self.canvas, &path, &pen);
                    }
                    Ok(false) => {}
                    Err(Refused::OutOfRange) => self.cx.note(SkipKind::OutOfRange, || format!("{}: a copy of a pattern's tile", who())),
                }
            }
        }
    }
}

/// The rows that `copies` copies of a master of `rows_each` rows draw, and the work of drawing them, within the copies and the rows of one shape.
pub(super) fn copies_work(rows_each: usize, copies: usize) -> Result<(usize, u64), Why> {
    let pieces = copies.saturating_mul(rows_each);
    if copies > MAX_PATTERN_COPIES || pieces > MAX_PATTERN_PIECES {
        return Err(Why::TooMany);
    }
    Ok((pieces, (copies as u64).saturating_mul(WORK_PER_PATTERN_COPY).saturating_add((pieces as u64).saturating_mul(WORK_PER_END_ROW))))
}
