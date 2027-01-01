//! The grid and the rulers: overlays on the drawing area, turned on and off from the View tab.
//!
//! The grid's lines are the engine's (`diacraft_engine::snap::GridCells::look`): the finest pitch and the major of each axis in the page's
//! unit, at the zoom and the display's scaling, and which of the four grays each line takes;
//! they are the lines a drag snaps to. This file draws them one device pixel wide and solid
//! at every scaling, a line between two pixels shared by both so that the two darken the paper by what one pixel would, with no move to
//! whole pixels, clipped to the page, under the shapes, and only in the part of the page in
//! view. The rulers follow,
//! their ticks at whole multiples of the engine's steps counted from the ruler's zero (`ruler_ticks`), so that their
//! numbers are round numbers of the page's unit. Neither overlay is page content, so `render` and the exports draw neither.

mod ruler_cache;

use diacraft_engine::snap::{GridLook, Marks, RulerSteps, counts_in_halves, next_number_step, next_ruler_step, ruler_number_room, ruler_steps};
use diacraft_units::Unit;
use egui::epaint::Mesh;
use egui::{Align2, Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};

use self::ruler_cache::{RulerKey, ruler_cache};
use super::page_drawing::{PageFrame, PageSettings};
use super::view::View;
use crate::panes::measure::regional;
use crate::window::theme::{self, Tokens};

/// The ruler's thickness, in points.
pub const RULER_THICKNESS: f32 = 22.0;

/// What a grid line's pitch that is not a number reads as.
const BASE_PITCH: f64 = 0.125;

/// The most steps a search over a ruler's steps takes: a bound for a hostile zoom or scale, which a finite one ends far sooner.
const MOST_STEPS: i32 = 48;

/// The length of a tick between two numbers, as a share of the ruler's thickness (18 eighteenths are the whole of it): that of the first run of ticks under
/// the numbers, of the second and on, and of every finer one, the runs counted down the ruler's ladder (`runs_under`).
const RANK_SHARES: [f32; 4] = [11.0 / 18.0, 9.0 / 18.0, 6.0 / 18.0, 4.0 / 18.0];
const FINEST_SHARE: f32 = 2.0 / 18.0;

/// How far a number's glyphs stand in from the edge of the ruler they are written at, and how short of their foot the longest tick between two numbers ends, in points.
const NUMBER_INSET: f32 = 1.0;
const CLEAR_OF_NUMBERS: f32 = 1.0;

/// The most lines or ticks one axis draws: a hostile spacing or zoom cannot make a frame draw millions.
const MAX_MARKS: usize = 4_000;

/// A share of a device pixel below which a line leaves the pixel as it is: under one level of opacity in 255, and a fifth of a level of gray.
const LEAST_COVER: f32 = 1.0 / 255.0;

/// The fewest and the most decimals a ruler's number takes: three tell apart the numbers of every unit at the usual zooms, and a unit as large as a mile or a
/// kilometre on a page at 1:1 has numbers millionths of a unit apart.
const LABEL_DECIMALS: (i32, i32) = (3, 12);

/// The grid the window draws on each axis: the snap's (`diacraft_engine::snap::GridCells::look`), which follows the drawing's units and
/// scale and the display's scaling, so that a drag snaps to the lines that are drawn. `None` on an axis with no line (a fixed
/// grid of spacing 0).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GridLines {
    pub x: Option<GridLook>,
    pub y: Option<GridLook>,
    /// The screen's device pixels to a point (egui's `pixels_per_point`): each line is one of them wide.
    pub ppp: f32,
}

/// One tick of a ruler: where it falls on paper, the number written at it (only every few ticks has one), and how long it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    /// Paper inches from the page's left edge (or its bottom edge).
    pub paper: f64,
    pub label: Option<String>,
    /// Its length as a share of the ruler's thickness, 1 at a number.
    pub share: f32,
}

