//! Where the interim marks of a timeline draw their ticks and stand their dates, by the form of the bar, the kind and the place of the marks and the place of the dates.
//!
//! No tick, no edge and no arc of the bar crosses a date. Under the bar the block of a date begins at the lower end of the tick, or at the bar's edge where the tick ends inside it, and grows
//! downward; the first and the last date begin [`REACH`] lower. Over the bar is the mirror. In the bar a date has its middle on its mark where the tick leaves its words free, and stands beside the
//! tick where it does not; the row of dates stands under the bar when one of them has no room there. A block is as wide as its words on one line, and where the way to the next date that shows is
//! shorter it is as wide as that way, and at least [`NARROWEST`]. A date whose words would lie over those of the date before it, or of the last one, shows none.
//!
//! Every length here is a share of the height of a mark, which is the height of the bar as it is dropped, and a height is told from the lower edge of the mark, whose middle is on the line. The
//! mark's shape holds these shares, so that its figure keeps them at any size.

/// The narrowest block that a date breaks in (M4): 0.737 in for a mark of 9 mm.
pub(super) const NARROWEST: f64 = 0.737 * 25.4 / 9.0;

/// The width of the block of the first and of the last date, unless their words are wider: 25 mm for a mark of 9 mm.
const WIDE_END: f64 = 25.0 / 9.0;

/// The height of the block of a date, whose words stand in the middle of it, unless they are higher: the figure of a mark has it too.
pub(super) const BLOCK: f64 = 0.69;

/// How far a tick reaches past the edge of the bar, or into it, and how much further from the bar the first and the last date stand: 3 mm for a mark of 9 mm.
const REACH: f64 = 1.0 / 3.0;

/// How far the end of a cylinder bulges, a share of the bar's height.
const BULGE: f64 = 0.25;

/// The form of a timeline's bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    Block,
    Line,
    Ruler,
    Divided,
    Cylindrical,
}

/// What the tick of a mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tick {
    Line,
    Extended,
    Inside,
    Outside,
}

/// Where the ticks and where the dates stand across the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Across {
    Upper,
    Middle,
    Lower,
}

/// What a timeline says of its marks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bar {
    pub(super) form: Form,
    pub(super) tick: Tick,
    pub(super) ticks: Across,
    pub(super) dates: Across,
    /// The bar's height.
    pub(super) high: f64,
    /// Whether the marks stand the other way up than the bar, and whether they are read from its finish to its start, as those of a timeline drawn from right to left are.
    pub(super) is_upside_down: bool,
    pub(super) is_backwards: bool,
    /// Whether the first and the last date keep inside the ends of the bar, where the lines of an expanded timeline run.
    pub(super) keeps_inside: bool,
}

/// A mark and its words: how far along the line it stands, from the left as the marks are read, how wide its words are on one line and how much margin its block has on each side.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub(super) along: f64,
    pub(super) words: f64,
    pub(super) margin: f64,
}

/// What a mark draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dress {
    /// The ends of its tick.
    pub(super) from: f64,
    pub(super) to: f64,
    /// Whether the same tick stands at the other edge of the bar too.
    pub(super) is_twice: bool,
    /// The height that the block of the date begins at, and the way it grows from there: down (−1), up (1) or both ways (0).
    pub(super) at: f64,
    pub(super) grows: f64,
    /// Whether the block ends at the mark (−1), stands with its middle on it (0) or begins at it (1), and how far from it.
    pub(super) side: f64,
    pub(super) off: f64,
    pub(super) wide: f64,
    pub(super) is_hidden: bool,
}

impl Bar {
    /// The height of the place at the share `share` of the bar.
    fn level(&self, share: f64) -> f64 {
        let share = if self.is_upside_down { 1.0 - share } else { share };
        0.5 + (share - 0.5) * self.high
    }

    /// The lower and the upper edge of what the bar draws at a mark.
    fn edges(&self) -> (f64, f64) {
        if self.form == Form::Line { (0.5, 0.5) } else { (0.5 - self.high / 2.0, 0.5 + self.high / 2.0) }
    }

    /// The ends of the tick, and whether it stands at both edges.
    fn tick(&self) -> (f64, f64, bool) {
        let (low, high) = (0.5 - self.high / 2.0, 0.5 + self.high / 2.0);
        let (under, over) = self.edges();
        match (self.tick, self.ticks) {
            (Tick::Line, Across::Upper) => (0.5, high, false),
            (Tick::Line, Across::Middle) => (low, high, false),
            (Tick::Line, Across::Lower) => (low, 0.5, false),
            (Tick::Extended, Across::Upper) => (0.5, high + REACH, false),
            (Tick::Extended, Across::Middle) => (low - REACH, high + REACH, false),
            (Tick::Extended, Across::Lower) => (low - REACH, 0.5, false),
            // A line has no inside: the tick stands on it.
            (Tick::Inside, Across::Upper) if self.form == Form::Line => (0.5, 0.5 + REACH, false),
            (Tick::Inside, Across::Lower) if self.form == Form::Line => (0.5 - REACH, 0.5, false),
            (Tick::Inside, Across::Upper) => (over - REACH, over, false),
            (Tick::Inside, Across::Middle) => (0.5 - REACH / 2.0, 0.5 + REACH / 2.0, false),
            (Tick::Inside, Across::Lower) => (under, under + REACH, false),
            (Tick::Outside, Across::Upper) => (over, over + REACH, false),
            (Tick::Outside, Across::Middle) => (under - REACH, under, true),
            (Tick::Outside, Across::Lower) => (under - REACH, under, false),
        }
    }

