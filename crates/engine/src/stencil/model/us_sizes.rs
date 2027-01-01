//! The US size of a built-in master that its family holds in its metric size alone.
//!
//! **One table for every stencil**: a row gives a master's size on a US page, the run of a line's ends and the scale of its master page, and it wins
//! over a US size the family holds. `cargo xtask stencil-tables` writes the rows from the measured sizes. The basic set's are in every
//! program; the others stand in the stencil files and the index of a shipped program, so only a build with the tables holds them.
//!
//! A master with a row is built as it always was on a metric page, under the identity it always had, and once more on a US page.

mod rows;

use crate::stencil::Units;

/// What the table says of a master on a US page. Every length but `paper` is in inches of the drawing: a door is 36, at whatever scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UsSize {
    /// The width, or the distance between the ends of a line.
    pub width: f64,
    /// `None` for a line whose height is its rise or its family's own.
    pub height: Option<f64>,
    /// The way from the begin of a line to its end, across and up.
    pub run: Option<(f64, f64)>,
    /// The `PageScale` and the `DrawingScale` of the master's page.
    pub scale: (f64, f64),
}

/// How a US master holds what stands outside its box: a name below it, and the handle that moves it. **It is as far from the box as on a metric page**, for it is as far as its letters are high,
/// and they are the same on both; what stands inside goes with the box. The masters that were read otherwise stand in a list of their own, and single handles
/// whose US places were read stand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Outside {
    /// The width and the height of the metric box on paper over those of the US one.
    ratio: (f64, f64),
    /// Whether the handles outside the box go with it as those inside do, and whether the words do.
    with_box: (bool, bool),
    /// The rows of the master's single handles whose places were read: row, x and y as shares of the US size or a length on its paper in inches.
    places: &'static [(&'static str, &'static str, f64, f64)],
}

impl Outside {
    /// The place of `row` where the table of the US handles gives it; `None` for a handle that stands by the rules.
    pub(crate) fn place(self, row: &str) -> Option<(f64, f64)> {
        self.places.iter().find(|&&(_, held, _, _)| held == row).map(|&(_, _, x, y)| (x, y))
    }

    /// The places `x` and `y` of a handle, shares of the metric box, as shares of the US one. A handle with a row goes by its row and by nothing else; only a behaviour that keeps a distance
    /// (`xcon` and `ycon`, 2 from the left edge or the bottom, 4 from the right edge or the top) has one to keep otherwise.
    pub(crate) fn handle(self, row: &str, (x, y): (f64, f64), (xcon, ycon): (u8, u8)) -> (f64, f64) {
        if let Some(place) = self.place(row) {
            return place;
        }
        if self.with_box.0 {
            return (x, y);
        }
        let side = |share: f64, code: u8, ratio: f64| match code % 5 {
            2 if share < 0.0 => kept(share, ratio),
            4 if share > 1.0 => kept(share, ratio),
            _ => share,
        };
        (side(x, xcon, self.ratio.0), side(y, ycon, self.ratio.1))
    }

    /// [`Outside::handle`] in a family whose words stand in the block `block`, its middle and its size as shares of the box: a handle at the middle of the words stays there, whatever its behaviour.
    #[cfg(feature = "stencil-tables")]
    pub(crate) fn handle_of_words(self, row: &str, at: (f64, f64), codes: (u8, u8), block: Option<[f64; 4]>) -> (f64, f64) {
        if let Some(place) = self.place(row) {
            return place;
        }
        let (x, y) = self.handle(row, at, codes);
        let on_words = block.is_some_and(|[_, middle, _, _]| (middle - at.1).abs() < 0.002);
        (x, if on_words { self.words((at.1, 0.0)).0 } else { y })
    }

    /// The middle `y` and the height `high` of a block of words, shares of the height of the metric box, as shares of that of the US one.
    #[cfg(feature = "stencil-tables")]
    pub(crate) fn words(self, (y, high): (f64, f64)) -> (f64, f64) {
        if self.with_box.1 || (0.0..=1.0).contains(&y) {
            return (y, high);
        }
        (kept(y, self.ratio.1), nine(high * self.ratio.1))
    }
}

/// The place `share` outside a side, as a share of a side `ratio` times as short, as far from the box as it was.
fn kept(share: f64, ratio: f64) -> f64 {
    nine(if share < 0.0 { share * ratio } else { 1.0 + (share - 1.0) * ratio })
}

/// `share` to nine places, so that a formula says a number a person can read.
fn nine(share: f64) -> f64 {
    (share * 1.0e9).round() / 1.0e9
}

