//! Which look's lines cover all the sides of each cell, and what is left of those lines when the cells draw them: intervals on the grid lines of a table, and nothing else.

use std::collections::BTreeMap;

/// How near two coordinates are one, in shares of the table's group.
pub(super) const NEAR: f64 = 1.0e-6;

/// The most strokes looked back over for those that hold a side: the strokes of one look that lie on one line are joined, so a few from the last one back are enough.
const MOST_BEHIND: usize = 8;

/// The way a piece runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    Across,
    Down,
}

/// A straight piece along one grid line: the line it runs on and the stretch it covers. A side of a cell is one, and so is a stroke of the lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Piece {
    pub(super) axis: Axis,
    pub(super) at: f64,
    pub(super) from: f64,
    pub(super) to: f64,
}

/// What the cells take.
#[derive(Debug)]
pub(super) struct Plan {
    /// For each cell, the look (its place in the list of looks) whose line it takes.
    pub(super) taken: Vec<Option<usize>>,
    /// For each look, what is left of its strokes: `None` when nothing was taken from it.
    pub(super) left: Vec<Option<Vec<Piece>>>,
}

/// The grid lines that sides of cells lie on, for each axis in order.
struct GridLines([Vec<f64>; 2]);

/// What lies on one grid line: its stretches, each with the look it belongs to (a stroke) or the look its cell took (a side).
type OnLine<T> = BTreeMap<(usize, usize), Vec<(f64, f64, T)>>;

impl GridLines {
    fn of(cells: &[[Piece; 4]]) -> GridLines {
        let mut lines: [Vec<f64>; 2] = [Vec::new(), Vec::new()];
        for side in cells.iter().flatten() {
            if let Some(line) = lines.get_mut(slot(side.axis)) {
                line.push(side.at);
            }
        }
        for line in &mut lines {
            line.sort_by(f64::total_cmp);
            line.dedup_by(|a, b| (*a - *b).abs() <= NEAR);
        }
        GridLines(lines)
    }

    /// The grid line that `piece` runs on, when a side lies on it.
    fn of_piece(&self, piece: &Piece) -> Option<(usize, usize)> {
        let axis = slot(piece.axis);
        let lines = self.0.get(axis)?;
        let after = lines.partition_point(|&line| line < piece.at - NEAR);
        lines.get(after).filter(|&&line| (line - piece.at).abs() <= NEAR).map(|_| (axis, after))
    }
}

/// The cells that take a line, and what is left of each look's strokes. `looks` holds the strokes of each look; `least` is the shortest piece that is kept of a stroke that was cut, across and down.
pub(super) fn plan(cells: &[[Piece; 4]], looks: &[&[Piece]], least: [f64; 2]) -> Plan {
    let lines = GridLines::of(cells);
    let looks: Vec<Vec<Piece>> = looks.iter().map(|strokes| joined(&lines, strokes)).collect();
    let strokes = strokes_on(&lines, &looks);
    let taken: Vec<Option<usize>> = cells.iter().map(|sides| look_of(sides, &lines, &strokes)).collect();
    let removable = removable(&lines, cells, &taken);
    let left = looks.iter().enumerate().map(|(look, strokes)| cut(&lines, &removable, look, strokes, least)).collect();
    Plan { taken, left }
}

/// `strokes` with those that lie over each other or meet on one grid line made one, in the order of the lines. So what is left of a look is no more than its strokes and the stretches taken from them
/// together, however often a file holds one stroke. A stroke off every grid line is as it was.
fn joined(lines: &GridLines, strokes: &[Piece]) -> Vec<Piece> {
    let mut placed: Vec<(Option<(usize, usize)>, Piece)> = strokes.iter().map(|&stroke| (lines.of_piece(&stroke), stroke)).collect();
    placed.sort_by(|(a, one), (b, other)| a.cmp(b).then(one.from.total_cmp(&other.from)));
    let mut out: Vec<Piece> = Vec::with_capacity(placed.len());
    let mut before = None;
    for (line, stroke) in placed {
        match out.last_mut() {
            Some(last) if line.is_some() && line == before && stroke.from <= last.to + NEAR => last.to = last.to.max(stroke.to),
            _ => out.push(stroke),
        }
        before = line;
    }
    out
}

