//! The marks and gaps a line pattern's master stands for, for a file that has dashes and no patterns.

use std::f64::consts::FRAC_PI_4;

use diacraft_doc::Document;
use kurbo::{BezPath, PathEl, Rect};

use super::{Along, OnLine, Part, Tile, build, count, line_mode};
use crate::cells::read::Cx;
use crate::frames::limits::MAX_PATTERN_ROWS;

/// The most marks a list of dashes holds: a tile with more is no dash.
const MOST_MARKS: usize = 32;

/// How far a mark may be from the middle of its tile, and two ends from each other, as a share of the tile's length.
const NEAR: f64 = 1.0e-3;

/// How far a filled dot may be from a disc as high as its tile, as a share of the height.
const NEAR_DISC: f64 = 0.05;

/// A line pattern master that is a dash: worked out once for a master, whatever number of lines it draws.
#[derive(Clone, Debug)]
pub struct PatternDashes {
    /// The master's tile, for its size on a line.
    tile: Tile,
    mode: (Along, bool),
    /// The marks and gaps of one tile as shares of its length, a mark first; a dot has no length.
    shares: Vec<f64>,
}

/// What the fill of a part is to a line of dashes.
#[derive(Default)]
struct Filled {
    /// The dots it draws, each a mark of no length between its round ends.
    dots: Vec<Stretch>,
    /// The stretches of the line it hides.
    covers: Vec<Stretch>,
}

/// A stretch of a tile, as shares of its length.
type Stretch = (f64, f64);

impl PatternDashes {
    /// The dashes of the master `master` of `doc`. `None` for a pattern that is no dash: a master whose marks are not all dots or straight level lines in the middle of its box, one without a gap, one that
    /// lies on top of its line and does not cover the line in each of its gaps, and one that cannot be drawn.
    pub fn of(doc: &Document, master: u32) -> Option<PatternDashes> {
        let mut ctx = crate::cells::read::eval_ctx();
        let cx = Cx::new(doc, &mut ctx);
        let master = doc.master(master)?;
        let mode = line_mode(master.pattern_flags.unwrap_or(0))?;
        if mode.0 == Along::Stretched {
            return None;
        }
        count(&cx, master).ok()?;
        let tile = build(&cx, master, MAX_PATTERN_ROWS).ok()?;
        let shares = shares(&tile, mode.0)?;
        Some(PatternDashes { tile: Tile { parts: Vec::new(), ..tile }, mode, shares })
    }

    /// The marks and gaps in line weights, a mark first, on a line of `weight` paper inches on a page whose scale is `page_scale` (paper inches to a drawing unit). `None` for a line they have
    /// no length on.
    #[must_use]
    pub fn on_line(&self, weight: f64, page_scale: f64) -> Option<Vec<f64>> {
        let length = OnLine::of(&self.tile, self.mode, page_scale, weight).ok()?.length() / weight;
        let list: Vec<f64> = self.shares.iter().map(|share| share * length).collect();
        (list.iter().all(|n| n.is_finite() && *n >= 0.0) && list.iter().any(|n| *n > 0.0)).then_some(list)
    }
}

/// The marks and gaps of one tile as shares of its length, a mark first; `None` for a tile that is no dash.
fn shares(tile: &Tile, along: Along) -> Option<Vec<f64>> {
    let (mut marks, mut covers) = (Vec::new(), Vec::new());
    for part in &tile.parts {
        marks.extend(level(tile, &part.stroke)?);
        let filled = filled(tile, part, along)?;
        marks.extend(filled.dots);
        covers.extend(filled.covers);
    }
    if marks.len() > MOST_MARKS {
        return None;
    }
    let (marks, covers) = (joined(marks), joined(covers));
    let (first, last) = (marks.first()?.0, marks.last()?.1);
    let hidden = |gap: &Stretch| covers.iter().any(|c| c.0 <= gap.0 + NEAR && c.1 >= gap.1 - NEAR);
    let ends = [(0.0, first), (last, 1.0)].into_iter().filter(|gap| gap.1 - gap.0 > NEAR);
    if along == Along::OnTop && !gaps(&marks).chain(ends).all(|gap| hidden(&gap)) {
        return None;
    }
    let list: Vec<f64> = marks_and_gaps(&within_a_tile(marks)).flatten().collect();
    (!list.is_empty()).then_some(list)
}

/// The gaps between `marks`, which stand from left to right.
fn gaps(marks: &[Stretch]) -> impl Iterator<Item = Stretch> + '_ {
    marks.iter().zip(marks.iter().skip(1)).map(|(mark, next)| (mark.1, next.0))
}

/// `marks`, which stand from left to right, each moved back by whole tiles to where it begins less than a tile after the first: a line that repeats the tile shows it there too.
fn within_a_tile(marks: Vec<Stretch>) -> Vec<Stretch> {
    let Some(&(first, _)) = marks.first() else { return marks };
    let moved = marks.into_iter().map(|mark| {
        let tiles = (mark.0 - first).floor();
        (mark.0 - tiles, mark.1 - tiles)
    });
    joined(moved.collect())
}

