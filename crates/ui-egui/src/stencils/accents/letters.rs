//! The words of a shape that belong to its mark: the letters in a symbol, and the words of a shape that draws nothing else.

use super::super::Figure;
use super::super::drawing::{Drawing, Part, Slot};
use super::super::said::{Said, said_by, whole_words};
use super::{Accents, Pen, ROOM, Word};
use crate::edit::geom::{P, bounds_of, inside_polygon, overlap, union};
use crate::edit::scene::Item;

/// The most letters that are a mark; more are a name.
const LETTERS: usize = 3;
/// The most shapes with words of a drawing whose letters are marks: more are a form or a table.
const SPEAKERS: usize = 6;
/// The most lines of a shape that draws words alone.
const LINES: usize = 4;
/// The smallest letters shown, and the air between them and a line, in points.
const LEAST: f64 = 6.0;
const AIR: f64 = 0.5;
/// The sizes the letters of a mark are tried at, of the size the page gives them, where a line of the figure is in their way.
const SIZES: [f64; 5] = [1.0, 0.85, 0.7, 0.55, 0.4];

/// The words of `drawing` that are a part of its mark: **one to three letters that stand in a closed part**, on none of the `solid` ones, at the size the page gives them or as much smaller as keeps
/// them off its lines. The name a symbol has beside or under it is none.
pub(super) fn letters(drawing: &Drawing<'_>, figure: &Figure, solid: &[usize]) -> Vec<Word> {
    let marks: Vec<&Item> = drawing
        .speakers
        .iter()
        .copied()
        .filter(|item| whole_words(item).is_some_and(|text| (1..=LETTERS).contains(&text.trim().chars().count())))
        .collect();
    if drawing.speakers.len() > SPEAKERS || marks.is_empty() {
        return Vec::new();
    }
    // A point of the tile, in page inches.
    let (_, (w, h)) = figure.shown();
    let point = drawing.longest * w.max(h) / ROOM;
    said_by(drawing.scene, marks.into_iter()).iter().filter_map(|said| in_a_part(drawing, solid, said, point)).collect()
}

/// `said` as a word of the figure, if it stands in a closed part and there is room for it; a point of the tile is `point` page inches.
fn in_a_part(drawing: &Drawing<'_>, solid: &[usize], said: &Said, point: f64) -> Option<Word> {
    let middle = ((said.lo.0 + said.hi.0) / 2.0, (said.lo.1 + said.hi.1) / 2.0);
    let areas = |part: &Part<'_>| if let Slot::Area(area) = part.slot { Some(area) } else { None };
    let mut holders = drawing.parts.iter().filter_map(|part| areas(part).filter(|_| inside_polygon(part.path, middle))).peekable();
    if holders.peek().is_none() || holders.any(|area| solid.contains(&area)) {
        return None;
    }
    let seen = || drawing.parts.iter().filter(|part| part.slot != Slot::Unseen);
    SIZES.iter().take_while(|share| said.size * **share >= LEAST * point).find_map(|share| {
        let half = ((said.hi.0 - said.lo.0) / 2.0 * share + AIR * point, (said.hi.1 - said.lo.1) / 2.0 * share + AIR * point);
        let room = ((middle.0 - half.0, middle.1 - half.1), (middle.0 + half.0, middle.1 + half.1));
        let free = !seen().any(|part| part.path.iter().zip(part.path.iter().skip(1)).any(|(a, b)| crosses(*a, *b, room)));
        free.then(|| word(drawing, said, *share))
    })
}

/// `said` as a word of the figure, at `share` of its size.
fn word(drawing: &Drawing<'_>, said: &Said, share: f64) -> Word {
    word_in(drawing.origin, drawing.longest, said, share)
}

/// `said` as a word of a figure whose lower left corner is at `origin` and whose longer side is `longest`, in page inches.
fn word_in(origin: P, longest: f64, said: &Said, share: f64) -> Word {
    let at = (((said.lo.0 + said.hi.0) / 2.0 - origin.0) / longest, ((said.lo.1 + said.hi.1) / 2.0 - origin.1) / longest);
    Word { text: said.text.clone(), at, size: said.size * share / longest, angle: said.angle, strong: said.strong, underlined: said.underlined }
}

