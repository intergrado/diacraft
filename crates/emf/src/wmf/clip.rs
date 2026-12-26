//! What cuts an item of the EMF's picture: nothing; a rectangle on the page's own axes, which a WMF cuts itself; or any other outline,
//! which cuts the fills here with the path library, within caps.

use craft_geom::{FillRule, PathData};
use craft_pathops::{BoolOp, try_boolean, with_limits};
use diacraft_render::export::ExportError;
use kurbo::{BezPath, PathEl, Point, Rect, Shape as _, Stroke, StrokeOpts};

use crate::limits::MAX_CUT_ELEMENTS;
use crate::scene::{PRECISION, path_limits};

/// Most booleans one picture takes, and most path elements they read in all.
const MAX_CLIP_CUTS: u32 = 20_000;
const MAX_CLIP_ELEMENTS: u64 = 4_000_000;
/// How far apart two coordinates may be and still be one, in units.
const SAME: f64 = 0.01;

/// The booleans a picture has spent on its clips.
#[derive(Default)]
pub(super) struct Cutter {
    cuts: u32,
    elements: u64,
}

/// An outline that cuts: its path and its fill rule.
#[derive(Debug)]
pub(super) struct Outline {
    path: BezPath,
    rule: FillRule,
}

/// What a clip does to an item.
#[derive(Debug)]
pub(super) enum Cut {
    Free,
    Box(Rect),
    Outline(Outline),
    Nothing,
}

impl Cutter {
    /// What a clip of these parts does: the drawing is kept inside every one of them.
    pub(super) fn cut_of(&mut self, parts: &[(BezPath, bool)]) -> Result<Cut, ExportError> {
        let mut boxed: Option<Rect> = None;
        let mut others = Vec::new();
        for (path, even_odd) in parts {
            if path.elements().is_empty() {
                return Ok(Cut::Nothing);
            }
            match rectangle(path) {
                Some(r) => boxed = Some(boxed.map_or(r, |b| b.intersect(r))),
                None => others.push(Outline { path: path.clone(), rule: rule(*even_odd) }),
            }
        }
        if boxed.is_some_and(|b| b.width() <= 0.0 || b.height() <= 0.0) {
            return Ok(Cut::Nothing);
        }
        let mut others = others.into_iter();
        let Some(mut out) = others.next() else {
            return Ok(boxed.map_or(Cut::Free, Cut::Box));
        };
        let boxed = boxed.map(|b| Outline { path: b.to_path(0.1), rule: FillRule::NonZero });
        for other in others.chain(boxed) {
            out = Outline { path: self.common(&out.path, out.rule, &other)?, rule: FillRule::NonZero };
        }
        Ok(if out.path.elements().is_empty() { Cut::Nothing } else { Cut::Outline(out) })
    }

    /// The part of the fill of `path` inside `outline`, which fills the same by either rule.
    pub(super) fn fill(&mut self, path: &BezPath, even_odd: bool, outline: &Outline) -> Result<BezPath, ExportError> {
        self.common(path, rule(even_odd), outline)
    }

    /// The part of the line `path`, drawn by `stroke`, inside `outline`: the line's own outline, cut as a fill.
    pub(super) fn line(&mut self, path: &BezPath, stroke: &Stroke, outline: &Outline) -> Result<BezPath, ExportError> {
        let drawn = kurbo::stroke(path.elements().iter().copied(), stroke, &StrokeOpts::default(), 0.25);
        self.fill(&drawn, false, outline)
    }

    /// What `a` (by `rule`) and `b` both fill, within the caps.
    fn common(&mut self, a: &BezPath, a_rule: FillRule, b: &Outline) -> Result<BezPath, ExportError> {
        let too_many = || ExportError::TooLarge("the WMF picture has too many clipped shapes".to_owned());
        let read = a.elements().len().saturating_add(b.path.elements().len());
        let elements = self.elements.saturating_add(read as u64);
        if self.cuts >= MAX_CLIP_CUTS || read > MAX_CUT_ELEMENTS || elements > MAX_CLIP_ELEMENTS {
            return Err(too_many());
        }
        (self.cuts, self.elements) = (self.cuts + 1, elements);
        let (a, b_path) = (PathData::from_bezpath(a), PathData::from_bezpath(&b.path));
        with_limits(path_limits(), || try_boolean(&a, a_rule, &b_path, b.rule, BoolOp::Intersect, PRECISION))
            .map(|made| made.to_bezpath())
            .map_err(|_| too_many())
    }
}

fn rule(even_odd: bool) -> FillRule {
    if even_odd { FillRule::EvenOdd } else { FillRule::NonZero }
}

/// The rectangle on the page's axes that `path` is, if it is one: one figure of straight sides with four corners.
pub(super) fn rectangle(path: &BezPath) -> Option<Rect> {
    let mut corners: Vec<Point> = Vec::new();
    for (i, el) in path.elements().iter().enumerate() {
        match *el {
            PathEl::MoveTo(p) if i == 0 => corners.push(p),
            PathEl::LineTo(p) if corners.len() <= 4 => {
                if corners.last().is_none_or(|q| q.distance(p) > SAME) {
                    corners.push(p);
                }
            }
            PathEl::ClosePath if i + 1 == path.elements().len() => {}
            _ => return None,
        }
    }
    if let [first, _, _, _, last] = corners[..]
        && first.distance(last) <= SAME
    {
        corners.pop();
    }
    let [a, b, c, d] = corners[..] else {
        return None;
    };
    let level = |p: Point, q: Point| (p.y - q.y).abs() <= SAME;
    let upright = |p: Point, q: Point| (p.x - q.x).abs() <= SAME;
    let across_first = level(a, b) && upright(b, c) && level(c, d) && upright(d, a);
    let down_first = upright(a, b) && level(b, c) && upright(c, d) && level(d, a);
    (across_first || down_first).then(|| Rect::from_points(a, c))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/wmf/clip/tests.rs"]
mod tests;
