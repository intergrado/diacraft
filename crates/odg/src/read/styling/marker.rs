//! The line end that stands in for a marker of another program: a number by the marker's outline. A marker's
//! name is translated, so nothing is read from it: six measures of the outline pick the row of the table.

mod measures;
mod outline;

use measures::Measures;

/// The numbers a marker stands in with: one for an end that is centred on the line's end (`draw:marker-*-center`), and one for one that is not.
/// They differ only for a disc and a diamond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stand {
    pub centred: u8,
    pub plain: u8,
}

impl Stand {
    /// The stand-in of an outline that says nothing: an empty one, a path that does not read, one past the limits.
    pub(crate) const UNKNOWN: Stand = Stand::both(4);

    const fn both(number: u8) -> Stand {
        Stand { centred: number, plain: number }
    }

    /// The number for an end that is centred on the line's end or not.
    pub(crate) fn number(self, centred: bool) -> u8 {
        if centred { self.centred } else { self.plain }
    }
}

/// The stand-in of a marker whose path is `d`, with the points the outline came to (the work done, for the read's count).
pub(crate) fn stand_in(d: Option<&str>) -> (Stand, usize) {
    let Some(paths) = d.and_then(outline::subpaths) else { return (Stand::UNKNOWN, 0) };
    let points = paths.iter().map(Vec::len).sum();
    (measures::of(&paths).map_or(Stand::UNKNOWN, |m| table(&m)), points)
}

/// The number of a length: short under 0.75 times as long as wide, the middle one under 1.25 times, the last one above.
fn by_length(ratio: f64, short: u8, middle: u8, long: u8) -> Stand {
    Stand::both(if ratio < 0.75 {
        short
    } else if ratio < 1.25 {
        middle
    } else {
        long
    })
}

/// The table: the first row that applies gives the number.
fn table(m: &Measures) -> Stand {
    let pick = |solid: u8, hollow: u8| Stand::both(if m.hollow { hollow } else { solid });
    // A disc or a diamond is centred on the end or stands after it: hollow 20 or 41, solid 10 or 42.
    let ring = || if m.hollow { Stand { centred: 20, plain: 41 } } else { Stand { centred: 10, plain: 42 } };
    if !m.starts_inside && m.ends_inside {
        return Stand::both(27);
    }
    if !m.starts_inside && !m.ends_inside {
        return Stand::both(4);
    }
    if m.apex < 0.45 {
        return by_length(m.ratio, 1, 3, 12);
    }
    if m.apex < 0.95 && m.share < 1.0 / 3.0 {
        return pick(8, 19);
    }
    if m.apex < 0.95 {
        return pick(5, 17);
    }
    let level = (0.42..=0.58).contains(&m.mean_depth);
    if level && m.share >= 0.9 {
        return if m.ratio < 0.5 { Stand::both(24) } else { pick(11, 21) };
    }
    if level && m.share >= 0.7 {
        return ring();
    }
    if level && m.share >= 0.4 {
        return if m.hollow && m.ratio >= 1.5 { Stand::both(22) } else { ring() };
    }
    if m.mean_depth > 0.5 && m.share < 0.35 {
        return by_length(m.ratio, 1, 3, 12);
    }
    if m.mean_depth > 0.55 {
        return if m.hollow { by_length(m.ratio, 15, 16, 14) } else { by_length(m.ratio, 2, 4, 13) };
    }
    Stand::UNKNOWN
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/styling/marker/tests.rs"]
mod tests;
