//! What a page draws of its words and of its lines, told by the shape of the page each belongs to: the box of every line of words as the renderer places its letters in the bundled faces,
//! every stroke with its width, and every fill.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use diacraft_render::{Limits, Paint, Pixmap, Renderer, ShapeLabel, SkipKind, Target, TextRun};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape, Stroke};

/// How far the letters of a line reach over and under its baseline, in ems: the tall letters and the tails of the bundled faces.
const OVER: f64 = 0.74;
const UNDER: f64 = 0.21;

/// How much of a box may be shared before it counts, in inches: the last digits of a place.
const TOUCH: f64 = 1.0e-4;

/// How far a curve may be from the lines drawn for it, in inches.
const FLAT: f64 = 1.0e-3;

/// A line of words on the page.
#[derive(Clone, Debug)]
pub(super) struct Words {
    /// The shape of the page that holds them, in a group or not.
    pub(super) top: u32,
    pub(super) text: String,
    pub(super) at: Rect,
    pub(super) baseline: f64,
}

/// A stroke on the page.
#[derive(Debug)]
pub(super) struct Drawing {
    pub(super) top: u32,
    path: BezPath,
    half: f64,
}

/// What a page draws: a target that writes the words and the strokes down.
#[derive(Default)]
pub(super) struct Drawn {
    open: Vec<u32>,
    pub(super) words: Vec<Words>,
    pub(super) strokes: Vec<Drawing>,
    fills: Vec<(u32, BezPath)>,
}

impl Drawing {
    /// Whether the stroke, as wide as it is drawn, reaches into the box `at`.
    fn crosses(&self, at: Rect) -> bool {
        let grown = at.inflate(self.half - TOUCH, self.half - TOUCH);
        if grown.width() <= 0.0 || grown.height() <= 0.0 || !overlap(grown, self.path.bounding_box()) {
            return false;
        }
        let (mut start, mut from, mut met) = (Point::ZERO, Point::ZERO, false);
        kurbo::flatten(self.path.iter(), FLAT, |el| match el {
            PathEl::MoveTo(p) => (start, from) = (p, p),
            PathEl::LineTo(p) => {
                met |= from != p && passes(from, p, grown);
                from = p;
            }
            PathEl::ClosePath => {
                met |= from != start && passes(from, start, grown);
                from = start;
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
        });
        met
    }
}

impl Drawn {
    /// What the page `page` of `doc` draws.
    pub(super) fn of(doc: &Document, page: u32) -> Drawn {
        let mut drawn = Drawn::default();
        let mut renderer = Renderer::with_fonts(FontDb::bundled());
        renderer.set_limits(Limits::unlimited_time());
        let skipped = renderer.draw_onto(doc, page, &mut drawn);
        assert!(skipped.iter().all(|s| s.kind != SkipKind::Recovered && s.kind != SkipKind::NoSuchPage), "{skipped:?}");
        drawn
    }

    fn top(&self) -> u32 {
        self.open.first().copied().unwrap_or(0)
    }

    /// The picture in words, a sentence for each fill, stroke and line of words, their places to a thousandth of an inch: two pictures that look the same are the same list.
    pub(super) fn picture(&self) -> Vec<String> {
        let place = |p: Point| format!("{:.3} {:.3}", tidy(p.x), tidy(p.y));
        let path = |path: &BezPath| {
            let points = path.elements().iter().filter_map(|el| el.end_point()).map(place);
            points.collect::<Vec<_>>().join(", ")
        };
        let fills = self.fills.iter().map(|(top, of)| format!("shape {top} fills {}", path(of)));
        let strokes = self.strokes.iter().map(|s| format!("shape {} strokes {} as wide as {:.3}", s.top, path(&s.path), 2.0 * s.half));
        let words = self.words.iter().map(|w| format!("shape {} writes {:?} from {}", w.top, w.text, place(Point::new(w.at.x0, w.baseline))));
        fills.chain(strokes).chain(words).collect()
    }

    /// The points that the fills and the strokes go through, in thousandths of an inch.
    pub(super) fn points(&self) -> BTreeSet<(i64, i64)> {
        let paths = self.fills.iter().map(|(_, path)| path).chain(self.strokes.iter().map(|s| &s.path));
        paths
            .flat_map(|path| path.elements().iter().filter_map(|el| el.end_point()))
            .map(|p| ((p.x * 1000.0).round() as i64, (p.y * 1000.0).round() as i64))
            .collect()
    }

    /// How high the middle of the widest fill of the shape `top` is on the page.
    pub(super) fn middle_of_the_widest_fill(&self, top: u32) -> Option<f64> {
        let boxes = self.fills.iter().filter(|(of, _)| *of == top).map(|(_, path)| path.bounding_box());
        boxes.max_by(|a, b| a.width().total_cmp(&b.width())).map(|at| at.center().y)
    }

    /// The words that a stroke of the shapes `lines` crosses, among those of the shapes `words`, each in a sentence.
    pub(super) fn crossings(&self, words: &[u32], lines: &[u32]) -> Vec<String> {
        let strokes: Vec<&Drawing> = self.strokes.iter().filter(|s| lines.contains(&s.top)).collect();
        let mut found = Vec::new();
        for line in self.words.iter().filter(|w| words.contains(&w.top)) {
            for stroke in strokes.iter().filter(|s| s.crosses(line.at)) {
                found.push(format!("a line of shape {} crosses {:?} of shape {} at {:.3?}", stroke.top, line.text, line.top, corners(line.at)));
            }
        }
        found
    }