/// The strokes of every look by the grid line they run on, in order of their start.
fn strokes_on(lines: &GridLines, looks: &[Vec<Piece>]) -> OnLine<usize> {
    let mut on: OnLine<usize> = BTreeMap::new();
    for (look, strokes) in looks.iter().enumerate() {
        for stroke in strokes {
            if let Some(line) = lines.of_piece(stroke) {
                on.entry(line).or_default().push((stroke.from, stroke.to, look));
            }
        }
    }
    for line in on.values_mut() {
        line.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    on
}

/// The looks whose strokes hold `side` whole.
fn holding(side: &Piece, lines: &GridLines, strokes: &OnLine<usize>) -> Vec<usize> {
    let Some(line) = lines.of_piece(side).and_then(|line| strokes.get(&line)) else { return Vec::new() };
    let after = line.partition_point(|&(from, ..)| from <= side.from + NEAR);
    let before = line.get(..after).unwrap_or_default();
    before.iter().rev().take(MOST_BEHIND).filter(|&&(_, to, _)| to >= side.to - NEAR).map(|&(.., look)| look).collect()
}

/// The look that holds all four sides of a cell: the first of them that does.
fn look_of(sides: &[Piece; 4], lines: &GridLines, strokes: &OnLine<usize>) -> Option<usize> {
    let [first, others @ ..] = sides;
    let mut common = holding(first, lines, strokes);
    for side in others {
        if common.is_empty() {
            return None;
        }
        let held = holding(side, lines, strokes);
        common.retain(|look| held.contains(look));
    }
    common.into_iter().min()
}

/// The stretches of each grid line that no stroke has to draw: every side that covers them is of a cell that takes one look, and of that look. In order, apart from each other.
fn removable(lines: &GridLines, cells: &[[Piece; 4]], taken: &[Option<usize>]) -> OnLine<usize> {
    let mut sides: OnLine<Option<usize>> = BTreeMap::new();
    for (cell, look) in cells.iter().zip(taken) {
        for side in cell {
            if let Some(line) = lines.of_piece(side) {
                sides.entry(line).or_default().push((side.from, side.to, *look));
            }
        }
    }
    sides.into_iter().map(|(line, sides)| (line, only_one(&sides))).collect()
}

/// The stretches of one line where every side that covers them is of one look that was taken.
fn only_one(sides: &[(f64, f64, Option<usize>)]) -> Vec<(f64, f64, usize)> {
    let mut ends: Vec<(f64, bool, Option<usize>)> = sides.iter().flat_map(|&(from, to, look)| [(from, true, look), (to, false, look)]).collect();
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut covering: BTreeMap<Option<usize>, usize> = BTreeMap::new();
    let mut out: Vec<(f64, f64, usize)> = Vec::new();
    let mut at = f64::NEG_INFINITY;
    for (next, starts, look) in ends {
        let mut looks = covering.keys();
        if next - at > NEAR
            && let (Some(&Some(only)), None) = (looks.next(), looks.next())
        {
            match out.last_mut() {
                Some(last) if last.2 == only && at - last.1 <= NEAR => last.1 = next,
                _ => out.push((at, next, only)),
            }
        }
        at = next;
        let count = covering.entry(look).or_default();
        *count = if starts { count.saturating_add(1) } else { count.saturating_sub(1) };
        if *count == 0 {
            covering.remove(&look);
        }
    }
    out
}

/// What is left of the strokes of `look`; `None` when none of them is cut.
fn cut(lines: &GridLines, removable: &OnLine<usize>, look: usize, strokes: &[Piece], least: [f64; 2]) -> Option<Vec<Piece>> {
    let mut out = Vec::with_capacity(strokes.len());
    let mut cut = false;
    for stroke in strokes {
        let gone = lines.of_piece(stroke).and_then(|line| removable.get(&line)).map(Vec::as_slice).unwrap_or_default();
        let after = gone.partition_point(|&(_, to, _)| to <= stroke.from + NEAR);
        let over = gone.get(after..).unwrap_or_default().iter().take_while(|&&(from, ..)| from < stroke.to - NEAR).filter(|&&(.., of)| of == look);
        let shortest = least.get(slot(stroke.axis)).copied().unwrap_or(0.0);
        let mut start = stroke.from;
        let mut whole = true;
        for &(from, to, _) in over {
            whole = false;
            if from - start > shortest {
                out.push(Piece { from: start, to: from, ..*stroke });
            }
            start = start.max(to);
        }
        if whole {
            out.push(*stroke);
        } else if stroke.to - start > shortest {
            out.push(Piece { from: start, to: stroke.to, ..*stroke });
        }
        cut |= !whole;
    }
    cut.then_some(out)
}

fn slot(axis: Axis) -> usize {
    match axis {
        Axis::Across => 0,
        Axis::Down => 1,
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/tables/ungroup/cover/tests.rs"]
mod tests;
