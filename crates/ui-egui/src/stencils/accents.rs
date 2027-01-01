//! What a tile shows beyond the outlines of its shape: what of the page's drawing tells the shape apart.

pub(super) mod paint;

mod crowd;
mod dots;
mod hidden;
mod letters;
mod pen;
mod retraced;
mod simpler;
mod solid;
mod tint;
mod written;

pub use pen::Pen;
pub use written::Written;

use super::Figure;
use super::drawing::{Drawing, Slot};
use super::tile_ends::{dashes, is_broken};
use crate::edit::geom::{P, distance};
use crate::edit::scene::{Tone, line_tone};
pub(super) use letters::words_alone;
pub(super) use simpler::of_lines;

/// How long the longer side of a figure is on a tile of the Shapes window, in points: what a rule goes by that asks how much room there is.
pub(super) const ROOM: f64 = 32.832;
/// The least part of its length that the only outline of a figure is thick for a heavy pen.
const HEAVY: f64 = 0.12;
/// The most parts of a drawing that are looked at against each other: a drawing of more is shown by its outlines.
const MAX_PARTS: usize = 1_024;
/// The most parts of a figure whose lines are drawn broken, and the longest these lines are together, in points on a tile of the Shapes window: each dash is painted by itself, in every frame.
const MAX_BROKEN: usize = 64;
const MOST_BROKEN: f64 = 1_000.0;

/// What a tile shows beyond the outlines of its shape. **A figure with none of it ([`Accents::default`]) is drawn as outlines alone.**
#[derive(Debug, Default, PartialEq)]
pub struct Accents {
    /// The closed parts filled with the tile's ink, by their place in [`Figure::areas`].
    pub solid: Vec<usize>,
    /// The closed parts filled with a pale tint of the ink.
    pub tinted: Vec<usize>,
    /// The closed parts whose line is broken, each with the number of its pattern (2 to 23).
    pub broken_areas: Vec<(usize, u8)>,
    /// The open lines that are broken, by their place in [`Figure::lines`].
    pub broken_lines: Vec<(usize, u8)>,
    /// The closed parts that run over a stretch of themselves or behind a front of the drawing, each with the pieces their outline is drawn as.
    pub bridged: Vec<(usize, Vec<Vec<P>>)>,
    /// The open lines that do.
    pub retraced: Vec<(usize, Vec<Vec<P>>)>,
    pub pen: Pen,
    pub words: Vec<Word>,
    /// The marks that stand for words too small to be read.
    pub written: Option<Written>,
    /// The picture a tile shows in place of this one: a simpler one, or that of a set of dimensions with more of its lines (`tile_cells`). What a shape is dragged as is the figure itself.
    pub simpler: Option<Box<Figure>>,
}

/// One line of words on a tile, in the units of its figure.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    /// The middle of its letters.
    pub at: P,
    /// The size of the letters: an em.
    pub size: f64,
    /// How far they are turned, in radians counterclockwise.
    pub angle: f64,
    pub strong: bool,
    pub underlined: bool,
}

impl Accents {
    /// What the tile of `figure`, made of `drawing`, shows beyond its outlines.
    pub(super) fn of(drawing: &Drawing<'_>, figure: &Figure) -> Accents {
        if drawing.parts.len() > MAX_PARTS {
            return Accents { pen: crowd::pen_of(figure, &Accents::default()), ..Accents::default() };
        }
        let solid = solid::solids(drawing);
        let tinted = if solid.is_empty() { tint::tinted(drawing, figure) } else { Vec::new() };
        let mut accents = Accents { solid, tinted, ..Accents::default() };
        let is_dots = figure.pattern == 1 && dots::is_rows_of_dots(drawing);
        if !is_dots {
            accents.break_lines(drawing, figure);
        }
        accents.leave_out_bridges(drawing, figure);
        hidden::leave_out(&mut accents, drawing, figure);
        accents.pen = if is_dots {
            Pen::Thin
        } else if accents.solid.is_empty() && is_heavy(drawing, figure) {
            Pen::Heavy
        } else {
            crowd::pen_of(figure, &accents)
        };
        accents.words = letters::letters(drawing, figure, &accents.solid);
        accents.written = written::written(drawing, figure);
        accents.simpler = simpler::simpler(drawing, figure, &accents).map(Box::new);
        accents
    }

    /// Finds the parts of `figure` whose line the page breaks into a pattern. The ones past [`MOST_BROKEN`] stay whole, and so does a line that has no stretch long enough for the dashes.
    fn break_lines(&mut self, drawing: &Drawing<'_>, figure: &Figure) {
        let (_, (w, h)) = figure.shown();
        let mut left = MOST_BROKEN * w.max(h) / ROOM;
        for part in drawing.parts.iter().filter(|part| part.ink.line && (2..=23).contains(&part.item.dress.pattern)).take(MAX_BROKEN) {
            let (path, broken, at) = match part.slot {
                Slot::Area(at) => (figure.areas.get(at).map(|(ring, _)| ring), &mut self.broken_areas, at),
                // A one-dimensional master of the engine's own has one pattern for all its lines (`Figure::pattern`).
                Slot::Line(at) if figure.pattern == 1 => (figure.lines.get(at), &mut self.broken_lines, at),
                Slot::Unseen | Slot::Point | Slot::Line(_) => continue,
            };
            let long: f64 = path.map_or(0.0, |path| path.iter().zip(path.iter().skip(1)).map(|(a, b)| distance(*a, *b)).sum());
            if long.is_finite() && long <= left && path.is_some_and(|path| is_broken_on_tile(figure, path, part.item.dress.pattern)) {
                left -= long;
                broken.push((at, part.item.dress.pattern));
            }
        }
    }

