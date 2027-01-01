//! The nearest entry: the walk by channel sums answers what a look at every entry answers.

use super::Nearest;

/// The answer of looking at every entry: the nearest, the earlier of two equally near.
fn every_entry(list: &[[u8; 3]], color: [u8; 3]) -> u8 {
    let distance = |entry: &[u8; 3]| entry.iter().zip(color).map(|(&a, b)| u32::from(a.abs_diff(b)).pow(2)).sum::<u32>();
    let best = list.iter().enumerate().min_by_key(|&(at, entry)| (distance(entry), at));
    u8::try_from(best.map_or(0, |(at, _)| at)).unwrap_or(0)
}

/// Colours spread over the whole cube, the same on every run.
fn scattered(count: u32) -> impl Iterator<Item = [u8; 3]> {
    (0..count).map(|i| {
        let [r, g, b, _] = i.wrapping_mul(2_654_435_761).to_be_bytes();
        [r, g, b]
    })
}

#[test]
fn the_answer_is_the_one_of_looking_at_every_entry() {
    for entries in [1, 2, 16, 255, 256] {
        let list: Vec<[u8; 3]> = scattered(entries).collect();
        let mut nearest = Nearest::new(&list);
        for color in scattered(4_000).map(|[r, g, b]| [b, r, g]) {
            assert_eq!(nearest.index_of(color), every_entry(&list, color), "{color:?} of {entries}");
            // The second ask is answered from what the first one found.
            assert_eq!(nearest.index_of(color), every_entry(&list, color), "{color:?} of {entries}, again");
        }
    }
}

#[test]
fn of_two_equally_near_entries_the_earlier_one_wins() {
    let list = [[10, 0, 0], [0, 10, 0], [0, 0, 10], [10, 0, 0]];
    let mut nearest = Nearest::new(&list);
    assert_eq!(nearest.index_of([10, 0, 0]), 0);
    assert_eq!(nearest.index_of([5, 5, 0]), 0);
    assert_eq!(nearest.index_of([0, 5, 5]), 1);
}

#[test]
fn an_empty_list_answers_0() {
    assert_eq!(Nearest::new(&[]).index_of([1, 2, 3]), 0);
}