    /// The heights between which the words of a date have the bar for themselves; a line has all the room over it.
    fn room(&self) -> (f64, f64) {
        let (one, other) = match self.form {
            Form::Block | Form::Cylindrical => (0.0, 1.0),
            Form::Ruler => (0.4, 1.0),
            Form::Divided => (0.5, 1.0),
            Form::Line => return (0.5, f64::INFINITY),
        };
        let (a, b) = (self.level(one), self.level(other));
        (a.min(b), a.max(b))
    }

    /// Whether the date of the mark `i` of `count` ends at its mark (−1), begins at it (1) or has its middle on it, over or under the bar.
    fn side(&self, i: usize, count: usize) -> f64 {
        match i {
            0 if self.keeps_inside => 1.0,
            _ if self.keeps_inside && i.saturating_add(1) == count => -1.0,
            _ => 0.0,
        }
    }

    /// How far the end of a cylinder reaches into the bar at the first and at the last mark.
    fn ends(&self) -> (f64, f64) {
        match (self.form, self.is_backwards) {
            (Form::Cylindrical, false) => (BULGE * self.high, 0.0),
            (Form::Cylindrical, true) => (0.0, BULGE * self.high),
            _ => (0.0, 0.0),
        }
    }
}

/// The ticks and the dates of the marks `spots`, which stand from left to right. `height` says how high the words of a mark are in a block of a width, margins and all.
pub(super) fn lay(bar: &Bar, spots: &[Spot], height: impl Fn(usize, f64) -> f64) -> Vec<Dress> {
    let (from, to, is_twice) = bar.tick();
    let bare = Dress { from, to, is_twice, at: 0.5, grows: 0.0, side: 0.0, off: 0.0, wide: NARROWEST, is_hidden: false };
    if bar.dates == Across::Middle
        && let Some(row) = on_the_marks(bar, spots, bare, &height).or_else(|| beside_the_ticks(bar, spots, bare, &height))
    {
        return row;
    }
    // A tick at both edges reaches as far over the bar as under it.
    let (lowest, highest) = (if is_twice { from.min(1.0 - to) } else { from }, if is_twice { to.max(1.0 - from) } else { to });
    let (under, over) = bar.edges();
    let (at, grows) = if bar.dates == Across::Upper { (over.max(highest), 1.0) } else { (under.min(lowest), -1.0) };
    beside_the_bar(bar, spots, Dress { at, grows, ..bare })
}

/// The height that a date in the bar begins at and the way it grows: from the middle of the room, or up from a line.
fn in_the_room((floor, ceiling): (f64, f64)) -> (f64, f64) {
    if ceiling.is_finite() { ((floor + ceiling) / 2.0, 0.0) } else { (floor, 1.0) }
}

/// The dates in the bar, each on one line with its middle on its mark, the first after its tick and the last before it, for they stand at the ends of the bar; `None` when a tick crosses one of them or
/// one has no room.
fn on_the_marks(bar: &Bar, spots: &[Spot], bare: Dress, height: &impl Fn(usize, f64) -> f64) -> Option<Vec<Dress>> {
    let (floor, ceiling) = bar.room();
    let (at, grows) = in_the_room((floor, ceiling));
    let (first, last) = bar.ends();
    let end = spots.len().checked_sub(1).filter(|end| *end > 0)?;
    let mut reached = f64::NEG_INFINITY;
    let mut row = Vec::with_capacity(spots.len());
    for (i, spot) in spots.iter().enumerate() {
        let (side, off) = if i == 0 {
            (1.0, first)
        } else if i == end {
            (-1.0, last)
        } else {
            (0.0, 0.0)
        };
        let wide = spot.words + 2.0 * spot.margin;
        let high = height(i, wide);
        let low = at + grows * BLOCK.max(high + 2.0 * spot.margin) / 2.0 - high / 2.0;
        let is_crossed = |from: f64, to: f64| from < low + high && to > low;
        let has_tick = is_crossed(bare.from, bare.to) || (bare.is_twice && is_crossed(1.0 - bare.to, 1.0 - bare.from));
        let middle = spot.along + side * (off + wide / 2.0);
        if (side == 0.0 && has_tick) || high > ceiling - floor || middle - spot.words / 2.0 < reached {
            return None;
        }
        reached = middle + spot.words / 2.0;
        row.push(Dress { at, grows, side, off, wide, ..bare });
    }
    Some(row)
}