/// How one ruler counts: in which unit, at what scale, and from where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RulerAxis {
    /// The unit the numbers are in (`DrawingScale`'s `U`).
    pub unit: Unit,
    /// Paper inches over drawing inches.
    pub drawing_scale: f64,
    /// Where zero falls, in drawing inches from the page's edge (`XRulerOrigin`, `YRulerOrigin`).
    pub origin: f64,
}

/// Which side a ruler lies along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Top,
    Left,
}

/// The values `origin + k * pitch` that lie in `lo..=hi`, at most [`MAX_MARKS`] of them, each with its `k`.
fn marks(axis: Marks, lo: f64, hi: f64) -> impl Iterator<Item = (i64, f64)> {
    let pitch = if axis.pitch > 0.0 && axis.pitch.is_finite() { axis.pitch } else { BASE_PITCH };
    let first = ((lo - axis.origin) / pitch).ceil();
    let first = if first.is_finite() { first.clamp(-1.0e15, 1.0e15) as i64 } else { 0 };
    (0..MAX_MARKS as i64).map_while(move |i| {
        let k = first.checked_add(i)?;
        let v = axis.origin + k as f64 * pitch;
        (v <= hi + 1e-9).then_some((k, v))
    })
}

/// The device pixels a line one device pixel wide centred `at` device pixels along covers, and how much of each: **one pixel, whole,
/// when the line is centred on it**, else the two it straddles, whose shares add up to one. Pixel `j` spans `j` to `j + 1`; a share under
/// [`LEAST_COVER`] is left out. `None` for a place that is no number.
pub(crate) fn line_pixels(at: f64) -> Option<[(i64, f32); 2]> {
    let start = at - 0.5;
    if !start.is_finite() || start.abs() > 1.0e15 {
        return None;
    }
    let first = start.floor();
    let into = (start - first) as f32;
    Some([(first as i64, 1.0 - into), (first as i64 + 1, into)])
}

/// Adds one line of level `level`, one device pixel wide, across the whole of `span` (points), at `at` device pixels along the other axis, to `mesh`:
/// each pixel it covers a quad of the level's gray made as transparent as the pixel is uncovered (`horizontal`: the line runs along x, and `at` is down).
fn add_line(mesh: &mut Mesh, at: f64, span: (f32, f32), ppp: f32, t: &Tokens, level: usize, horizontal: bool) {
    let Some(pixels) = line_pixels(at) else { return };
    for (pixel, share) in pixels {
        if share < LEAST_COVER {
            continue;
        }
        let (from, to) = (pixel as f32 / ppp, (pixel as f32 + 1.0) / ppp);
        let rect = if horizontal {
            Rect::from_min_max(pos2(span.0, from), pos2(span.1, to))
        } else {
            Rect::from_min_max(pos2(from, span.0), pos2(to, span.1))
        };
        mesh.add_colored_rect(rect, t.grid_share(level, share));
    }
}