/// The gaps of a line that repeats `marks` at each tile, from the one after the first mark to the one before the first mark of the next copy. The marks stand from left to right with a gap between any
/// two, and each begins less than a tile after the first. One may end past its tile: it lies over the marks and gaps of the next copy.
fn gaps_of_copies(marks: &[Stretch]) -> impl Iterator<Item = Stretch> + Clone {
    // How far the marks of the copy before reach into this one.
    let before = marks.iter().fold(f64::NEG_INFINITY, |reach, mark| reach.max(mark.1 - 1.0));
    let next_copy = marks.first().map(|first| (first.0 + 1.0, first.1 + 1.0));
    let beside = marks.iter().copied().chain(next_copy).scan(before, |reach, mark| {
        let gap = (*reach, mark.0);
        *reach = reach.max(mark.1);
        Some(gap)
    });
    // What stands before the first mark stands before that of the next copy too.
    beside.skip(1).filter(|gap| gap.1 - gap.0 > NEAR)
}

/// The length of each mark of a line that repeats `marks` ([`gaps_of_copies`]) and of the gap after it, marks that meet as one; none for a line without a gap.
fn marks_and_gaps(marks: &[Stretch]) -> impl Iterator<Item = [f64; 2]> {
    let gaps = gaps_of_copies(marks);
    // A mark goes from one gap to the next, and the first one from the last gap of the copy before.
    let from = gaps.clone().last().map_or(0.0, |last| last.1 - 1.0);
    gaps.scan(from, |from, gap| {
        // A dot has no length, and the rounding of a place gives it none below 0.
        let mark = (gap.0 - *from).max(0.0);
        *from = gap.1;
        Some([mark, gap.1 - gap.0])
    })
}

/// The stretches of the straight level lines of `path` in the middle of the tile's box; `None` where it has any other line.
fn level(tile: &Tile, path: &BezPath) -> Option<Vec<Stretch>> {
    let (frame, near) = (tile.frame, tile.frame.width() * NEAR);
    let share = |x: f64| (x - frame.x0) / frame.width();
    let (mut out, mut from) = (Vec::new(), None);
    for element in path.elements() {
        match *element {
            PathEl::MoveTo(p) => from = Some(p),
            PathEl::LineTo(p) => {
                let a = from.replace(p)?;
                if (a.y - frame.center().y).abs() > near || (p.y - frame.center().y).abs() > near {
                    return None;
                }
                out.push((share(a.x.min(p.x)), share(a.x.max(p.x))));
            }
            PathEl::QuadTo(..) | PathEl::CurveTo(..) | PathEl::ClosePath => return None,
        }
    }
    Some(out)
}

/// The dots that the fill of `part` draws, and the stretches of the line that it hides: a white one on top of the line, across its middle. `None` for a fill that is any other mark, and
/// nothing for a part without a fill.
fn filled(tile: &Tile, part: &Part, along: Along) -> Option<Filled> {
    let mut out = Filled::default();
    let Some(colour) = part.fill_colour.filter(|_| !part.fill.is_empty()) else { return Some(out) };
    let white = [colour.r, colour.g, colour.b] == [255, 255, 255];
    if white && along != Along::OnTop {
        return None;
    }
    let frame = tile.frame;
    for figure in part.fill.elements().chunk_by(|_, next| !matches!(next, PathEl::MoveTo(_))) {
        let figure = BezPath::from_vec(figure.to_vec());
        if !white {
            out.dots.push(dot(frame, &figure)?);
            continue;
        }
        let held = figure.control_box();
        if held.y0 < frame.center().y && held.y1 > frame.center().y {
            out.covers.push(((held.x0 - frame.x0) / frame.width(), (held.x1 - frame.x0) / frame.width()));
        }
    }
    Some(out)
}

/// Where the middle of the disc `figure` is, if it is one: round, in the middle of the box `frame` and as high as it. Half a disc that stands flat on an end of the box is a disc about that end:
/// a piece that begins and ends with half a dot has one whole dot where two pieces meet.
fn dot(frame: Rect, figure: &BezPath) -> Option<Stretch> {
    let held = kurbo::Shape::bounding_box(figure);
    let near = |a: f64, b: f64| (a - b).abs() <= frame.height() * NEAR_DISC;
    let round = (kurbo::Shape::area(figure).abs() / held.area() - FRAC_PI_4).abs() <= NEAR_DISC;
    if !(round && near(held.height(), frame.height()) && near(held.center().y, frame.center().y)) {
        return None;
    }
    let middle = if near(held.width(), held.height()) {
        (held.center().x - frame.x0) / frame.width()
    } else if near(2.0 * held.width(), held.height()) && near(held.x0, frame.x0) {
        0.0
    } else if near(2.0 * held.width(), held.height()) && near(held.x1, frame.x1) {
        1.0
    } else {
        return None;
    };
    Some((middle, middle))
}

/// `stretches` from left to right, the ones that meet made one.
fn joined(mut stretches: Vec<Stretch>) -> Vec<Stretch> {
    stretches.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Stretch> = Vec::new();
    for next in stretches {
        match out.last_mut() {
            Some(last) if next.0 <= last.1 + NEAR => last.1 = last.1.max(next.1),
            _ => out.push(next),
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/fill/custom_pattern/dashes/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/render/src/painting/fill/custom_pattern/dashes/kani_proofs.rs"]
mod kani_proofs;