    /// Finds the paths of `figure` that run over a stretch of themselves, which the page does not show as the lines they are.
    fn leave_out_bridges(&mut self, drawing: &Drawing<'_>, figure: &Figure) {
        for part in &drawing.parts {
            match part.slot {
                Slot::Area(at) => {
                    let pieces = figure.areas.get(at).and_then(|(points, _)| retraced::pieces(points, !part.ink.line));
                    self.bridged.extend(pieces.map(|pieces| (at, pieces)));
                }
                Slot::Line(at) => {
                    let pieces = figure.lines.get(at).and_then(|line| retraced::pieces(line, !part.ink.line));
                    self.retraced.extend(pieces.map(|pieces| (at, pieces)));
                }
                Slot::Unseen | Slot::Point => {}
            }
        }
    }

    /// The paths the outline of the closed part `at`, whose ring is `ring`, is drawn as.
    pub(crate) fn outline_of_area<'a>(&'a self, at: usize, ring: &'a Vec<P>) -> &'a [Vec<P>] {
        pieces_at(&self.bridged, at).unwrap_or(std::slice::from_ref(ring))
    }

    /// The paths the open line `at`, whose points are `line`, is drawn as.
    pub(crate) fn outline_of_line<'a>(&'a self, at: usize, line: &'a Vec<P>) -> &'a [Vec<P>] {
        pieces_at(&self.retraced, at).unwrap_or(std::slice::from_ref(line))
    }

    /// The number of the pattern of the closed part `at`, if its line is broken.
    pub(super) fn pattern_of_area(&self, at: usize) -> Option<u8> {
        self.broken_areas.iter().find(|(area, _)| *area == at).map(|(_, pattern)| *pattern)
    }

    /// The number of the pattern of the open line `at`, if it is broken.
    pub(crate) fn pattern_of_line(&self, at: usize) -> Option<u8> {
        self.broken_lines.iter().find(|(line, _)| *line == at).map(|(_, pattern)| *pattern)
    }

    /// About how many bytes it takes.
    pub(super) fn held_bytes(&self) -> usize {
        let places = self.solid.len().saturating_add(self.tinted.len()).saturating_mul(size_of::<usize>());
        let broken = self.broken_areas.len().saturating_add(self.broken_lines.len()).saturating_mul(size_of::<(usize, u8)>());
        let words = self.words.iter().map(|word| word.text.len().saturating_add(size_of::<Word>())).fold(0_usize, usize::saturating_add);
        let pieces = self.bridged.iter().chain(&self.retraced).flat_map(|(_, pieces)| pieces).map(|piece| piece.len().saturating_mul(size_of::<P>()));
        let simpler = self.simpler.as_ref().map_or(0, |simpler| simpler.held_bytes());
        places.saturating_add(broken).saturating_add(words).saturating_add(simpler).saturating_add(pieces.fold(0_usize, usize::saturating_add))
    }
}

/// Whether the line `path` of `figure` is broken on a tile by the pattern of this number: one of its stretches is long enough for the dashes.
pub(super) fn is_broken_on_tile(figure: &Figure, path: &[P], pattern: u8) -> bool {
    let (_, (w, h)) = figure.shown();
    let point = ROOM / w.max(h);
    let line: Vec<egui::Pos2> = path.iter().map(|p| egui::pos2((p.0 * point) as f32, (p.1 * point) as f32)).collect();
    dashes(pattern).is_some_and(|table| is_broken(&line, Pen::Plain.width(), table))
}

/// The pieces `all`, which is in the order of the places, has for the path at `at`.
fn pieces_at(all: &[(usize, Vec<Vec<P>>)], at: usize) -> Option<&[Vec<P>]> {
    let found = all.binary_search_by_key(&at, |(place, _)| *place).ok()?;
    all.get(found).map(|(_, pieces)| pieces.as_slice())
}

/// Whether the figure is one closed outline and nothing else, whose line is near-black and thick for its size on the page: a thick ring tells as much as a filled one.
fn is_heavy(drawing: &Drawing<'_>, figure: &Figure) -> bool {
    if figure.areas.len() != 1 || !figure.lines.is_empty() || !figure.fills.is_empty() || !figure.marks.is_empty() {
        return false;
    }
    let (_, (w, h)) = figure.shown();
    let size = w.max(h);
    let mut ring = drawing.parts.iter().filter(|part| part.ink.line && matches!(part.slot, Slot::Area(_)));
    ring.any(|part| {
        part.item.dress.weight >= HEAVY * drawing.longest * size && line_tone(drawing.scene, part.item.id).is_some_and(Tone::is_near_black)
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/accents/tests.rs"]
mod tests;
