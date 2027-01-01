//! A fill or a line drawn with a master as its pattern.
//!
//! A `FillPattern` or `LinePattern` of 254 whose formula is `USE("<name>")` names a master, found as a custom line end's is (`custom_end.rs`).
//! Its `PatternFlags` say **by their bits** (not MS-VSDX's short table) what it is and how it covers: 4 a fill pattern ([`Tiling`]),
//! 1 a line pattern ([`Along`]). The tile, its size on a line, its formats, its origin, the copies along a line and the caps are DiaCraft's rules
//! `docs/commands/stencils.md`. What cannot be drawn paints the fill's
//! foreground or a solid line, and the frame says so ([`crate::SkipKind::CustomPattern`]). A `USE` inside a pattern master is not followed:
//! its shape paints its own foreground.

mod bend;
mod colours;
mod dashes;
mod laid;
mod leg;
mod on_line;
mod polyline;
mod solid;
mod tile;
mod why;
mod worn;

pub use colours::TileColours;
pub use dashes::PatternDashes;
pub use worn::{WornPattern, worn_fill_patterns};

pub(crate) use colours::Mark;
pub(crate) use laid::Laid;
pub(crate) use on_line::OnLine;
pub(crate) use tile::Tile;
pub(crate) use why::Why;

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Document, Master, Owner, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::corners;
use diacraft_geom::{combined_fill, finite_or_zero, kurbo::Size};
use kurbo::{Affine, BezPath, Rect};

use crate::cells::geometry;
use crate::cells::read::{Cx, sheet_of};
use crate::cells::style::{FillLook, Looks};
use crate::frames::frame::local_transform;
use crate::frames::limits::{MAX_PATTERN_DEPTH, MAX_PATTERN_ROWS, MAX_PATTERN_SECTIONS, MAX_PATTERN_SHAPES};
use crate::frames::skips::SkipKind;
use crate::painting::line::custom_end::{self, Caps, Count, Refusal};

/// The bit of `PatternFlags` that makes a master a line pattern.
const IS_LINE: u32 = 1;
/// The bit that makes it a fill pattern.
const IS_FILL: u32 = 4;
/// A fill's bits: one centred copy, one stretched copy (both set: centred), scaled with the page. No bit repeats the tile.
const FILL_CENTRE: u32 = 0x1000;
const FILL_STRETCH: u32 = 0x2000;
const FILL_SCALED: u32 = 0x4000;
/// A line's bits: the mode (0, 16, 32, 48) and scaled with the page.
const LINE_MODE: u32 = 0x30;
const LINE_TILED: u32 = 16;
const LINE_STRETCHED: u32 = 32;
const LINE_ON_TOP: u32 = 48;
const LINE_SCALED: u32 = 64;

/// The caps a pattern master is counted against before it is built.
const PATTERN_CAPS: Caps = Caps { sections: MAX_PATTERN_SECTIONS, rows: MAX_PATTERN_ROWS, shapes: MAX_PATTERN_SHAPES, depth: MAX_PATTERN_DEPTH };

/// How far a coordinate of a copy may be from the origin, in paper inches: past it a copy is one no target draws.
const MOST_REACH: f64 = 1.0e7;

/// The most pixels a tile's picture has on its long side.
pub(crate) const MAX_TILE_PICTURE_PX: u32 = 512;

/// The length of a side of a tile's box that has none, in paper inches under the master's own scale.
const SIDE_OF_NO_LENGTH_IN: f64 = 1.0;
/// A side of a tile's box shorter than this on paper, in inches, is one of no length.
const NO_LENGTH_IN: f64 = 1.0e-6;

/// How a fill pattern covers its fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tiling {
    Repeat,
    Centre,
    Stretch,
}

/// How a line pattern covers its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Along {
    /// Mode 0: copies bent to the line, each as long as its share of it, and cut at its corners.
    Bent,
    /// Mode 16: copies placed and turned as a whole, not bent.
    Tiled,
    /// Mode 32: one copy over the whole line.
    Stretched,
    /// Mode 48: the line in its own look, and copies placed and turned on top of it.
    OnTop,
}

