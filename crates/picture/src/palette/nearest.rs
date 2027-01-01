//! The nearest colour of a list, by the squared distance of the three channels.

/// The most slots of the cache of answers, a power of two.
const SLOTS: usize = 1 << 16;

/// Finds the entry of a list nearest to a colour, remembering the answers it gave.
///
/// The entries are walked outwards from the one of the same channel sum: a colour whose sum differs by `d` is at least `d²/3` away, so
/// the walk stops where no entry can be nearer than the best found. The answer is exact, and of two equally near the earlier entry.
pub(super) struct Nearest {
    by_sum: Vec<Entry>,
    cache: Vec<Option<(u32, u8)>>,
}

/// An entry of the list, with its place and the sum of its channels.
#[derive(Clone, Copy)]
struct Entry {
    sum: u32,
    index: u8,
    color: [u8; 3],
}

impl Nearest {
    /// The finder over `list`, which holds at most 256 colours; the rest is not looked at.
    pub(super) fn new(list: &[[u8; 3]]) -> Self {
        let mut by_sum: Vec<Entry> = list.iter().zip(0..=u8::MAX).map(|(&color, index)| Entry { sum: sum(color), index, color }).collect();
        by_sum.sort_by_key(|entry| (entry.sum, entry.index));
        Self { by_sum, cache: vec![None; SLOTS] }
    }

    /// The place of the entry nearest to `color`; 0 for an empty list.
    pub(super) fn index_of(&mut self, color: [u8; 3]) -> u8 {
        let [r, g, b] = color;
        let key = u32::from_be_bytes([0, r, g, b]);
        let slot = usize::try_from(key.wrapping_mul(0x9E37_79B1) >> 16).unwrap_or(0);
        if let Some(&Some((cached, index))) = self.cache.get(slot)
            && cached == key
        {
            return index;
        }
        let index = self.search(color);
        if let Some(entry) = self.cache.get_mut(slot) {
            *entry = Some((key, index));
        }
        index
    }

    fn search(&self, color: [u8; 3]) -> u8 {
        let target = sum(color);
        let at = self.by_sum.partition_point(|entry| entry.sum < target);
        let (below, above) = self.by_sum.split_at(at.min(self.by_sum.len()));
        let mut best = (u32::MAX, u8::MAX);
        for entry in above {
            if !can_beat(target, entry, best.0) {
                break;
            }
            best = best.min((distance(color, entry.color), entry.index));
        }
        for entry in below.iter().rev() {
            if !can_beat(target, entry, best.0) {
                break;
            }
            best = best.min((distance(color, entry.color), entry.index));
        }
        if self.by_sum.is_empty() { 0 } else { best.1 }
    }
}

/// Whether an entry of this channel sum may be as near as `best` to a colour of sum `target`.
fn can_beat(target: u32, entry: &Entry, best: u32) -> bool {
    let apart = target.abs_diff(entry.sum);
    apart.saturating_mul(apart) <= best.saturating_mul(3)
}

fn sum(color: [u8; 3]) -> u32 {
    color.iter().map(|&channel| u32::from(channel)).sum()
}

fn distance(a: [u8; 3], b: [u8; 3]) -> u32 {
    a.iter().zip(b).map(|(&x, y)| u32::from(x.abs_diff(y)).pow(2)).sum()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/picture/src/palette/nearest/tests.rs"]
mod tests;