/// Paints the grid `lines` over the page `frame`, clipped to the page and to the drawing area, on a screen of `lines.ppp` device pixels to a point: the
/// lines of each gray in one mesh, the lightest first, so that a darker line is over a lighter one where two cross. → how many lines were drawn across
/// and down.
pub(crate) fn paint_grid(
    painter: &Painter,
    t: &Tokens,
    view: &View,
    area: Rect,
    frame: &PageFrame,
    s: &PageSettings,
    lines: &GridLines,
) -> (usize, usize) {
    let clip = frame.rect.intersect(area);
    if clip.width() <= 0.0 || clip.height() <= 0.0 {
        return (0, 0);
    }
    let ppp = if lines.ppp.is_finite() && lines.ppp > 0.0 { lines.ppp } else { 1.0 };
    let painter = painter.with_clip_rect(clip);
    let (w, h) = s.size;
    // Only the lines of the part of the page in view: at a high zoom the page holds far more lines than the screen shows.
    let (lo, hi) = view.visible(area);
    // A paper that goes past the area on every side is all there is to see, whatever the page's size: that of a page this near, and that of a group's window, which has no edge.
    let all = frame.rect.contains_rect(area.expand(1.0));
    let (x0, x1) = if all { (lo.0, hi.0) } else { (lo.0.max(0.0), hi.0.min(w)) };
    let (y0, y1) = if all { (lo.1, hi.1) } else { (lo.1.max(0.0), hi.1.min(h)) };
    let mut meshes: [Mesh; 4] = Default::default();
    let (mut across, mut down) = (0, 0);
    if let Some(look) = lines.x {
        for (i, x) in marks(look.lines, x0, x1) {
            let at = f64::from(view.to_screen(area, (x, 0.0)).x) * f64::from(ppp);
            let level = look.tone(i);
            if let Some(mesh) = meshes.get_mut(level) {
                add_line(mesh, at, (clip.top(), clip.bottom()), ppp, t, level, false);
            }
            across += 1;
        }
    }
    if let Some(look) = lines.y {
        for (i, y) in marks(look.lines, y0, y1) {
            let at = f64::from(view.to_screen(area, (0.0, y)).y) * f64::from(ppp);
            let level = look.tone(i);
            if let Some(mesh) = meshes.get_mut(level) {
                add_line(mesh, at, (clip.left(), clip.right()), ppp, t, level, true);
            }
            down += 1;
        }
    }
    for mesh in meshes.into_iter().rev() {
        if !mesh.is_empty() {
            painter.add(Shape::mesh(mesh));
        }
    }
    (across, down)
}

/// The paper inches over drawing inches of `axis`, 1 where it is none.
fn scale_of(axis: RulerAxis) -> f64 {
    if axis.drawing_scale.is_finite() && axis.drawing_scale > 0.0 { axis.drawing_scale } else { 1.0 }
}

/// The drawing inches in one unit of the ruler `axis`: an inch on a page in feet and inches, a day's inch for the units of time.
fn inches_per(axis: RulerAxis) -> f64 {
    diacraft_engine::lengths::inches_per_unit(diacraft_engine::lengths::ruler_unit(axis.unit))
}

/// The screen points to one unit of the ruler `axis` at `points_per_inch` screen points to a paper inch.
fn points_per_unit(axis: RulerAxis, points_per_inch: f64) -> f64 {
    points_per_inch * scale_of(axis) * inches_per(axis)
}

/// The ticks of a ruler between `lo` and `hi` paper inches, at `points_per_inch` screen points to a paper inch on a display of `scaling` pixels to a point, at the ruler's
/// `density`.
///
/// **Whole numbers from zero.** Zero is the ruler origin, and the ticks lie at whole multiples of the engine's steps counted from it (`ruler_steps`),
/// in the page's own unit, so the numbers written are the multiples and nothing else: a ruler whose zero is 0.37 inch along still reads 0, 1, 2. (The
/// first ruler laid its ticks from the page's edge and subtracted the origin from each, which printed 0.63, 1.63.) The unit is `DrawingScale`'s, so a page in
/// millimetres reads millimetres, and the numbers are at the drawing's scale.
pub(crate) fn ruler_ticks(axis: RulerAxis, points_per_inch: f64, density: f64, scaling: f64, lo: f64, hi: f64) -> Vec<Tick> {
    let (scale, per_unit) = (scale_of(axis), inches_per(axis));
    let origin = if axis.origin.is_finite() { axis.origin } else { 0.0 };
    let ppu = points_per_unit(axis, points_per_inch);
    let Some(steps) = ruler_steps(axis.unit, density, ppu, scaling) else { return Vec::new() };
    let part = steps.tick;
    // A value in units is `paper / (scale * per_unit) - origin / per_unit`.
    let to_value = |paper: f64| paper / (scale * per_unit) - origin / per_unit;
    let (from, to) = (to_value(lo) / part, to_value(hi) / part);
    if !(from.is_finite() && to.is_finite()) {
        return Vec::new();
    }
    let first = from.min(to).ceil().clamp(-1.0e9, 1.0e9) as i64;
    let number = written_step(axis.unit, steps, ppu, (from.min(to) * part, from.max(to) * part));
    let per_number = ((number / part).round() as i64).max(1);
    let runs = runs_under(axis.unit, part, number);
    let whole_feet = number >= 12.0 * (1.0 - 1.0e-9);
    // Two numbers are `number` apart: the decimals they need to read differently.
    let decimals = label_decimals(number);
    let mut ticks = Vec::new();
    for i in 0..2 * MAX_MARKS as i64 {
        let Some(k) = first.checked_add(i) else { break };
        if k as f64 > from.max(to) + 1e-9 || ticks.len() >= MAX_MARKS {
            break;
        }
        let value = k as f64 * part;
        let numbered = k % per_number == 0;
        let share = if numbered { 1.0 } else { tick_share(k, &runs) };
        let label = numbered.then(|| regional(number_words(axis.unit, value, decimals, whole_feet)));
        ticks.push(Tick { paper: (origin + value * per_unit) * scale, label, share });
    }
    ticks
}

