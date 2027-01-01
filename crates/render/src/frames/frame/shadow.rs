//! The shadow behind a shape: what its fill, its line as it is drawn and the marks of the line's ends cast.
//!
//! The casts lie where the shadow's cells put them. A see-through shadow is made one outline, so that it is one even shade, and a blurred one is painted in a layer of its own.

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath};

use super::cast::Cast;
use super::tiles::LineTiles;
use super::{Frame, Paths, PreparedLine, ShapeCtx, mark_pen};
use crate::cells::style::{FillLook, LineLook, SHADOW_BLUR_DEVIATIONS, ShadowKind, ShadowLook};
use crate::frames::limits::{
    MAX_BLUR_PIXELS_PER_FRAME, MAX_BLUR_SPREAD_PX, MAX_BLURS_PER_FRAME, MAX_SILHOUETTE_ELEMENTS, MAX_STROKE_PX, WORK_PER_END_FILL,
    WORK_PER_SILHOUETTE_ELEMENT,
};
use crate::frames::skips::SkipKind;
use crate::painting::effects::{Silhouette, convex};
use crate::painting::fill::custom_pattern::{self, Part};
use crate::painting::line::shaft::Shaft;
use crate::painting::line::{dash, ends};
use crate::painting::target::{Paint, Target};

/// Where a shadow lies.
struct Place {
    /// The shape's frame to paper, as the shadow places it.
    shape: Affine,
    /// The same placement for what is on paper already, as the marks and the shortened shaft of a line are.
    paper: Affine,
    /// What the widths of the line are taken by: the shadow's scale, or 1 for an oblique shadow, whose scale runs in a direction of its own.
    widths: f64,
}

