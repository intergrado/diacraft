//! The paths the page draws of a shape, read from the renderer's own steps: for a line whose pattern or whose end is a master, which no cell of the shape describes.

use std::sync::Arc;

use diacraft_render::{Node, Op, Paint, Recorder, Renderer};
use kurbo::{Affine, BezPath, PathEl};

use super::said::faces;
use crate::edit::geom::P;
use crate::edit::scene::Scene;

/// The side of the drawing's box on the recorded surface, in pixels: the surface is three of them wide, so that what reaches out of the box is on it.
const SIDE: u16 = 1_000;
/// How far a straight piece may stand off a curve, as a share of the longer side of the box.
const SAG: f64 = 0.000_5;
/// The most steps and points read.
const MAX_PATHS: usize = 512;
const MAX_POINTS: usize = 20_000;

/// One path the page draws, in page inches.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PagePath {
    pub(super) points: Vec<P>,
    /// Whether the page fills it, and not strokes it.
    pub(super) filled: bool,
    /// Whether what it is painted with is dark.
    pub(super) dark: bool,
    /// Whether it is painted with something light that nothing shows through: a fill of it takes away what lies under it.
    pub(super) covers: bool,
}

/// What the page draws of `scene`'s shapes, words left out, which lie in and about `frame`, in the order it draws them.
pub(super) fn page_paths(scene: &Scene, frame: (P, P)) -> Vec<PagePath> {
    let ((left, bottom), (right, top)) = frame;
    let longest = (right - left).max(top - bottom);
    if !(longest.is_finite() && longest > 1.0e-9) {
        return Vec::new();
    }
    let side = f64::from(SIDE);
    let scale = side / longest;
    let mut recorder = Recorder::new(SIDE * 3, SIDE * 3, Affine::new([scale, 0.0, 0.0, -scale, side - left * scale, side + top * scale]));
    let mut renderer = Renderer::with_shared_fonts(Arc::clone(faces()));
    renderer.set_words(false);
    renderer.set_paper(None);
    renderer.draw_onto(scene.document(), scene.page, &mut recorder);
    let mut found = Vec::new();
    read_steps(&recorder.finish().nodes, Affine::IDENTITY, longest * SAG, &mut found);
    found
}

/// Reads the fills and the strokes among `nodes`, moved by `by`, into `found`.
fn read_steps(nodes: &[Node], by: Affine, sag: f64, found: &mut Vec<PagePath>) {
    for node in nodes {
        match &node.op {
            Op::Fill { path, paint, .. } | Op::FillWithPaintTransform { path, paint, .. } => read_path(&(by * path.clone()), paint, true, sag, found),
            Op::Stroke { path, paint, .. } => read_path(&(by * path.clone()), paint, false, sag, found),
            Op::Transform { transform, inner } => read_steps(inner, by * *transform, sag, found),
            Op::Clip { inner, .. } | Op::Blur { inner, .. } => read_steps(inner, by, sag, found),
            Op::Image { .. } | Op::Masked { .. } => {}
        }
    }
}

/// Puts each run of `path` among `found`, as far as there is room.
fn read_path(path: &BezPath, paint: &Paint, filled: bool, sag: f64, found: &mut Vec<PagePath>) {
    let dark = matches!(paint, Paint::Solid(c) if 0.299 * f64::from(c.r) + 0.587 * f64::from(c.g) + 0.114 * f64::from(c.b) <= 140.0 && c.a >= 128);
    let covers = matches!(paint, Paint::Solid(c) if c.a >= 250) && !dark;
    let mut room = MAX_POINTS.saturating_sub(found.iter().map(|one| one.points.len()).sum());
    let mut runs: Vec<Vec<P>> = Vec::new();
    kurbo::flatten(path.elements().iter().copied(), sag, |el| {
        if room == 0 {
            return;
        }
        room = room.saturating_sub(1);
        match el {
            PathEl::MoveTo(p) => runs.push(vec![(p.x, p.y)]),
            PathEl::LineTo(p) => runs.last_mut().into_iter().for_each(|run| run.push((p.x, p.y))),
            PathEl::ClosePath => {
                runs.last_mut().into_iter().for_each(|run| run.extend(run.first().filter(|first| run.last() != Some(*first)).copied()))
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
        }
    });
    let whole = |run: &Vec<P>| run.len() >= 2 && run.iter().all(|p| p.0.is_finite() && p.1.is_finite());
    let more = MAX_PATHS.saturating_sub(found.len());
    found.extend(runs.into_iter().filter(whole).take(more).map(|points| PagePath { points, filled, dark, covers }));
}