/// One shape of a tile: its fill and its outline in the tile's frame (the master's page, its drawing units), each with the colour its own cells give, and its line's weight and cap.
#[derive(Clone, Debug)]
pub(crate) struct Part {
    pub fill: BezPath,
    pub fill_colour: Option<Rgba>,
    pub stroke: BezPath,
    pub stroke_colour: Option<Rgba>,
    /// Paper inches.
    pub weight: f64,
    pub cap: u8,
}

/// How a fill pattern's tile covers a fill, as a file that holds the tile as a picture says it (`style:repeat` of an OpenDocument drawing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileRepeat {
    /// Repeated (no bit).
    Repeat,
    /// One copy at the centre (`&H1000`).
    Centre,
    /// One copy stretched (`&H2000`).
    Stretch,
}

/// A fill pattern master's tile drawn as a solid picture: what a file that cannot hold the master as a pattern shows in its place.
#[derive(Clone, Debug, PartialEq)]
pub struct TilePicture {
    /// The picture, a PNG.
    pub png: Vec<u8>,
    pub repeat: TileRepeat,
    /// The tile's size on paper, in inches, under the master's own scale.
    pub width: f64,
    pub height: f64,
    /// How opaque the fill is as a whole, in percent: the picture has no clear part, and the file says this beside it.
    pub opacity: u8,
}

/// The fill pattern a master's flags say: how it covers and whether it scales with the page; `None` for a master that is no fill pattern.
pub(crate) fn fill_mode(flags: u32) -> Option<(Tiling, bool)> {
    if flags & IS_FILL == 0 {
        return None;
    }
    let tiling = if flags & FILL_CENTRE != 0 {
        Tiling::Centre
    } else if flags & FILL_STRETCH != 0 {
        Tiling::Stretch
    } else {
        Tiling::Repeat
    };
    Some((tiling, flags & FILL_SCALED != 0))
}

/// The line pattern a master's flags say; `None` for a master that is no line pattern.
pub(crate) fn line_mode(flags: u32) -> Option<(Along, bool)> {
    if flags & IS_LINE == 0 {
        return None;
    }
    let along = match flags & LINE_MODE {
        LINE_TILED => Along::Tiled,
        LINE_STRETCHED => Along::Stretched,
        LINE_ON_TOP => Along::OnTop,
        _ => Along::Bent,
    };
    Some((along, flags & LINE_SCALED != 0))
}

/// Whether every place of `held` is one that a target draws ([`MOST_REACH`]).
fn is_within_reach(held: Rect) -> bool {
    [held.x0, held.y0, held.x1, held.y1].iter().all(|c| c.is_finite() && c.abs() <= MOST_REACH)
}

/// The master a cell's `USE` names (`Cx::master_by_use`).
pub(crate) fn find<'c>(cx: &'c Cx<'_, '_>, used: Option<&Arc<str>>) -> Result<&'c Master, Why> {
    used.and_then(|name| cx.master_by_use(name)).ok_or(Why::NotFound)
}

/// Counts `master` against the caps of a pattern before anything is built (`custom_end::count`).
pub(crate) fn count(cx: &Cx<'_, '_>, master: &Master) -> Result<Count, Why> {
    custom_end::count(cx, master, &PATTERN_CAPS).map_err(Why::Master)
}

/// A cell of the master's page that holds a positive number, or `None`.
pub(crate) fn positive(cx: &Cx<'_, '_>, master: u32, name: &str) -> Option<f64> {
    let n = cx.num(&SheetRef::Master(master), name);
    (n.is_finite() && n > 0.0).then_some(n)
}