/// Why the tiles of a line cast no shadow of their own.
enum Untiled {
    /// The line itself is drawn solid.
    AsDrawn,
    /// The words of the frame's row.
    Said(&'static str),
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// The shadow of the solid of a 3-D turn: of everything it covers, `outline` on paper.
    pub(crate) fn draw_solid_shadow(&mut self, sc: &ShapeCtx<'_>, shadow: &ShadowLook, outline: &BezPath, who: &dyn Fn() -> String) {
        // A shape of no size has no frame for the shadow to be placed by.
        if sc.to_paper.determinant().abs() <= 1.0e-12 {
            return;
        }
        let paths = Paths { fill: sc.to_paper.inverse() * outline.clone(), stroke: BezPath::new(), even_odd: false, light: None };
        self.draw_shadow(sc, shadow, &paths, (&FillLook::Solid(Rgba::BLACK), None), None, who);
    }

    /// A shadow behind the shape: its fill and its line, placed as the shadow says. **The shadow of a line is the line as it is drawn**: its dashes and its bands, the shaft
    /// shortened under each mark, and the marks. `ready` is the line made ready to be painted; it is `None` for a line with no marks, which casts its whole path, and for one that is out
    /// of view.
    pub(super) fn draw_shadow(
        &mut self,
        sc: &ShapeCtx<'_>,
        shadow: &ShadowLook,
        paths: &Paths,
        look: (&FillLook, Option<&LineLook>),
        ready: Option<&PreparedLine>,
        who: &dyn Fn() -> String,
    ) {
        let place = self.shadow_place(sc, shadow);
        // A shadow scaled to nothing shows nothing.
        if place.widths == 0.0 {
            return;
        }
        let (sigma, cut, reach_px) = self.shadow_blur(shadow);
        let casts = self.shadow_casts(sc, paths, look, (ready, reach_px), &place, who);
        let casts = self.one_shade(shadow.color.a, casts, who);
        if !casts.is_empty() {
            self.paint_shadow(sc, shadow, &casts, (sigma, cut, reach_px), who);
        }
    }

    /// Where a shadow lies: its shear, its scale about the pin and its offset.
    fn shadow_place(&self, sc: &ShapeCtx<'_>, shadow: &ShadowLook) -> Place {
        let pin = (self.cx.num(&sc.sheet, "LocPinX"), self.cx.num(&sc.sheet, "LocPinY"));
        let oblique = shadow.kind == ShadowKind::Oblique;
        let (sin, cos) = if oblique { shadow.oblique.sin_cos() } else { (0.0, 1.0) };
        // A shear and squash that leaves the base line of the frame fixed.
        let local_shear = if oblique { Affine::new([1.0, 0.0, shadow.scale * sin, shadow.scale * cos, 0.0, 0.0]) } else { Affine::IDENTITY };
        let scale = if oblique { 1.0 } else { shadow.scale };
        let pin_paper = sc.to_paper * kurbo::Point::new(pin.0, pin.1);
        // Scaled about the pin, then moved along the page's axes. The offset is on paper.
        let about_pin = Affine::translate((shadow.offset.0, shadow.offset.1))
            * Affine::translate(pin_paper.to_vec2())
            * Affine::scale(scale)
            * Affine::translate(-pin_paper.to_vec2());
        // An oblique shadow's shear is in the shape's frame, so what is on paper is taken there and back. A frame that cannot be turned back (a page of no scale to speak of) is not leaned.
        let lean = oblique && sc.to_paper.determinant().abs() > 1.0e-18;
        let paper = if lean { about_pin * sc.to_paper * local_shear * sc.to_paper.inverse() } else { about_pin };
        Place { shape: about_pin * sc.to_paper * local_shear, paper, widths: scale.abs() }
    }

    /// The blur's standard deviation, whether it was cut, and its reach in pixels: a Gaussian whose standard deviation is the cell over 1.5 (a project rule:
    /// SHADOW_BLUR_DEVIATIONS). Its reach, three deviations, is what the rasteriser pads the layer by, and so what the layer costs: it is cut to MAX_BLUR_SPREAD_PX pixels. An infinite cell
    /// is cut the same way (`f64::min` of an infinity is the other number), and a cell that is not a number was read as 0.
    fn shadow_blur(&self, shadow: &ShadowLook) -> (f64, bool, f64) {
        let ppi = self.px_per_inch.max(1.0e-9);
        let wanted = shadow.blur / SHADOW_BLUR_DEVIATIONS;
        let widest = MAX_BLUR_SPREAD_PX / (3.0 * self.blur_px_per_inch());
        let cut = wanted > widest;
        let sigma = wanted.min(widest);
        let reach_px = 3.0 * sigma * ppi;
        (sigma, cut, reach_px)
    }

    /// What a shadow is cast by: the shape's fill and its line (`shadow_of_line`), dropped when the target would not show them.
    fn shadow_casts(
        &mut self,
        sc: &ShapeCtx<'_>,
        paths: &Paths,
        (fill, line): (&FillLook, Option<&LineLook>),
        (ready, reach_px): (Option<&PreparedLine>, f64),
        place: &Place,
        who: &dyn Fn() -> String,
    ) -> Vec<Cast> {
        let filled = !matches!(fill, FillLook::None);
        let mut casts = Vec::new();
        if filled && !paths.fill.is_empty() {
            casts.push(Cast::Fill(place.shape * paths.fill.clone(), paths.even_odd));
            casts.retain(|cast| self.shows(cast, reach_px));
        }
        if let Some(line) = line.filter(|_| !paths.stroke.is_empty()) {
            casts.extend(self.shadow_of_line(sc, line, &paths.stroke, place, (ready, filled, reach_px), who));
        }
        casts
    }

    /// Whether the target would show a cast, or its blur, which reaches `reach_px`.
    fn shows(&self, cast: &Cast, reach_px: f64) -> bool {
        let (path, reach) = cast.reach();
        matches!(self.canvas.check(path, reach * self.px_per_inch.max(1.0e-9) + reach_px), Ok(true))
    }

    /// How true to a curve the outline of what a shadow is cast by is made, in paper inches: a tenth of a pixel.
    fn shadow_tolerance(&self) -> f64 {
        0.1 / self.px_per_inch.max(1.0e-9)
    }

    /// The casts of a see-through shadow made one, so that it is one even shade where they lie over one another (their union, painted once). An opaque shadow and a single cast are
    /// even as they are, and a convex shape with its own line round it needs no more than the line's outer edge. The rest is worked out as the outline of a solid is, bounded and charged as
    /// that is; past that, the casts stay as they are and the frame says so.
    fn one_shade(&mut self, alpha: u8, casts: Vec<Cast>, who: &dyn Fn() -> String) -> Vec<Cast> {
        if casts.len() < 2 || alpha == 0 || alpha == u8::MAX {
            return casts;
        }
        let tolerance = self.shadow_tolerance();
        if let [Cast::Fill(fill, _), Cast::Stroke { path, pen, .. }] = casts.as_slice()
            && let Some(outline) = convex::with_its_line(fill, path, pen, tolerance)
        {
            return vec![Cast::Fill(outline, false)];
        }
        let pieces = casts.iter().map(Cast::pieces).fold(0, u64::saturating_add);
        let work = pieces.saturating_mul(WORK_PER_SILHOUETTE_ELEMENT);
        let most = u64::try_from(MAX_SILHOUETTE_ELEMENTS).unwrap_or(u64::MAX);
        let outline = if pieces > most {
            Err("too many pieces of outline")
        } else if work > self.work_left() || !self.charge(work, who) {
            Err("no work left in the frame for its outline")
        } else {
            let mut all = Silhouette::default();
            casts.iter().for_each(|cast| cast.add_to(&mut all, tolerance));
            let outline = if all.elements() > MAX_SILHOUETTE_ELEMENTS { None } else { all.united() };
            outline.filter(|path| !path.is_empty()).ok_or("its outline could not be made one")
        };
        match outline {
            Ok(outline) => vec![Cast::Fill(outline, false)],
            Err(why) => {
                self.cx.note(SkipKind::ShadowApproximate, || format!("{}: a see-through shadow is darker where its parts overlap: {why}", who()));
                casts
            }
        }
    }

    /// Paints a shadow's casts: blurred when the target can and the frame has room, else hard-edged, with the layer's cost counted.
    fn paint_shadow(&mut self, sc: &ShapeCtx<'_>, shadow: &ShadowLook, casts: &[Cast], blur: (f64, bool, f64), who: &dyn Fn() -> String) {
        let (sigma, cut, reach_px) = blur;
        let cx = self.cx;
        let paint = Paint::Solid(shadow.color);
        let draw = |canvas: &mut T| {
            crate::fault::strike_in_layer(cx, &sc.at);
            for cast in casts {
                match cast {
                    Cast::Fill(p, even_odd) => canvas.fill(p, &paint, *even_odd),
                    Cast::Stroke { path, pen, .. } => canvas.stroke(path, pen, &paint),
                }
            }
        };
        // What the layer would cost, counted against the frame's pixels: the rasteriser keeps every layer until the frame is finished. A target that cannot blur (an EMF) pays nothing, and an SVG's filter is a cost to the viewer much as a raster layer is to us.
        let area = (sigma > 0.0).then(|| casts.iter().map(Cast::bounds).reduce(|a, b| a.union(b))).flatten();
        let cost = area.map_or(0, |a| self.canvas.blur_layer_pixels(a, reach_px));
        let room = self.blur_pixels.saturating_add(cost) <= MAX_BLUR_PIXELS_PER_FRAME;
        if sigma > 0.0 && sigma.is_finite() && self.blurs < MAX_BLURS_PER_FRAME && room && self.canvas.can_blur() {
            self.blurs += 1;
            self.blur_pixels = self.blur_pixels.saturating_add(cost);
            if cut {
                let at = MAX_BLUR_SPREAD_PX / (3.0 * self.blur_px_per_inch()) * SHADOW_BLUR_DEVIATIONS;
                cx.note(SkipKind::ShadowApproximate, || {
                    format!("{}: a blur of {} inches drawn as one of {at:.3} to bound its cost", who(), shadow.blur)
                });
            }
            self.canvas.blurred(sigma, draw);
        } else {
            if sigma > 0.0 {
                // A target that cannot blur flattens every blur; one that can runs out of room.
                let kind = if self.canvas.can_blur() { SkipKind::ShadowApproximate } else { SkipKind::BlurFlattened };
                cx.note(kind, || format!("{}: a blurred shadow drawn hard-edged", who()));
            }
            draw(self.canvas);
        }
    }

    /// What a shape's line (`local`, in the shape's frame) casts: its shaft as it is drawn, shortened under the marks at its ends, and the marks. The line's width, and with it its dashes
    /// and bands, is taken by the shadow's scale. `ready` is the line made ready, `filled` whether the shape has a fill and `reach_px` how far a blur reaches. What the target would not
    /// show is left out.
    fn shadow_of_line(
        &mut self,
        sc: &ShapeCtx<'_>,
        line: &LineLook,
        local: &BezPath,
        place: &Place,
        (ready, filled, reach_px): (Option<&PreparedLine>, bool, f64),
        who: &dyn Fn() -> String,
    ) -> Vec<Cast> {
        let ppi = self.px_per_inch.max(1.0e-9);
        let widths_at = |scale: f64| dash::Widths::of((line.weight * scale).min(MAX_STROKE_PX / ppi), self.hairline());
        let (own, widths) = (widths_at(1.0), widths_at(place.widths));
        let margin = widths.drawn * ppi + reach_px;
        let whole = place.shape * local.clone();
        let whole_seen = matches!(self.canvas.check(&whole, margin), Ok(true));
        // A line out of view was not made ready, and its shadow may be in view all the same.
        let planned = if ready.is_none() && whole_seen { self.ends_out_of_view(sc, line, local, own, who) } else { None };
        let ends = match ready {
            Some(ready) => ready.ends.as_ref(),
            None => planned.as_ref(),
        };
        let shaft = ends.map_or(whole, |ends| place.paper * ends.shaft.clone());
        let mut casts = Vec::new();
        if matches!(self.canvas.check(&shaft, margin), Ok(true)) {
            let tiles = if line.pattern == 254 {
                let drawn = ends.map_or_else(|| sc.to_paper * local.clone(), |ends| ends.shaft.clone());
                self.shadow_of_tiles(line, &drawn, (sc.page.scale, own.unit), (place, widths.drawn, reach_px), who)
            } else {
                None
            };
            // Tiles on top of the line lie over the line itself.
            let (on_top, tiles) = tiles.unwrap_or((true, Vec::new()));
            if on_top {
                casts = self.shadow_of_shaft(line, shaft, widths, who);
            }
            casts.extend(tiles);
        }
        if let Some(ends) = ends {
            casts.extend(self.shadow_marks(ends, place, filled, (widths, reach_px), who));
        }
        casts
    }

    /// What the shaft of a line casts along `path`, which lies where the shadow does: its stroke with its dashes, or its bands. They are charged as the line's own are.
    fn shadow_of_shaft(&mut self, line: &LineLook, path: BezPath, widths: dash::Widths, who: &dyn Fn() -> String) -> Vec<Cast> {
        let shaft = Shaft::of(line, widths, &path, self.px_per_inch.max(1.0e-9));
        let work = shaft.dash_work().saturating_add(shaft.path_work(&path));
        if !self.charge(work, who) {
            return Vec::new();
        }
        let dashes = shaft.plan.dashes;
        if shaft.bands.is_empty() {
            return vec![Cast::Stroke { path, pen: shaft.plan.stroke, dashes }];
        }
        let bands = shaft.bands_along(&path, self.shadow_tolerance()).into_iter();
        bands
            .map(|(path, pen)| match pen {
                Some(pen) => Cast::Stroke { path, pen, dashes },
                None => Cast::Fill(path, false),
            })
            .collect()
    }

    /// What the tiles of a line whose pattern is a master cast, and whether they lie on top of the line, which casts too: `shaft` is the line's, on paper as it is drawn, `size`
    /// what its tiles are sized by ([`Frame::line_tiles`]), and `width` what their outlines of no weight of their own are stroked with in the shadow. `None` when the solid stroke is to cast in their place, for a line
    /// drawn solid itself and, with a row that says so, where the frame has no room for the tiles once more.
    fn shadow_of_tiles(
        &mut self,
        line: &LineLook,
        shaft: &BezPath,
        size: (f64, f64),
        (place, width, reach_px): (&Place, f64, f64),
        who: &dyn Fn() -> String,
    ) -> Option<(bool, Vec<Cast>)> {
        match self.tiles_cast(line, shaft, size, (place, width, reach_px), who) {
            Ok(casts) => Some(casts),
            Err(Untiled::AsDrawn) => None,
            Err(Untiled::Said(why)) => {
                self.cx.note(SkipKind::ShadowApproximate, || format!("{}: the shadow of line pattern 254 drawn solid: {why}", who()));
                None
            }
        }
    }

    /// The tiles of a line as casts, each copy built, counted and charged as those of the line are, and held to the pieces a see-through shadow is made one from. What the
    /// target would not show is left out.
    fn tiles_cast(
        &mut self,
        line: &LineLook,
        shaft: &BezPath,
        size: (f64, f64),
        (place, width, reach_px): (&Place, f64, f64),
        who: &dyn Fn() -> String,
    ) -> Result<(bool, Vec<Cast>), Untiled> {
        let no_work = || Untiled::Said("no work left in the frame for its tiles");
        let (_, _, units) = self.pattern_master(line.pattern_use.as_ref(), custom_pattern::line_mode).map_err(|_| Untiled::AsDrawn)?;
        if units > self.work_left() {
            return Err(no_work());
        }
        let LineTiles { tile, copies, on_top, scaled } = self.line_tiles(line, shaft, size, who).map_err(|_| Untiled::AsDrawn)?;
        let width = self.weightless_width(scaled, width);
        if copies.iter().map(|copy| copy.elements(&tile)).fold(0, usize::saturating_add) > MAX_SILHOUETTE_ELEMENTS {
            return Err(Untiled::Said("too many pieces of outline"));
        }
        let (_, drawing) = super::tiles::copies_work(tile.rows_each(), copies.len()).map_err(|_| Untiled::AsDrawn)?;
        if drawing > self.work_left() {
            return Err(no_work());
        }
        self.charge_copies(tile.rows_each(), copies.len(), who).map_err(|_| Untiled::AsDrawn)?;
        let mut casts = Vec::new();
        let most = MAX_STROKE_PX / self.px_per_inch.max(1.0e-9);
        for copy in &copies {
            let (parts, to_paper) = copy.parts(&tile);
            let cast = tile_casts(parts, place.paper * to_paper, |weight| self.piece_width(weight, place.widths, width).min(most));
            casts.extend(cast.into_iter().filter(|cast| self.shows(cast, reach_px)));
        }
        Ok((on_top, casts))
    }

    /// The marks of a line that is wholly out of view, which [`Frame::prepare_line`] left unplanned, for the shadow that is not out of view. `None` for a line with no marks and for one
    /// that is not just out of view (an out-of-range outline has none, and its painting has said it is left out).
    fn ends_out_of_view(
        &mut self,
        sc: &ShapeCtx<'_>,
        line: &LineLook,
        local: &BezPath,
        widths: dash::Widths,
        who: &dyn Fn() -> String,
    ) -> Option<ends::Ends> {
        if !line.has_ends() {
            return None;
        }
        let paper = sc.to_paper * local.clone();
        if !matches!(self.canvas.check(&paper, widths.drawn * self.px_per_inch.max(1.0e-9)), Ok(false)) {
            return None;
        }
        self.plan_ends(line, (&paper, None), (widths, sc.page.scale), who)
    }

    /// What the marks at a line's ends cast, in the order [`Frame::paint_line`] paints them: the solid parts, the filled sections of a custom end, the insides of the hollow parts, the
    /// outlines, and the shapes of a DiaCraft end. **A hollow part's inside casts only where the shape has a fill** (`filled`); with none, what is behind shows inside the mark, and only
    /// its outline casts. Each lies where the shadow places what is on paper, and is dropped when the target would not show it within `reach_px`, the blur's reach. `widths` are the
    /// line's in the shadow, which the marks are outlined by.
    fn shadow_marks(
        &mut self,
        ends: &ends::Ends,
        place: &Place,
        filled: bool,
        (widths, reach_px): (dash::Widths, f64),
        who: &dyn Fn() -> String,
    ) -> Vec<Cast> {
        let ppi = self.px_per_inch.max(1.0e-9);
        let placed = |path: &BezPath| place.paper * path.clone();
        let mut casts = vec![Cast::Fill(placed(&ends.fill), false), Cast::Fill(placed(&ends.fill_even_odd), true)];
        // One fill for each closed part, as when the line is painted, and counted as work before it is made.
        if filled && !ends.hollow.is_empty() {
            let parts = u64::try_from(ends.hollow.len()).unwrap_or(u64::MAX);
            if self.charge(parts.saturating_mul(WORK_PER_END_FILL), who) {
                casts.extend(ends.hollow.iter().map(|region| Cast::Fill(placed(region), true)));
            }
        }
        casts.push(Cast::Stroke { path: placed(&ends.strokes), pen: mark_pen(widths), dashes: 0 });
        for part in &ends.parts {
            casts.push(Cast::Fill(placed(&part.fill), true));
            if !part.stroke.is_empty() {
                // A width that is held to the widest a stroke is drawn is said where the line is painted.
                let (pen, _) = self.part_pen(part, place.widths, widths, ppi);
                casts.push(Cast::Stroke { path: placed(&part.stroke), pen, dashes: 0 });
            }
        }
        casts.retain(|cast| self.shows(cast, reach_px));
        casts
    }
}

/// What one copy of a line pattern's tile casts, placed by `at`: the shapes it paints, each filled and outlined `width` of its own weight wide, as they are painted.
fn tile_casts(parts: &[Part], at: Affine, width: impl Fn(f64) -> f64) -> Vec<Cast> {
    let mut casts = Vec::new();
    for part in parts {
        if part.fill_colour.is_some() && !part.fill.is_empty() {
            casts.push(Cast::Fill(at * part.fill.clone(), true));
        }
        if part.stroke_colour.is_some() && !part.stroke.is_empty() {
            let (cap, join) = dash::cap_and_join(part.cap);
            let pen = kurbo::Stroke::new(width(part.weight)).with_caps(cap).with_join(join).with_miter_limit(dash::MITRE_LIMIT);
            casts.push(Cast::Stroke { path: at * part.stroke.clone(), pen, dashes: 0 });
        }
    }
    casts
}