/// The distance between the numbers a ruler writes: the engine's, and where the widest number from `shown.0` to `shown.1` would touch the next, the next step that is a
/// whole number of it. The parts of a foot stand 192 points apart and more, and touch at no width.
fn written_step(unit: Unit, steps: RulerSteps, ppu: f64, shown: (f64, f64)) -> f64 {
    let largest = shown.0.abs().max(shown.1.abs());
    let feet = unit == Unit::FeetInches;
    // A number of whole feet writes its feet and a mark.
    let digits = if feet { format!("{:.0}", (largest / 12.0).floor()).len() + 1 } else { format!("{:.0}", largest.floor()).len() };
    let mut step = steps.number;
    for _ in 0..MOST_STEPS {
        if (feet && step < 12.0 * (1.0 - 1.0e-9)) || step * ppu >= ruler_number_room(step, digits, shown.0 < 0.0) {
            break;
        }
        step = next_number_step(unit, step);
    }
    step
}

/// The distances of the runs of ticks under the numbers, in ticks and the coarsest first: each step of the ladder from the `tick` up that divides the distance of the
/// numbers. A step that no tick falls on is `None` and keeps its rank. Where half of the distance is no step of the ladder (5 ft, 500 mm), the half comes
/// first and then the steps that are drawn.
fn runs_under(unit: Unit, tick: f64, number: f64) -> Vec<Option<i64>> {
    let in_ticks = |step: f64| is_whole(step / tick).then(|| (step / tick).round() as i64);
    let mut steps = Vec::new();
    let mut step = tick;
    for _ in 0..MOST_STEPS {
        if step >= number * (1.0 - 1.0e-9) {
            break;
        }
        if is_whole(number / step) {
            steps.push(step);
        }
        step = next_under(unit, step);
    }
    steps.reverse();
    if half_is_a_step(unit, number) {
        return steps.into_iter().map(in_ticks).collect();
    }
    let half = number / 2.0;
    let drawn = steps.into_iter().filter(|step| (step - half).abs() > half * 1.0e-9).filter_map(|step| in_ticks(step).map(Some));
    std::iter::once(in_ticks(half)).chain(drawn).collect()
}

/// The next coarser step under the numbers: from one inch or mile on, a ruler counted in halves goes by 1, 2 and 5, as its numbers do.
fn next_under(unit: Unit, step: f64) -> f64 {
    let whole = matches!(unit, Unit::InchFine | Unit::MileFine) && step >= 1.0 - 1.0e-9;
    next_ruler_step(if whole { Unit::Inch } else { unit }, step)
}

