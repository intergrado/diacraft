//! The widths of the columns and the heights of the rows, over whole hundredths of a millimetre.

/// The most passes of the loop of R7.
const PASSES: usize = 100;

/// A cell as the columns ask of it: where it begins, the columns it covers and the least width it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellWidth {
    pub column: usize,
    pub columns: usize,
    pub least: i64,
}

/// A cell as the rows ask of it: where it begins, the rows it covers and the least height its words need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowCell {
    pub row: usize,
    pub rows: usize,
    pub least: i64,
}

/// The tracks of one direction with each track in which no cell begins joined to the one before, for the arithmetic.
struct Joined {
    /// The joined track of each track.
    group_of: Vec<usize>,
    /// The stated size of each joined track.
    sizes: Vec<i64>,
    /// The cells over the joined tracks.
    cells: Vec<CellWidth>,
}

impl Joined {
    fn of(stated: &[i64], cells: &[CellWidth]) -> Joined {
        let mut begins = vec![false; stated.len()];
        for cell in cells {
            if let Some(slot) = begins.get_mut(cell.column) {
                *slot = true;
            }
        }
        let mut group_of = Vec::with_capacity(stated.len());
        let mut sizes: Vec<i64> = Vec::new();
        for (at, width) in stated.iter().enumerate() {
            match sizes.last_mut() {
                Some(total) if begins.get(at) != Some(&true) => *total = total.saturating_add(*width),
                _ => sizes.push(*width),
            }
            group_of.push(sizes.len() - 1);
        }
        let group = |at: usize| group_of.get(at).copied().unwrap_or(0);
        let over = cells
            .iter()
            .map(|c| {
                let first = group(c.column);
                let last = group(c.column.saturating_add(c.columns).saturating_sub(1));
                CellWidth { column: first, columns: last.saturating_sub(first) + 1, least: c.least }
            })
            .collect();
        Joined { group_of, sizes, cells: over }
    }

    /// The sizes `laid` of the joined tracks shared back over the tracks `stated`.
    fn back(&self, stated: &[i64], laid: &[i64]) -> Vec<i64> {
        split(stated, &self.group_of, &self.sizes, laid)
    }
}

/// The least width of a cell whose paddings at the left and at the right are `left` and `right`, in whole hundredths of a millimetre: the paddings and 1 mm.
pub fn least_width(left: i64, right: i64) -> i64 {
    left.saturating_add(right).saturating_add(100)
}

fn sum(values: impl Iterator<Item = i64>) -> i64 {
    values.fold(0, i64::saturating_add)
}

/// `amount` shared by `part` of `whole`, cut towards 0; 0 when there is no whole.
fn portion(amount: i64, part: i64, whole: i64) -> i64 {
    let shared = i128::from(amount).checked_mul(i128::from(part)).and_then(|n| n.checked_div(i128::from(whole))).unwrap_or(0);
    i64::try_from(shared).unwrap_or(0)
}

/// The stated widths: a column's own width, else its share of what the columns with a width leave of the frame.
pub fn column_stated(widths: &[Option<i64>], shares: &[Option<u32>], frame: Option<i64>) -> Vec<i64> {
    let left = frame.map_or(0, |f| f.saturating_sub(sum(widths.iter().flatten().copied())).max(0));
    let of = |at: usize| i64::from(shares.get(at).copied().flatten().unwrap_or(1));
    let parts = sum(widths.iter().enumerate().filter(|(_, w)| w.is_none()).map(|(at, _)| of(at)));
    widths.iter().enumerate().map(|(at, width)| width.unwrap_or_else(|| portion(left, of(at), parts))).collect()
}

/// The stated heights: a row's own, else an equal share of what the others leave of the frame, else `fallback`, the height of one line in its cells.
pub(super) fn row_stated(heights: &[Option<i64>], fallback: &[i64], frame: Option<i64>) -> Vec<i64> {
    let left = frame.map_or(0, |f| f.saturating_sub(sum(heights.iter().flatten().copied())).max(0));
    let without = i64::try_from(heights.iter().filter(|h| h.is_none()).count()).unwrap_or(i64::MAX);
    let each = portion(left, 1, without);
    let of = |at: usize| if each > 0 { each } else { fallback.get(at).copied().unwrap_or(0) };
    heights.iter().enumerate().map(|(at, height)| height.unwrap_or_else(|| of(at))).collect()
}