    /// The pairs of lines of words of different shapes among `tops` that lie over each other, each in a sentence.
    pub(super) fn overlaps(&self, tops: &[u32]) -> Vec<String> {
        let words: Vec<&Words> = self.words.iter().filter(|w| tops.contains(&w.top)).collect();
        let mut found = Vec::new();
        for (at, one) in words.iter().enumerate() {
            for other in words.iter().skip(at + 1).filter(|other| other.top != one.top) {
                let shared = one.at.intersect(other.at);
                if shared.width() > TOUCH && shared.height() > TOUCH {
                    found.push(format!("{:?} of shape {} lies over {:?} of shape {}", one.text, one.top, other.text, other.top));
                }
            }
        }
        found
    }

    /// The lines of words of the shape `top`, from the first down.
    pub(super) fn lines_of(&self, top: u32) -> Vec<Words> {
        let mut lines: Vec<Words> = Vec::new();
        for part in self.words.iter().filter(|w| w.top == top) {
            match lines.iter_mut().find(|line| (line.baseline - part.baseline).abs() < TOUCH) {
                Some(line) => {
                    line.at = line.at.union(part.at);
                    line.text.push_str(&part.text);
                }
                None => lines.push(part.clone()),
            }
        }
        lines.sort_by(|a, b| b.baseline.total_cmp(&a.baseline));
        lines
    }

    /// Whether a stroke of the shape `top` starts or ends at `p`.
    pub(super) fn has_an_end_at(&self, top: u32, p: (f64, f64)) -> bool {
        let near = |q: Point| (q.x - p.0).hypot(q.y - p.1) < 1.0e-3;
        self.strokes.iter().filter(|s| s.top == top).any(|s| {
            let ends = s.path.elements();
            let last = ends.iter().rev().find_map(|el| el.end_point());
            matches!(ends.first(), Some(PathEl::MoveTo(q)) if near(*q)) || last.is_some_and(near)
        })
    }
}

impl Target for Drawn {
    // Every place within 30 inches of the page's corner is on the target.
    fn to_px(&self) -> Affine {
        Affine::new([96.0, 0.0, 0.0, -96.0, 2880.0, 2880.0])
    }
    fn size(&self) -> (f64, f64) {
        (5760.0, 5760.0)
    }
    fn fill(&mut self, path: &BezPath, _: &Paint, _: bool) {
        self.fills.push((self.top(), path.clone()));
    }
    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _: Affine) {
        self.fill(path, paint, even_odd);
    }
    fn stroke_with_paint_transform(&mut self, path: &BezPath, stroke: &Stroke, _: &Paint, _: Affine) {
        let top = self.top();
        self.strokes.push(Drawing { top, path: path.clone(), half: stroke.width / 2.0 });
    }
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {}
    fn pop_clip(&mut self) {}
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {}
    fn mark(&self) -> usize {
        0
    }
    fn rewind(&mut self, _: usize) {}
    fn wants_labels(&self) -> bool {
        true
    }
    fn begin_shape(&mut self, label: &ShapeLabel<'_>) {
        self.open.push(label.id);
    }
    fn end_shape(&mut self) {
        self.open.pop();
    }
    fn wants_text(&self) -> bool {
        true
    }
    fn text_run(&mut self, run: &TextRun<'_>) -> bool {
        let mut text = String::new();
        let mut reach: Option<(f64, f64, f64)> = None;
        for cluster in run.clusters() {
            text.extend(cluster.letters());
            if cluster.is_blank() {
                continue;
            }
            for glyph in cluster.glyphs() {
                let (from, to) = (glyph.x, glyph.x + glyph.advance);
                reach = Some(reach.map_or((from, to, glyph.y), |(a, b, y)| (a.min(from), b.max(to), y)));
            }
        }
        if let Some((from, to, y)) = reach {
            let at = run.to_paper.transform_rect_bbox(Rect::new(from, y - UNDER * run.size, to, y + OVER * run.size));
            let baseline = (run.to_paper * Point::new(from, y)).y;
            self.words.push(Words { top: self.top(), text, at, baseline });
        }
        true
    }
}

/// Whether the two boxes share a place; one with no width or no height may.
fn overlap(a: Rect, b: Rect) -> bool {
    a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1
}

/// Whether the straight line from `a` to `b` has a part inside the box.
fn passes(a: Point, b: Point, at: Rect) -> bool {
    let (mut enters, mut leaves) = (0.0_f64, 1.0_f64);
    for (from, by, low, high) in [(a.x, b.x - a.x, at.x0, at.x1), (a.y, b.y - a.y, at.y0, at.y1)] {
        if by.abs() < 1.0e-12 {
            if from < low || from > high {
                return false;
            }
            continue;
        }
        let (one, other) = ((low - from) / by, (high - from) / by);
        enters = enters.max(one.min(other));
        leaves = leaves.min(one.max(other));
    }
    enters < leaves
}

/// `n` to a thousandth, and no zero below zero.
fn tidy(n: f64) -> f64 {
    (n * 1000.0).round() / 1000.0 + 0.0
}

/// The corners of a box for a sentence.
fn corners(at: Rect) -> [f64; 4] {
    [at.x0, at.y0, at.x1, at.y1]
}