/// Whether half of the distance of the numbers is a step of the ruler's ladder: not for 5, 50 and so on (500 mm, 5 ft, or 5 whole inches far out). The parts of a unit
/// (of a foot, in feet and inches) have their half.
fn half_is_a_step(unit: Unit, number: f64) -> bool {
    let whole = if unit == Unit::FeetInches { 12.0 } else { 1.0 };
    let units = number / whole;
    if counts_in_halves(unit) && units < 1.0 - 1.0e-9 {
        return true;
    }
    let mantissa = units / 10f64.powf(units.log10().floor());
    (mantissa - 5.0).abs() > 1.0e-6
}

/// Whether `ratio` is a whole number of at least 1, but for the arithmetic.
fn is_whole(ratio: f64) -> bool {
    ratio >= 1.0 - 1.0e-9 && (ratio - ratio.round()).abs() <= 1.0e-9 * ratio
}

/// The share of the ruler's thickness of a tick between two numbers, `k` ticks from zero, by the first of the `runs` under the numbers that it falls on.
fn tick_share(k: i64, runs: &[Option<i64>]) -> f32 {
    let rank = runs.iter().position(|every| every.is_some_and(|every| k % every == 0));
    rank.and_then(|rank| RANK_SHARES.get(rank)).copied().unwrap_or(FINEST_SHARE)
}

/// The number at `value` of a ruler in `unit`: feet and inches where the page counts in them, with no inches at steps of `whole_feet`, else the value.
fn number_words(unit: Unit, value: f64, decimals: usize, whole_feet: bool) -> String {
    match unit {
        Unit::FeetInches if whole_feet => format!("{}'", label_with(value / 12.0, 0)),
        Unit::FeetInches => feet_and_inches(value, decimals),
        _ => label_with(value, decimals),
    }
}

/// `inches` as a ruler in feet and inches writes them: `0"`, `0' 3"`, `0' 3.5"`, `1' 0"`, `-0' 6"`.
fn feet_and_inches(inches: f64, decimals: usize) -> String {
    let factor = 10f64.powi(i32::try_from(decimals).unwrap_or(3));
    let rounded = (inches * factor).round() / factor;
    if rounded == 0.0 {
        return "0\"".to_owned();
    }
    let sign = if rounded < 0.0 { "-" } else { "" };
    let feet = (rounded.abs() / 12.0).floor();
    format!("{sign}{}' {}\"", label_with(feet, 0), label_with(rounded.abs() - feet * 12.0, decimals))
}

/// The smallest distance of two ticks of a ruler at `points_per_inch` screen points to a paper inch on a display of `scaling` pixels to a point, in paper inches, **as the
/// window's ruler draws them** (`s` the page's settings, `horizontal` the ruler along the top): what an arrow key moves by when nothing stops it (
/// `snap: {nudge: {tick}}`). `None` for a ruler with no ticks at this zoom.
pub fn ruler_tick(s: &PageSettings, points_per_inch: f64, scaling: f64, horizontal: bool) -> Option<f64> {
    let (density, origin) = if horizontal { (s.ruler_density.0, s.ruler_origin.0) } else { (s.ruler_density.1, s.ruler_origin.1) };
    let axis = RulerAxis { unit: s.ruler_unit, drawing_scale: s.drawing_scale, origin };
    let steps = ruler_steps(axis.unit, density, points_per_unit(axis, points_per_inch), scaling)?;
    let paper = steps.tick * inches_per(axis) * scale_of(axis);
    (paper.is_finite() && paper > 0.0).then_some(paper)
}