/// The tracks laid against `frame`, none below its least size. Without a frame size they keep the sizes of step 1.
pub(super) fn lay(stated: &[i64], least: &[i64], frame: Option<i64>) -> Vec<i64> {
    let least_of = |at: usize| least.get(at).copied().unwrap_or(0);
    let mut size: Vec<i64> = stated.iter().enumerate().map(|(at, s)| (*s).max(least_of(at))).collect();
    let Some(frame) = frame else { return size };
    let mut extra = frame.saturating_sub(sum(size.iter().copied()));
    for _ in 0..PASSES {
        if extra == 0 {
            break;
        }
        for (at, s) in size.iter_mut().enumerate() {
            if *s < least_of(at) {
                extra = extra.saturating_sub(least_of(at).saturating_sub(*s));
                *s = least_of(at);
            }
        }
        if !shared(&mut size, least, extra) {
            break;
        }
        if holds(&size, least) {
            break;
        }
    }
    size
}

/// Steps 4 and 5 of R7: `extra` shared over the tracks that take part by their sizes, the last track of the table taking what is left when it is one of them. `false` when no track takes part or
/// nothing is left to share.
fn shared(size: &mut [i64], least: &[i64], extra: i64) -> bool {
    let least_of = |at: usize| least.get(at).copied().unwrap_or(0);
    let whole = sum(size.iter().enumerate().filter(|(at, s)| extra > 0 || **s > least_of(*at)).map(|(_, s)| *s));
    if whole == 0 || extra == 0 {
        return false;
    }
    let last = size.len().saturating_sub(1);
    let mut given = 0i64;
    for (at, s) in size.iter_mut().enumerate() {
        if extra <= 0 && *s <= least_of(at) {
            continue;
        }
        let share = if at == last { extra.saturating_sub(given) } else { portion(extra, *s, whole) };
        given = given.saturating_add(share);
        *s = s.saturating_add(share);
    }
    true
}

/// Whether no track is below its least size.
fn holds(size: &[i64], least: &[i64]) -> bool {
    size.iter().enumerate().all(|(at, s)| *s >= least.get(at).copied().unwrap_or(0))
}

/// Gives each track below its least size that size.
fn raise(size: &mut [i64], least: &[i64]) {
    for (s, least) in size.iter_mut().zip(least) {
        *s = (*s).max(*least);
    }
}

/// The loop of R7 for a table that got a new size: each pass works out the least sizes anew from the sizes that the tracks have then, and what is left to share as the frame less their sum. So
/// no track is below its least size, and the tracks add up to the frame while any has some to give.
fn lay_resized(stated: &[i64], cells: &mut [CellWidth], frame: i64) -> Vec<i64> {
    let mut size = stated.to_vec();
    raise(&mut size, &least_widths(stated, cells, false));
    for _ in 0..PASSES {
        let least = least_widths(&size, cells, false);
        raise(&mut size, &least);
        let extra = frame.saturating_sub(sum(size.iter().copied()));
        if !shared(&mut size, &least, extra) || holds(&size, &least_widths(&size, cells, false)) {
            break;
        }
    }
    let least = least_widths(&size, cells, false);
    raise(&mut size, &least);
    size
}

/// The least sizes that the cells ask of their last track, `stated` holding the sizes of step 1 before them. A cell over several tracks that begins in the first asks for all of its size when
/// `first_asks_all`, and else only for what its tracks before the last lack of it, as every later cell does.
fn least_widths(stated: &[i64], cells: &mut [CellWidth], first_asks_all: bool) -> Vec<i64> {
    cells.sort_by_key(|c| (c.columns > 1, c.column.saturating_add(c.columns)));
    let mut least = vec![0i64; stated.len()];
    for cell in cells.iter() {
        let last = cell.column.saturating_add(cell.columns).saturating_sub(1);
        let mut need = cell.least;
        if cell.column > 0 || !first_asks_all {
            let before = (cell.column..last).map(|at| stated.get(at).copied().unwrap_or(0).max(least.get(at).copied().unwrap_or(0)));
            need = need.saturating_sub(sum(before));
        }
        if let Some(slot) = least.get_mut(last) {
            *slot = (*slot).max(need);
        }
    }
    least
}

