//! The drawing a tile is made of: the paths the page paints of the shapes a drop placed, and where each stands in the tile's figure.

use std::cell::OnceCell;

use super::said::{Said, said_by};
use super::{MAX_TILE_POINTS, closes, cut_to, members_of};
use crate::edit::geom::{P, bounds_of, distance, union};
use crate::edit::scene::{Fill, Ink, Item, Kind, Scene, Tone, line_tone};

/// The most shapes of a drawing whose words are read.
pub(super) const MAX_SPEAKERS: usize = 64;

/// The drawing a tile is made of, as the rules of its accents read it.
pub(super) struct Drawing<'a> {
    pub(super) scene: &'a Scene,
    /// Every path the page paints, in the page's order: a later one is in front of an earlier one.
    pub(super) parts: Vec<Part<'a>>,
    /// The shapes that show words, painted ones and others: at most [`MAX_SPEAKERS`].
    pub(super) speakers: Vec<&'a Item>,
    /// The lower left corner of the box the figure is fitted to, and its longer side, in page inches.
    pub(super) origin: P,
    pub(super) longest: f64,
    said: OnceCell<Vec<Said>>,
}

/// One path the page paints.
pub(super) struct Part<'a> {
    pub(super) path: &'a Vec<P>,
    pub(super) ink: Ink,
    /// Whether the page fills it, with the paper's white too.
    pub(super) filled: bool,
    /// The shape it is a path of.
    pub(super) item: &'a Item,
    pub(super) slot: Slot,
}

/// Where a path stands in the figure of the tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    /// Nowhere: white paper hides it.
    Unseen,
    /// A closed outline, by its place in [`Figure::areas`](super::Figure::areas).
    Area(usize),
    /// An open line, by its place in [`Figure::lines`](super::Figure::lines).
    Line(usize),
    /// It is a single point, of which a figure shows nothing.
    Point,
}