/// The box that a fill repeats, from the box of the master's top shapes: a side of no length is 1 inch on paper under the master's own scale, from the line's place up or to the
/// right. So a level line stands at the lower edge of its tile, and an upright one at the left edge.
fn tile_box(frame: Rect, own_scale: f64) -> Result<Rect, Why> {
    if !frame.is_finite() {
        return Err(Why::Unusable);
    }
    let (least, none) = (SIDE_OF_NO_LENGTH_IN / own_scale, NO_LENGTH_IN / own_scale);
    let mut out = frame;
    if out.width() < none {
        out = Rect::new(out.x0, out.y0, out.x0 + least, out.y1);
    }
    if out.height() < none {
        out = Rect::new(out.x0, out.y0, out.x1, out.y0 + least);
    }
    out.is_finite().then_some(out).ok_or(Why::Unusable)
}

/// The box that a pattern is laid by, a fill's, a line's and a line end's alike: that of its one top shape (`shapes`), or the page from (0, 0) to its width and height for two or more, and the box of them all when
/// the page has no positive width or height.
pub(crate) fn laid_box(shapes: Rect, top_count: usize, page: (Option<f64>, Option<f64>)) -> Rect {
    match page {
        (Some(width), Some(height)) if top_count >= 2 => Rect::new(0.0, 0.0, width, height),
        _ => shapes,
    }
}

/// The top shapes of the master `owner`, in their order, without the deleted ones. A guide counts, though it is not drawn: one shape beside a guide is laid by the page.
pub(crate) fn held_tops(cx: &Cx<'_, '_>, owner: Owner) -> Vec<ShapeRef> {
    let tops = cx.res.shapes(owner).map_or(0, |tops| tops.len());
    let refs = (0..tops).filter_map(|i| u32::try_from(i).ok()).map(|i| ShapeRef::top(owner, i));
    refs.filter(|top| cx.res.shape(top).is_some_and(|shape| !shape.del)).collect()
}

/// The paint of a tile's fill from its shape's look: the foreground, or a gradient's first stop, or a hatch's marks; a `USE` here is not followed (its foreground).
fn plain_colour(look: &FillLook) -> Option<Rgba> {
    match look {
        FillLook::None => None,
        FillLook::Solid(c) => Some(*c),
        FillLook::Gradient(spec) => spec.stops.first().map(|s| s.color),
        FillLook::Pattern { fore, .. } | FillLook::Custom { fore, .. } => Some(*fore),
    }
}