/// The columns' widths as shown, in whole hundredths of a millimetre, `stated` the widths the file states and `frame` the width of its frame.
pub fn columns(stated: &[i64], cells: &[CellWidth], frame: Option<i64>) -> Vec<i64> {
    tracks(stated, cells, frame, true)
}

/// The width that a new size gives a table whose columns state `stated` and are asked to be `asked` wide, in whole hundredths of a millimetre: `asked` when the columns take it, and else one
/// above it that they do. They take a width when the first pass of R7 has none to share or shares it and then leaves no column below its least width. The last column takes what the cut shares of the
/// others leave, so near the least widths a width that is taken and one that is not stand side by side.
pub fn frame_that_fits(stated: &[i64], cells: &[CellWidth], asked: i64) -> i64 {
    let mut split = Joined::of(stated, cells);
    let least = least_widths(&split.sizes, &mut split.cells, true);
    let mut size = split.sizes.clone();
    raise(&mut size, &least);
    let fits = |frame: i64| {
        let mut laid = size.clone();
        let extra = frame.saturating_sub(sum(laid.iter().copied()));
        (extra == 0 || shared(&mut laid, &least, extra)) && holds(&laid, &least)
    };
    // No width is below nothing: the halves of two numbers that are not below 0 always lie below the larger one, so the search ends.
    let asked = asked.max(0);
    if fits(asked) {
        return asked;
    }
    // The sum of the columns is always taken: `high` stays a width that is taken, and `low` comes up to it.
    let (mut low, mut high) = (asked, sum(size.iter().copied()));
    while low < high {
        let middle = low.midpoint(high);
        if fits(middle) {
            high = middle;
        } else {
            low = middle.saturating_add(1);
        }
    }
    high.max(asked)
}

/// The rows' heights for what their words need, in whole hundredths of a millimetre: none below its least height, against the frame's height. A cell over several rows asks its last row
/// for what the rows before lack, from the first row on too.
pub fn row_heights(stated: &[i64], cells: &[RowCell], frame: Option<i64>) -> Vec<i64> {
    tracks(stated, &as_tracks(cells), frame, false)
}

/// [`row_heights`] for a table that got a new size: the rows add up to `frame`, or to what their words need when that is more.
pub fn row_heights_resized(stated: &[i64], cells: &[RowCell], frame: i64) -> Vec<i64> {
    let mut split = Joined::of(stated, &as_tracks(cells));
    let laid = lay_resized(&split.sizes, &mut split.cells, frame);
    split.back(stated, &laid)
}

/// The cells of rows as cells of tracks.
fn as_tracks(cells: &[RowCell]) -> Vec<CellWidth> {
    cells.iter().map(|cell| CellWidth { column: cell.row, columns: cell.rows, least: cell.least }).collect()
}

/// The tracks of one direction laid out. A track in which no cell begins is joined to the one before for the arithmetic, and takes its share of what they get together.
fn tracks(stated: &[i64], cells: &[CellWidth], frame: Option<i64>, first_asks_all: bool) -> Vec<i64> {
    let mut over = Joined::of(stated, cells);
    let least = least_widths(&over.sizes, &mut over.cells, first_asks_all);
    let laid = lay(&over.sizes, &least, frame);
    over.back(stated, &laid)
}

/// Each joined width shared back over its columns by their stated widths; the last column of a group takes what is left.
fn split(stated: &[i64], group_of: &[usize], joined: &[i64], laid: &[i64]) -> Vec<i64> {
    let mut given = 0i64;
    stated
        .iter()
        .enumerate()
        .map(|(at, width)| {
            let group = group_of.get(at).copied().unwrap_or(0);
            let total = laid.get(group).copied().unwrap_or(0);
            let ends = group_of.get(at + 1) != Some(&group);
            let share = if ends { total.saturating_sub(given) } else { portion(total, *width, joined.get(group).copied().unwrap_or(0)) };
            given = if ends { 0 } else { given.saturating_add(share) };
            share
        })
        .collect()
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/elements/table/sizes/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/table/sizes/tests.rs"]
mod tests;