impl<'a> Drawing<'a> {
    /// The drawing `shapes` of `scene` make, in the page's order, and the box it is drawn in. **Only what the page paints is in it** (`Item::painted_paths`: a section that is hidden, a shape with no
    /// line and no fill and a path with no stroke and no fill are left out, as the renderer leaves them), so a tile is the figure the shape draws and not the geometry it holds.
    pub(super) fn of(scene: &'a Scene, shapes: &[&'a Item]) -> ((P, P), Drawing<'a>) {
        let mut drawing = Drawing { scene, parts: Vec::new(), speakers: Vec::new(), origin: (0.0, 0.0), longest: 0.0, said: OnceCell::new() };
        let frame = shapes.iter().copied().map(|shape| drawing.gather(shape)).reduce(union).unwrap_or_default();
        drawing.origin = frame.0;
        drawing.longest = (frame.1.0 - frame.0.0).abs().max((frame.1.1 - frame.0.1).abs());
        drawing.seat();
        (frame, drawing)
    }

    /// Puts what the page paints of `item` among the parts and gives the box it is drawn in. **A shape** is its own outline in its own frame. **A one-dimensional shape** is its outline in the box of its
    /// frame and its geometry together (a loop may go out farther than the line is long). **A group**, one with two ends among them, is the outlines of its members at every depth
    /// ([`members_of`]) with its own, in the box of them all: its frame is no outline, and a group master has nothing to draw there.
    fn gather(&mut self, item: &'a Item) -> (P, P) {
        let own = self.take(item);
        let mut frame = item.frame;
        let empty = (frame.1.0 - frame.0.0).abs() <= 1.0e-9 && (frame.1.1 - frame.0.1).abs() <= 1.0e-9;
        match item.kind {
            // A shape whose own box has no size, a figure that reaches out of an empty frame, is drawn in the box of what it paints.
            Kind::Shape if empty => frame = own.unwrap_or(frame),
            Kind::Shape => {}
            Kind::Connector | Kind::Group => frame = own.map_or(frame, |painted| union(frame, painted)),
        }
        if item.is_group {
            for member in members_of(self.scene, item.id) {
                frame = self.take(member).map_or(frame, |painted| union(frame, painted));
            }
        }
        frame
    }

    /// Takes the paths the page paints of `item`, and its words, and gives the box round those paths. **A path with no length is none**: the page paints nothing of it, whatever its cap, and a
    /// slider holds the ticks it does not show as such.
    fn take(&mut self, item: &'a Item) -> Option<(P, P)> {
        let filled = |at: usize| item.filled.get(at).is_some_and(|fill| *fill != Fill::Open);
        let painted = item.outline.iter().enumerate().filter(|(at, path)| item.painted.get(*at) == Some(&true) && has_length(path));
        let from = self.parts.len();
        self.parts.extend(painted.map(|(at, path)| Part {
            path,
            ink: item.inks.get(at).copied().unwrap_or(Ink::LINE),
            filled: filled(at),
            item,
            slot: Slot::Unseen,
        }));
        if item.said.is_some() && self.speakers.len() < MAX_SPEAKERS {
            self.speakers.push(item);
        }
        bounds_of(self.parts.iter().skip(from).flat_map(|part| part.path))
    }

    /// The paths that can be seen on white paper (`Item::seen`), cut to the most points a tile is drawn from: what the tile's outlines are made of.
    pub(super) fn paths(&self) -> Vec<Vec<P>> {
        cut_to(self.seen().map(|part| part.path.clone()).collect(), MAX_TILE_POINTS)
    }

    /// The parts that can be seen on white paper.
    pub(super) fn seen(&self) -> impl Iterator<Item = &Part<'a>> {
        self.parts.iter().filter(|part| part.slot != Slot::Unseen)
    }

    /// Gives each part that can be seen its place in the figure that [`tile_figure`](super::tile_figure) makes of [`Drawing::paths`].
    fn seat(&mut self) {
        let painted: Vec<(&Vec<P>, Ink)> = self.parts.iter().map(|part| (part.path, part.ink)).collect();
        let seen = Item::shows_among(&painted);
        let (mut areas, mut lines, mut left) = (0_usize, 0_usize, MAX_TILE_POINTS);
        for (part, _) in self.parts.iter_mut().zip(seen).filter(|(_, seen)| *seen) {
            let shown = part.path.get(..part.path.len().min(left)).unwrap_or_default();
            left = left.saturating_sub(shown.len());
            if closes(shown, self.longest) {
                part.slot = Slot::Area(areas);
                areas = areas.saturating_add(1);
            } else if shown.len() >= 2 {
                part.slot = Slot::Line(lines);
                lines = lines.saturating_add(1);
            } else if !shown.is_empty() {
                part.slot = Slot::Point;
            }
        }
    }

    /// The lines of words its shapes show, read when a rule first asks for them.
    pub(super) fn said(&self) -> &[Said] {
        self.said.get_or_init(|| said_by(self.scene, self.speakers.iter().copied()))
    }

    /// The colours of the lines the page draws, each with its shape.
    pub(super) fn line_tones(&self) -> Vec<(u32, Tone)> {
        let mut tones: Vec<(u32, Tone)> = Vec::new();
        let mut last = None;
        for id in self.parts.iter().filter(|part| part.ink.line).map(|part| part.item.id) {
            if last.replace(id) != Some(id) && !tones.iter().any(|(known, _)| *known == id) {
                tones.extend(line_tone(self.scene, id).map(|tone| (id, tone)));
            }
        }
        tones
    }

    /// A point of the page as a point of the figure.
    pub(super) fn fitted(&self, p: P) -> P {
        ((p.0 - self.origin.0) / self.longest, (p.1 - self.origin.1) / self.longest)
    }
}

/// Whether a path has two points that are apart.
fn has_length(path: &[P]) -> bool {
    path.first().is_some_and(|first| path.iter().any(|p| distance(*first, *p) > 1.0e-9))
}