/// The figure of a shape that draws nothing but words: its words, in the box of their letters. `None` where there are none, more than a few lines, or letters too small to read.
pub(in super::super) fn words_alone(drawing: &mut Drawing<'_>) -> Option<Figure> {
    if drawing.speakers.is_empty() || drawing.speakers.len() > LINES || drawing.speakers.iter().any(|item| whole_words(item).is_none()) {
        return None;
    }
    let said: Vec<Said> = drawing.said().to_vec();
    let frame = said.iter().map(|line| (line.lo, line.hi)).reduce(union)?;
    let (wide, high) = (frame.1.0 - frame.0.0, frame.1.1 - frame.0.1);
    let longest = wide.max(high);
    let readable = longest.is_finite() && longest > 1.0e-9 && said.iter().all(|line| line.size >= LEAST * longest / ROOM);
    if said.len() > LINES || !readable {
        return None;
    }
    (drawing.origin, drawing.longest) = (frame.0, longest);
    let drawing = &*drawing;
    let words = said.iter().map(|line| word(drawing, line, 1.0)).collect();
    Some(Figure { aspect: (wide / longest, high / longest), pattern: 1, accents: Accents { words, ..Accents::default() }, ..Figure::default() })
}

/// The figure of a shape that is one to three letters with small strokes at them, a T with a tick: the letters with their strokes, in the box of them all. `None` where the letters are smaller than what
/// is drawn, or stand beside it.
pub(super) fn with_small_strokes(drawing: &Drawing<'_>, figure: &Figure) -> Option<Figure> {
    let [speaker] = drawing.speakers.as_slice() else { return None };
    let is_mark = whole_words(speaker).is_some_and(|text| (1..=LETTERS).contains(&text.trim().chars().count()));
    if !is_mark || !figure.areas.is_empty() || figure.lines.is_empty() || figure.lines.len() > LETTERS {
        return None;
    }
    let [said] = drawing.said() else { return None };
    let strokes = || drawing.seen().map(|part| part.path);
    let around = bounds_of(strokes().flatten())?;
    let is_large = (said.hi.1 - said.lo.1).min(said.hi.0 - said.lo.0) >= (around.1.0 - around.0.0).max(around.1.1 - around.0.1);
    if !is_large || !overlap(around, (said.lo, said.hi)) {
        return None;
    }
    let (lo, hi) = union(around, (said.lo, said.hi));
    let (wide, high) = (hi.0 - lo.0, hi.1 - lo.1);
    let longest = wide.max(high);
    let fit = |p: &P| ((p.0 - lo.0) / longest, (p.1 - lo.1) / longest);
    let weight = drawing.seen().map(|part| part.item.dress.weight).fold(0.0, f64::max);
    let pen = if weight * ROOM >= f64::from(Pen::Plain.width() + Pen::Heavy.width()) / 2.0 * longest { Pen::Heavy } else { Pen::Plain };
    Some(Figure {
        aspect: (wide / longest, high / longest),
        lines: strokes().map(|path| path.iter().map(fit).collect()).collect(),
        pattern: 1,
        accents: Accents { words: vec![word_in(lo, longest, said, 1.0)], pen, ..Accents::default() },
        ..Figure::default()
    })
}

/// Whether the straight piece from `a` to `b` has a point in the box `room`: the piece cut to the box's sides one after the other (Liang and Barsky).
fn crosses(a: P, b: P, (lo, hi): (P, P)) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (step, room) in [(-dx, a.0 - lo.0), (dx, hi.0 - a.0), (-dy, a.1 - lo.1), (dy, hi.1 - a.1)] {
        if step == 0.0 {
            if room < 0.0 {
                return false;
            }
        } else if step < 0.0 {
            from = from.max(room / step);
        } else {
            to = to.min(room / step);
        }
    }
    from <= to
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/accents/letters/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/stencils/accents/letters/kani_proofs.rs"]
mod kani_proofs;