/// The row of the master `id`; `None` for a master of one size, and for one whose family holds both.
pub(crate) fn of(id: &str) -> Option<&'static UsSize> {
    if let Some(installed) = crate::test_support::us_sizes::installed(id) {
        return installed;
    }
    found(rows::BASIC, id).or_else(|| rest(id))
}

/// The size of the master `id` for a family that draws in lengths of its own, `high` the height of a line whose row gives none.
pub(crate) fn box_of(id: &str, high: f64) -> Option<(f64, f64)> {
    of(id).map(|row| (row.width, row.height.unwrap_or(high)))
}

/// How the master `id` holds what stands outside its box on a page of `units`, `metric` the size of the metric master on paper: `None` on a metric page and for a master with no row.
pub(crate) fn outside(id: &str, units: Units, metric: (f64, f64)) -> Option<Outside> {
    let row = of(id).filter(|_| units == Units::Us)?;
    let over = |metric: f64, us: f64| {
        let paper = us * row.scale.0 / row.scale.1;
        if metric > 0.0 && paper > 0.0 { metric / paper } else { 1.0 }
    };
    Some(Outside {
        ratio: (over(metric.0, row.width), row.height.map_or(1.0, |high| over(metric.1, high))),
        with_box: with_box(id),
        places: handle_places(id),
    })
}

/// [`outside`] of the master `spec`: a row of the US sizes stands for it, or a US form of its family.
#[cfg(feature = "stencil-tables")]
pub(crate) fn outside_of(spec: &crate::stencil::MasterSpec, units: Units) -> Option<Outside> {
    let (width, height) = spec.size_in(Units::Metric);
    let drawn = spec.master_scale(Units::Metric).denominator();
    let metric = (width / drawn, height / drawn);
    if let Some(outside) = outside(spec.id, units, metric) {
        return Some(outside);
    }
    if units != Units::Us || !spec.has_family_sizes() {
        return None;
    }
    if spec.id != "building-core.multi-urinal" {
        return Some(Outside { ratio: (1.0, 1.0), with_box: with_box(spec.id), places: handle_places(spec.id) });
    }
    let (width, height) = spec.size_in(Units::Us);
    let drawn = spec.master_scale(Units::Us).denominator();
    let us = (width / drawn, height / drawn);
    let over = |metric: f64, us: f64| if metric > 0.0 && us > 0.0 { metric / us } else { 1.0 };
    Some(Outside { ratio: (over(metric.0, us.0), over(metric.1, us.1)), with_box: with_box(spec.id), places: handle_places(spec.id) })
}

/// Whether the master `id` has a row of single handles read on a US page.
pub(crate) fn has_handle_places(id: &str) -> bool {
    !handle_places(id).is_empty()
}

/// The rows of the single handles of master `id`, in the order of the rows.
#[cfg(feature = "stencil-tables")]
fn handle_places(id: &str) -> &'static [(&'static str, &'static str, f64, f64)] {
    let rows = rows::HANDLE_PLACES;
    let start = rows.partition_point(|&(master, _, _, _)| master < id);
    let end = rows.partition_point(|&(master, _, _, _)| master <= id);
    &rows[start..end]
}

/// No master outside the tables has a row of single handle places.
#[cfg(not(feature = "stencil-tables"))]
fn handle_places(_: &str) -> &'static [(&'static str, &'static str, f64, f64)] {
    &[]
}

/// Whether the handles, and whether the words, that the master `id` holds outside its box go with the box.
#[cfg(feature = "stencil-tables")]
pub(crate) fn with_box(id: &str) -> (bool, bool) {
    (rows::HANDLES_WITH_BOX.binary_search(&id).is_ok(), rows::WORDS_WITH_BOX.binary_search(&id).is_ok())
}

/// No master of the basic set is in either list.
#[cfg(not(feature = "stencil-tables"))]
fn with_box(_: &str) -> (bool, bool) {
    (false, false)
}

#[cfg(feature = "stencil-tables")]
fn rest(id: &str) -> Option<&'static UsSize> {
    found(rows::REST, id)
}

#[cfg(not(feature = "stencil-tables"))]
fn rest(_: &str) -> Option<&'static UsSize> {
    None
}

/// The row of `id` in `rows`, which stand in the order of the ids.
fn found(rows: &'static [(&'static str, UsSize)], id: &str) -> Option<&'static UsSize> {
    rows.binary_search_by_key(&id, |(held, _)| held).ok().and_then(|at| rows.get(at)).map(|(_, row)| row)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/us_sizes/tests.rs"]
mod tests;