/// The decimals two numbers `step` apart need to read differently and exactly (a binary part of an inch is a short decimal), between [`LABEL_DECIMALS`].
fn label_decimals(step: f64) -> usize {
    let (fewest, most) = LABEL_DECIMALS;
    if !(step > 0.0 && step.is_finite()) {
        return usize::try_from(fewest).unwrap_or(3);
    }
    let apart = (-step.log10()).ceil().clamp(f64::from(fewest), f64::from(most)) as i32;
    let exact = (fewest..=most).find(|d| {
        let scaled = step * 10f64.powi(*d);
        (scaled - scaled.round()).abs() < 1.0e-6 * scaled.abs().max(1.0)
    });
    usize::try_from(exact.map_or(apart, |exact| exact.max(apart))).unwrap_or(3)
}

/// A ruler's number: whole when it is, else up to three decimals without trailing zeros. The sign of a value that rounds to
/// zero is dropped.
pub(crate) fn ruler_label(value: f64) -> String {
    regional(label_with(value, 3))
}

/// [`ruler_label`] with up to `decimals` decimals.
fn label_with(value: f64, decimals: usize) -> String {
    let factor = 10f64.powi(i32::try_from(decimals).unwrap_or(3));
    let rounded = (value * factor).round() / factor;
    if rounded == 0.0 {
        return "0".to_owned();
    }
    let mut text = format!("{rounded:.decimals$}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}

/// Paints both rulers and the square where they meet. `bounds` is the whole drawing area including the rulers, `area` the
/// part inside them.
pub(crate) fn paint_rulers(painter: &Painter, t: &Tokens, view: &View, bounds: Rect, area: Rect, frame: &PageFrame, s: &PageSettings) {
    let corner = Rect::from_min_max(bounds.min, pos2(area.left(), area.top()));
    painter.rect_filled(corner, 0.0, t.ruler_fill);
    paint_ruler(painter, t, view, area, frame, s, Side::Top);
    paint_ruler(painter, t, view, area, frame, s, Side::Left);
    painter.line_segment([pos2(bounds.left(), area.top()), pos2(bounds.right(), area.top())], Stroke::new(1.0, t.separator));
    painter.line_segment([pos2(area.left(), bounds.top()), pos2(area.left(), bounds.bottom())], Stroke::new(1.0, t.separator));
}

fn paint_ruler(painter: &Painter, t: &Tokens, view: &View, area: Rect, frame: &PageFrame, s: &PageSettings, side: Side) {
    let strip = match side {
        Side::Top => Rect::from_min_max(pos2(area.left(), area.top() - RULER_THICKNESS), pos2(area.right(), area.top())),
        Side::Left => Rect::from_min_max(pos2(area.left() - RULER_THICKNESS, area.top()), pos2(area.left(), area.bottom())),
    };
    let painter = painter.with_clip_rect(strip);
    painter.rect_filled(strip, 0.0, t.ruler_fill);
    // The part of the ruler over the page is lighter, as the page is lighter than the workspace.
    let over_page = match side {
        Side::Top => Rect::from_x_y_ranges(frame.rect.x_range(), strip.y_range()),
        Side::Left => Rect::from_x_y_ranges(strip.x_range(), frame.rect.y_range()),
    };
    painter.rect_filled(over_page.intersect(strip), 0.0, t.ruler_page_fill);
    let (density, origin) = match side {
        Side::Top => (s.ruler_density.0, s.ruler_origin.0),
        Side::Left => (s.ruler_density.1, s.ruler_origin.1),
    };
    let font = theme::font(10.0);
    // How far the glyphs of a number reach into the ruler, from a text of every glyph a number can have: the decimal mark is a comma in some regions, which reaches lower.
    let sample = format!("{}23456789-'\"", regional("0.1"));
    let depth = NUMBER_INSET + painter.layout_no_wrap(sample, font.clone(), t.ruler_text).mesh_bounds.bottom();
    let key = RulerKey {
        side,
        depth,
        axis: RulerAxis { unit: s.ruler_unit, drawing_scale: s.drawing_scale, origin },
        density,
        strip,
        zero: view.to_screen(area, (0.0, 0.0)),
        scale: view.scale(),
        ppp: painter.ctx().pixels_per_point(),
        colours: (t.ruler_tick, t.ruler_tick_minor),
    };
    let id = egui::Id::unique("diacraft.ruler");
    let drawn = ruler_cache(painter.ctx(), id, key, || draw_ruler(&key, view, area));
    painter.add(Shape::mesh(drawn.mesh.clone()));
    for (at, label) in &drawn.numbers {
        match side {
            Side::Top => {
                painter.text(pos2(at + 2.0, strip.top() + NUMBER_INSET), Align2::LEFT_TOP, label, font.clone(), t.ruler_text);
            }
            Side::Left => vertical_text(&painter, pos2(strip.left() + NUMBER_INSET, at - 2.0), label, &font, t.ruler_text),
        }
    }
}

/// The ticks of the ruler `key` describes as one mesh, each a line one point wide on whole device pixels, and its numbers with the place on the screen each stands at.
fn draw_ruler(key: &RulerKey, view: &View, area: Rect) -> (Mesh, Vec<(f32, String)>) {
    let (strip, side, ppp) = (key.strip, key.side, if key.ppp.is_finite() && key.ppp > 0.0 { key.ppp } else { 1.0 });
    // The page coordinates the strip shows, a little beyond its ends.
    let (lo, hi) = match side {
        Side::Top => (view.to_page(area, pos2(strip.left(), strip.top())).0, view.to_page(area, pos2(strip.right(), strip.top())).0),
        Side::Left => (view.to_page(area, pos2(strip.left(), strip.bottom())).1, view.to_page(area, pos2(strip.left(), strip.top())).1),
    };
    let width = ppp.round().max(1.0);
    let between = between_length(key.depth);
    let mut mesh = Mesh::default();
    let mut numbers = Vec::new();
    for Tick { paper, label, share } in ruler_ticks(key.axis, key.scale, key.density, f64::from(ppp), lo, hi) {
        let at = match side {
            Side::Top => view.to_screen(area, (paper, 0.0)).x,
            Side::Left => view.to_screen(area, (0.0, paper)).y,
        };
        if !at.is_finite() {
            continue;
        }
        let from = (at * ppp - width / 2.0).round();
        let (from, to) = (from / ppp, (from + width) / ppp);
        // A number stands beside its own tick; every other tick may pass under a number.
        let length = share * if label.is_some() { RULER_THICKNESS } else { between };
        let line = match side {
            Side::Top => Rect::from_min_max(pos2(from, strip.bottom() - length), pos2(to, strip.bottom())),
            Side::Left => Rect::from_min_max(pos2(strip.right() - length, from), pos2(strip.right(), to)),
        };
        mesh.add_colored_rect(line, if label.is_some() { key.colours.0 } else { key.colours.1 });
        if let Some(label) = label {
            numbers.push((at, label));
        }
    }
    crate::work::count(|w| w.ruler_builds += 1);
    (mesh, numbers)
}

/// The length that the share of a tick between two numbers is taken of, where the numbers' glyphs reach `depth` points into the ruler. The longest of those
/// ticks (the half way one) ends [`CLEAR_OF_NUMBERS`] short of the glyphs, and the others keep their shares of it.
fn between_length(depth: f32) -> f32 {
    ((RULER_THICKNESS - depth - CLEAR_OF_NUMBERS) / RANK_SHARES[0]).clamp(0.0, RULER_THICKNESS)
}

/// `text` turned a quarter to the left, starting at `at` and running up.
fn vertical_text(painter: &Painter, at: Pos2, text: &str, font: &egui::FontId, colour: Color32) {
    let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), colour);
    // Turned a quarter about its top left corner, the text runs up from there: that corner is where it starts.
    let shape = egui::epaint::TextShape::new(at, galley, colour).with_angle(-std::f32::consts::FRAC_PI_2);
    painter.add(Shape::Text(shape));
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/grid/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/canvas/grid/kani_proofs.rs"]
mod kani_proofs;
