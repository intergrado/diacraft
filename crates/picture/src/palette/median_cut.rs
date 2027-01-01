//! A list of colours made from a picture: median cut over a histogram of 6 bits a channel, then a few passes of k-means.

use super::nearest::Nearest;

/// The cells of the histogram: 64 levels a channel.
const CELLS: usize = 1 << 18;

/// The passes that move each entry to the mean of the colours nearest to it.
const PASSES: usize = 3;

/// The colours that fell into one cell of the histogram: how many, and the sum of each channel.
#[derive(Clone, Copy, Default)]
struct Cell {
    count: u64,
    sum: [u64; 3],
}

/// A run of cells, `start..end`, with the channel it is widest in and how much a split of it gains.
#[derive(Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
    channel: usize,
    score: u64,
}

/// At most `entries` colours that stand for `colours`, in the order of their values.
pub(super) fn median_cut(colours: impl Iterator<Item = [u8; 3]>, entries: usize) -> Vec<[u8; 3]> {
    let mut cells = histogram(colours);
    let spans = split(&mut cells, entries);
    let mut list: Vec<[u8; 3]> = spans.iter().filter_map(|span| mean_of(cells.get(span.start..span.end)?)).collect();
    for _ in 0..PASSES {
        refine(&cells, &mut list);
    }
    list.sort_unstable();
    list.dedup();
    list
}

/// The cells of `colours` that hold anything, in the order of their places.
fn histogram(colours: impl Iterator<Item = [u8; 3]>) -> Vec<Cell> {
    let mut histogram = vec![Cell::default(); CELLS];
    for colour in colours {
        let place = colour.iter().fold(0, |place, &channel| (place << 6) | usize::from(channel >> 2));
        if let Some(cell) = histogram.get_mut(place) {
            cell.count += 1;
            for (sum, &channel) in cell.sum.iter_mut().zip(&colour) {
                *sum += u64::from(channel);
            }
        }
    }
    histogram.retain(|cell| cell.count > 0);
    histogram
}

/// Cuts the cells into at most `entries` spans, always the one that gains most, at its middle pixel.
fn split(cells: &mut [Cell], entries: usize) -> Vec<Span> {
    let mut spans = vec![span_of(cells, 0, cells.len())];
    while spans.len() < entries {
        let widest = spans.iter().enumerate().max_by_key(|(at, span)| (span.score, usize::MAX - at));
        let Some((at, &span)) = widest.filter(|(_, span)| span.score > 0) else { break };
        let Some(part) = cells.get_mut(span.start..span.end) else { break };
        part.sort_by_key(|cell| fixed_point_mean(cell, span.channel));
        let middle = span.start + middle_of(part);
        let (first, second) = (span_of(cells, span.start, middle), span_of(cells, middle, span.end));
        if let Some(slot) = spans.get_mut(at) {
            *slot = first;
        }
        spans.push(second);
    }
    spans
}

/// The first cell past half of the pixels, leaving a cell on each side.
fn middle_of(part: &[Cell]) -> usize {
    let total: u64 = part.iter().map(|cell| cell.count).sum();
    let mut seen = 0;
    let past_half = part.iter().position(|cell| {
        seen += cell.count;
        seen * 2 >= total
    });
    past_half.map_or(1, |at| at + 1).clamp(1, part.len().saturating_sub(1).max(1))
}

/// The span `start..end`: its widest channel and the range of it times its pixels.
fn span_of(cells: &[Cell], start: usize, end: usize) -> Span {
    let part = cells.get(start..end).unwrap_or_default();
    let pixels: u64 = part.iter().map(|cell| cell.count).sum();
    let range = |channel: usize| {
        let means = part.iter().map(|cell| fixed_point_mean(cell, channel));
        let (low, high) = means.fold((u64::MAX, 0), |(low, high), mean| (low.min(mean), high.max(mean)));
        high.saturating_sub(low)
    };
    let channel = (0..3).max_by_key(|&channel| (range(channel), 3 - channel)).unwrap_or(0);
    let score = if part.len() < 2 { 0 } else { range(channel).saturating_mul(pixels) };
    Span { start, end, channel, score }
}

/// The mean of one channel of a cell, in 256ths of a level.
fn fixed_point_mean(cell: &Cell, channel: usize) -> u64 {
    cell.sum.get(channel).map_or(0, |sum| sum * 256 / cell.count.max(1))
}

/// The mean colour of `cells`, to the nearest level; none for no pixels.
fn mean_of(cells: &[Cell]) -> Option<[u8; 3]> {
    let mut total = Cell::default();
    for cell in cells {
        total.count += cell.count;
        for (sum, part) in total.sum.iter_mut().zip(cell.sum) {
            *sum += part;
        }
    }
    (total.count > 0).then(|| total.sum.map(|sum| u8::try_from((sum + total.count / 2) / total.count).unwrap_or(u8::MAX)))
}

/// One pass of k-means: each entry moves to the mean of the cells nearest to it; an entry nothing is nearest to stays.
fn refine(cells: &[Cell], list: &mut [[u8; 3]]) {
    let mut nearest = Nearest::new(list);
    let mut near = vec![Cell::default(); list.len()];
    for cell in cells {
        let Some(mean) = mean_of(std::slice::from_ref(cell)) else { continue };
        if let Some(sum) = near.get_mut(usize::from(nearest.index_of(mean))) {
            sum.count += cell.count;
            for (total, part) in sum.sum.iter_mut().zip(cell.sum) {
                *total += part;
            }
        }
    }
    for (entry, cell) in list.iter_mut().zip(&near) {
        if let Some(mean) = mean_of(std::slice::from_ref(cell)) {
            *entry = mean;
        }
    }
}
