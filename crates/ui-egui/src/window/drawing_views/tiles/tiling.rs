//! The ways the windows stand together in the drawing area, and the place each window has there.

use egui::{Rect, Vec2, pos2, vec2};

/// The least a tile is made, in points: its strip, its rulers and a page that a person can still work on.
pub(super) const LEAST: Vec2 = vec2(170.0, 200.0);

/// The most tiles at once, however large the drawing area is: each has a picture of its own, drawn by a thread of its own.
pub(super) const MOST_TILES: usize = 20;

/// A way the windows stand together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tiling {
    /// Beside one another, from four on in rows one above the other.
    SideBySide,
    /// One above the other, from four on in columns side by side.
    Stacked,
    /// One over the other, with every strip in view.
    Cascade,
}

impl Tiling {
    /// The word by which a program names it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Tiling::SideBySide => "side_by_side",
            Tiling::Stacked => "stacked",
            Tiling::Cascade => "cascade",
        }
    }

    /// How many of `count` windows have a tile in `room`, none smaller than [`LEAST`]: all of a cascade, whose windows lie over one another, and else as many as stand beside and above one
    /// another.
    pub(super) fn most(self, count: usize, room: Vec2) -> usize {
        let (beside, above) = least_tiles(room);
        let fit = beside.saturating_mul(above);
        let most = count.min(MOST_TILES);
        if self == Tiling::Cascade && fit > 0 { most } else { most.min(fit) }
    }

    /// The places of `count` windows in `room`, in order: along each line and then the next line, and in a cascade each `step` points down and to the right, as many as leave the windows the least
    /// size, and then from the first place again.
    pub(super) fn places(self, count: usize, room: Rect, step: f32) -> Vec<Rect> {
        if self == Tiling::Cascade {
            let steps = (1..count).take_while(|at| (room.size() - Vec2::splat(step) * *at as f32 - LEAST).min_elem() >= 0.0).count();
            let size = room.size() - Vec2::splat(step) * steps as f32;
            let place = |at: usize| room.min + Vec2::splat(step) * at.checked_rem(steps.saturating_add(1)).unwrap_or(0) as f32;
            return (0..count).map(|at| Rect::from_min_size(place(at), size)).collect();
        }
        let mut places = Vec::with_capacity(count);
        let lines = self.lines(count, room.size());
        for (line, held) in lines.iter().enumerate() {
            for at in 0..*held {
                let (across, along) = (part(line, lines.len()), part(at, *held));
                let (x, y) = if self == Tiling::SideBySide { (along, across) } else { (across, along) };
                let at = |share: (f32, f32), from: f32, length: f32| ((from + length * share.0).round(), (from + length * share.1).round());
                let ((left, right), (top, bottom)) = (at(x, room.left(), room.width()), at(y, room.top(), room.height()));
                places.push(Rect::from_min_max(pos2(left, top), pos2(right, bottom)));
            }
        }
        places
    }

    /// How many windows each line of `count` holds, a row of those side by side and a column of those one above the other: one line for up to three windows, two for up to eight, and so on, the
    /// last lines one more where it does not come out even. Five are two and three. In a low or narrow `room` there are no more lines than have the least size, and no fewer than hold all.
    fn lines(self, count: usize, room: Vec2) -> Vec<usize> {
        let (beside, above) = least_tiles(room);
        let (most, in_a_line) = if self == Tiling::Stacked { (beside, above) } else { (above, beside) };
        let lines = count.isqrt().min(most).max(count.div_ceil(in_a_line.max(1)));
        let (each, more) = (count.checked_div(lines).unwrap_or(0), count.checked_rem(lines).unwrap_or(0));
        (0..lines).map(|line| if line >= lines.saturating_sub(more) { each.saturating_add(1) } else { each }).collect()
    }
}

/// How many tiles of the least size stand beside one another in `room`, and how many one above the other: none in one that is no size.
fn least_tiles(room: Vec2) -> (usize, usize) {
    let fit = room / LEAST;
    (fit.x as usize, fit.y as usize)
}

/// The share of a length that the part `at` of `count` equal parts takes: where it begins and where it ends.
fn part(at: usize, count: usize) -> (f32, f32) {
    let count = count.max(1) as f32;
    (at as f32 / count, (at as f32 + 1.0) / count)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/tiles/tiling/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/window/drawing_views/tiles/tiling/kani_proofs.rs"]
mod kani_proofs;