/// The dates in the bar, each beside its tick, the last one before it; `None` when a date has no room there.
fn beside_the_ticks(bar: &Bar, spots: &[Spot], bare: Dress, height: &impl Fn(usize, f64) -> f64) -> Option<Vec<Dress>> {
    let (floor, ceiling) = bar.room();
    let (at, grows) = in_the_room((floor, ceiling));
    let (first, last) = bar.ends();
    let end = spots.len().checked_sub(1)?;
    let mut row = Vec::with_capacity(spots.len());
    for (i, spot) in spots.iter().enumerate() {
        let is_last = i == end;
        let way = if is_last { spot.along - spots.get(i.checked_sub(1)?)?.along } else { spots.get(i.saturating_add(1))?.along - spot.along };
        // The last stretch holds the last two dates.
        let way = if i.saturating_add(1) >= end { way / 2.0 } else { way };
        let off = if is_last { last } else { 0.0 } + if i == 0 { first } else { 0.0 };
        let wide = way - off;
        let needs = NARROWEST.min(spot.words + 2.0 * spot.margin);
        if wide < needs || height(i, wide) > ceiling - floor {
            return None;
        }
        row.push(Dress { at, grows, side: if is_last { -1.0 } else { 1.0 }, off, wide, ..bare });
    }
    Some(row)
}

/// The dates in a row over or under the bar, each with its middle at its mark, the first and the last further from the bar than the others.
fn beside_the_bar(bar: &Bar, spots: &[Spot], bare: Dress) -> Vec<Dress> {
    let shown = shown(bar, spots);
    let end = spots.len().saturating_sub(1);
    let marks: Vec<usize> = shown.iter().enumerate().filter(|(_, shows)| **shows).map(|(i, _)| i).collect();
    spots
        .iter()
        .enumerate()
        .map(|(i, spot)| {
            let side = bar.side(i, spots.len());
            let is_end = i == 0 || i == end;
            let at = if is_end { bare.at + bare.grows * REACH } else { bare.at };
            let Ok(place) = marks.binary_search(&i) else { return Dress { at, side, is_hidden: true, ..bare } };
            let next = [place.checked_sub(1), place.checked_add(1)].map(|at| at.and_then(|at| marks.get(at)).and_then(|at| spots.get(*at)));
            let way = room_beside(spot, side, next);
            let one_line = spot.words + 2.0 * spot.margin;
            // The margins of a block may lie over those of the next: its words do not.
            let fits = spot.words + side.abs() * spot.margin <= way;
            let wide = if !fits {
                way.max(NARROWEST)
            } else if is_end {
                one_line.max(WIDE_END)
            } else {
                one_line
            };
            Dress { at, side, wide, ..bare }
        })
        .collect()
}

/// How wide a date at `spot` may be for the dates `next` to it: the way to the nearer one, and half of it for a block that begins or ends at its mark, since the next one has its middle on its own.
fn room_beside(spot: &Spot, side: f64, next: [Option<&Spot>; 2]) -> f64 {
    let way = next.into_iter().flatten().map(|next| (next.along - spot.along).abs()).fold(f64::INFINITY, f64::min);
    if side == 0.0 { way } else { way / 2.0 }
}

/// Which dates show: the first, the last where it is clear of the first, and between them each whose words are clear of those of the one that shows before it and of the last.
fn shown(bar: &Bar, spots: &[Spot]) -> Vec<bool> {
    let end = spots.len().saturating_sub(1);
    // The stretch that the words of a mark take at the least: on one line, or broken in the narrowest block it can have.
    let taken: Vec<(f64, f64)> = spots
        .iter()
        .enumerate()
        .map(|(i, spot)| {
            let side = bar.side(i, spots.len());
            let next = [i.checked_sub(1), i.checked_add(1)].map(|at| at.and_then(|at| spots.get(at)));
            let words = spot.words.min(room_beside(spot, side, next).max(NARROWEST) - 2.0 * spot.margin);
            let middle = spot.along + side * (spot.margin + words / 2.0);
            (middle - words / 2.0, middle + words / 2.0)
        })
        .collect();
    let limit = taken.last().map_or(f64::INFINITY, |last| last.0);
    let mut reached = f64::NEG_INFINITY;
    taken
        .iter()
        .enumerate()
        .map(|(i, (from, to))| {
            let shows = i == 0 || (*from >= reached && (i == end || *to <= limit));
            if shows {
                reached = *to;
            }
            shows
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/schedule/follow/band/tests.rs"]
mod tests;