/// Builds the shapes of `master`, counted by [`count`], in the master's page drawing units; the tile is the box of its one top shape, or the master's page from (0, 0) for two or more.
/// The only top shape is laid in its own frame, for a fill and for a line alike: its turn, its flips and its place on the page do not count, and those of its members do.
/// `rows_left` is what the frame may still build. The caps the count held the rows to hold them again by the paths they make: a master of one row of 50,000 points is past them.
pub(crate) fn build(cx: &Cx<'_, '_>, master: &Master, rows_left: usize) -> Result<Tile, Why> {
    let rows_left = rows_left.min(PATTERN_CAPS.built_rows());
    let owner = Owner::Master(master.id);
    let who = || "a pattern's master".to_owned();
    let tops = held_tops(cx, owner);
    let top_count = tops.len();
    let mut stack: Vec<(ShapeRef, Affine, usize)> = tops.into_iter().rev().map(|top| (top, Affine::IDENTITY, 0)).collect();
    let (mut parts, mut rows) = (Vec::new(), 0usize);
    let mut frame: Option<Rect> = None;
    let in_its_own_frame = top_count == 1;
    while let Some((at, parent, depth)) = stack.pop() {
        let Some(shape) = cx.res.shape(&at) else { continue };
        if shape.del || shape.kind == ShapeType::Guide || depth >= MAX_PATTERN_DEPTH {
            continue;
        }
        let sheet = sheet_of(&at);
        let affine = if depth == 0 && in_its_own_frame { Affine::IDENTITY } else { parent * local_transform(cx, &sheet) };
        let size = Size::new(finite_or_zero(cx.num(&sheet, "Width")), finite_or_zero(cx.num(&sheet, "Height")));
        if depth == 0 {
            let held = affine.transform_rect_bbox(size.to_rect());
            frame = Some(frame.map_or(held, |all| all.union(held)));
        }
        let Some(geom) = geometry::build(cx, &sheet, size, rows_left.saturating_sub(rows), &who) else { return Err(Why::Master(Refusal::PastCaps)) };
        rows = rows.saturating_add(geom.rows);
        let fill = Looks::fill(cx, &sheet, None, &who);
        if matches!(fill, FillLook::Custom { .. }) {
            cx.note(SkipKind::CustomPattern, || "a pattern inside a pattern's master is not followed: its foreground is painted".to_owned());
        }
        let line = Looks::line(cx, &sheet, None, &who);
        let rounding = cx.num(&sheet, "Rounding").max(0.0);
        let rounded = |p: &BezPath| if rounding > 0.0 { corners::round(p, rounding) } else { p.clone() };
        let no_fill = matches!(fill, FillLook::None);
        let filled = rounded(&combined_fill(geom.sections.iter().filter(|s| s.flags.paint(no_fill).fill).map(|s| (&s.fill, s.flags))));
        let mut outline = BezPath::new();
        if line.is_some() {
            for section in geom.sections.iter().filter(|s| s.flags.paint(false).stroke) {
                outline.extend(rounded(&section.stroke).elements().iter().copied());
            }
        }
        let part = Part {
            fill: affine * filled,
            fill_colour: plain_colour(&fill),
            stroke: affine * outline,
            stroke_colour: line.as_ref().map(|l| l.color),
            // The stroke's own weight, on paper: none where it has no line, or a weight that cannot be read.
            weight: line.as_ref().map_or(0.0, |_| finite_or_zero(cx.num(&sheet, "LineWeight")).max(0.0)),
            cap: line.as_ref().map_or(0, |l| l.cap),
        };
        if !(part.fill.is_empty() && part.stroke.is_empty()) {
            parts.push(part);
        }
        for i in (0..shape.children.len()).rev() {
            if let Ok(i) = u32::try_from(i) {
                stack.push((at.child(i), affine, depth + 1));
            }
        }
    }
    let reach = parts.iter().flat_map(|p| [&p.fill, &p.stroke]).filter(|p| !p.is_empty()).map(|p| p.control_box()).reduce(|a, b| a.union(b));
    let Some(reach) = reach else { return Err(Why::Master(Refusal::NoGeometry)) };
    if !is_within_reach(reach) {
        return Err(Why::Unusable);
    }
    let own_scale = positive(cx, master.id, "PageScale").unwrap_or(1.0) / positive(cx, master.id, "DrawingScale").unwrap_or(1.0);
    if !(own_scale.is_finite() && own_scale > 0.0) {
        return Err(Why::Unusable);
    }
    let page_width = positive(cx, master.id, "PageWidth");
    let page_height = positive(cx, master.id, "PageHeight");
    // A fill and a line are laid by the box of the one top shape, or by the page for two or more. A side of no length is an inch for a fill; a line takes the width of the page for it.
    let laid = laid_box(frame.unwrap_or(reach), top_count, (page_width, page_height));
    let cell = tile_box(laid, own_scale)?;
    let frame = if laid.width() > 0.0 { laid } else { Rect::new(0.0, laid.y0, page_width.unwrap_or_else(|| reach.width()), laid.y1) };
    Ok(Tile { cell, middle: laid.center(), frame, own_scale, parts, reach, rows })
}

