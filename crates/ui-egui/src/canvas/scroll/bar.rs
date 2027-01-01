//! The places of one scroll bar: an arrow at each end and the track between them.

use egui::{Pos2, Rect, pos2, vec2};

use super::thumb::Thumb;

/// Which way a bar scrolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Dir {
    Across,
    Down,
}

/// A part of a bar that takes a press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Part {
    Less,
    Track,
    More,
}

/// One scroll bar in `rect`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bar {
    pub(super) dir: Dir,
    pub(super) rect: Rect,
}

impl Bar {
    /// The side of the square that each arrow takes: the thickness of the bar, or a third of a bar too short for two squares and a thumb.
    fn arrow(&self) -> f32 {
        let (long, thick) = match self.dir {
            Dir::Across => (self.rect.width(), self.rect.height()),
            Dir::Down => (self.rect.height(), self.rect.width()),
        };
        thick.min(long / 3.0).max(0.0)
    }

    /// The rectangle of `part`.
    pub(super) fn part(&self, part: Part) -> Rect {
        let (side, r) = (self.arrow(), self.rect);
        match (self.dir, part) {
            (Dir::Across, Part::Less) => Rect::from_min_size(r.min, vec2(side, r.height())),
            (Dir::Across, Part::More) => Rect::from_min_size(pos2(r.right() - side, r.top()), vec2(side, r.height())),
            (Dir::Across, Part::Track) => Rect::from_min_max(pos2(r.left() + side, r.top()), pos2(r.right() - side, r.bottom())),
            (Dir::Down, Part::Less) => Rect::from_min_size(r.min, vec2(r.width(), side)),
            (Dir::Down, Part::More) => Rect::from_min_size(pos2(r.left(), r.bottom() - side), vec2(r.width(), side)),
            (Dir::Down, Part::Track) => Rect::from_min_max(pos2(r.left(), r.top() + side), pos2(r.right(), r.bottom() - side)),
        }
    }

    /// Where `p` is along the track, in points from its start.
    pub(super) fn along(&self, p: Pos2) -> f32 {
        let start = self.part(Part::Track).min;
        match self.dir {
            Dir::Across => p.x - start.x,
            Dir::Down => p.y - start.y,
        }
    }

    /// How long the track is.
    pub(super) fn track_length(&self) -> f32 {
        let track = self.part(Part::Track);
        match self.dir {
            Dir::Across => track.width(),
            Dir::Down => track.height(),
        }
    }

    /// The thumb as it is drawn in its place in the track: `inset` points from each side of the bar, and one point short of each end.
    pub(super) fn thumb_face(&self, thumb: &Thumb, inset: f32) -> Rect {
        let across = match self.dir {
            Dir::Across => vec2(1.0, inset),
            Dir::Down => vec2(inset, 1.0),
        };
        self.thumb_rect(thumb).shrink2(across)
    }

    /// Where `thumb` stands in the track.
    pub(super) fn thumb_rect(&self, thumb: &Thumb) -> Rect {
        let track = self.part(Part::Track);
        match self.dir {
            Dir::Across => Rect::from_min_size(pos2(track.left() + thumb.at, track.top()), vec2(thumb.length, track.height())),
            Dir::Down => Rect::from_min_size(pos2(track.left(), track.top() + thumb.at), vec2(track.width(), thumb.length)),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/scroll/bar/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/canvas/scroll/bar/kani_proofs.rs"]
mod kani_proofs;