/// The tile of the fill pattern master named `name` (its `NameU` or `UniqueID`), drawn as a picture of at most `most_px` pixels on its long side (and at most 300 to the inch), its shapes in the
/// colors that a shape wearing it in `colours` gives them, on a clear ground, as a copy of the pattern is drawn on a page. The picture is the tile's box, its lower-left corner at the
/// picture's, and its size the box's on paper. The picture of a tile that repeats shows what the neighbours draw into its box, too, and that of a centred one has the
/// middle of the shape in its own. `None` for a name no master has, a master that is no fill pattern,
/// one past the caps or with nothing to draw, and a tile with no size.
pub fn fill_tile_picture(doc: &Document, name: &str, most_px: u32, colours: TileColours) -> Option<TilePicture> {
    use crate::painting::target::{Paint, Target};
    let mut ctx = crate::cells::read::eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    let master = cx.master_by_use(name)?;
    let (tiling, _) = fill_mode(master.pattern_flags.unwrap_or(0))?;
    count(&cx, master).ok()?;
    let tile = build(&cx, master, usize::MAX).ok()?;
    let (width, height) = (tile.cell.width() * tile.own_scale, tile.cell.height() * tile.own_scale);
    let most = f64::from(most_px.clamp(1, MAX_TILE_PICTURE_PX));
    let ppi = (most / width.max(height)).min(300.0);
    if !(ppi.is_finite() && ppi > 0.0 && width > 0.0 && height > 0.0) {
        return None;
    }
    let px = |v: f64| (v * ppi).ceil().clamp(1.0, most) as u16;
    let (pw, ph) = (px(width), px(height));
    let mut canvas = crate::painting::canvas::Canvas::new(pw, ph, Affine::new([ppi, 0.0, 0.0, -ppi, 0.0, f64::from(ph)]));
    // (The ground reaches a pixel past every side, so that no pixel of the edge is partly covered.)
    let (over, under) = (1.0 / ppi, -1.0 / ppi);
    let paper = kurbo::Rect::new(under, under, f64::from(pw) / ppi + over, f64::from(ph) / ppi + over);
    canvas.fill(&kurbo::Shape::to_path(&paper, 0.1), &Paint::Solid(solid::ground()), true);
    let whole = solid::whole(&tile.parts, colours);
    let copies = tile.picture_copies(tiling, Size::new(f64::from(pw) / ppi, f64::from(ph) / ppi));
    for (copy, part) in copies.iter().flat_map(|copy| tile.parts.iter().map(move |part| (copy, part))) {
        let place = Affine::scale(tile.own_scale) * *copy;
        if let Some(colour) = part.fill_colour.map(|own| solid::within(colours.of(own, Mark::Fill), whole)) {
            let path = place * part.fill.clone();
            if !path.is_empty() && matches!(canvas.check(&path, 0.0), Ok(true)) {
                canvas.fill(&path, &Paint::Solid(colour), true);
            }
        }
        if let Some(colour) = part.stroke_colour.map(|own| solid::within(colours.of(own, Mark::Line), whole)) {
            let path = place * part.stroke.clone();
            let width = crate::painting::line::dash::Widths::of(part.weight, 1.0 / ppi).drawn;
            if !path.is_empty() && matches!(canvas.check(&path, width * ppi), Ok(true)) {
                let (cap, join) = crate::painting::line::dash::cap_and_join(part.cap);
                let pen = kurbo::Stroke::new(width).with_caps(cap).with_join(join).with_miter_limit(crate::painting::line::dash::MITRE_LIMIT);
                canvas.stroke(&path, &pen, &Paint::Solid(colour));
            }
        }
    }
    let pixels = crate::output::export::unpremultiply(&canvas.finish());
    let png = crate::output::export::encode_png(u32::from(pw), u32::from(ph), &pixels, Some(ppi)).ok()?;
    let repeat = match tiling {
        Tiling::Repeat => TileRepeat::Repeat,
        Tiling::Centre => TileRepeat::Centre,
        Tiling::Stretch => TileRepeat::Stretch,
    };
    Some(TilePicture { png, repeat, width, height, opacity: solid::percent(whole) })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/render/src/painting/fill/custom_pattern/kani_proofs.rs"]
mod kani_proofs;
