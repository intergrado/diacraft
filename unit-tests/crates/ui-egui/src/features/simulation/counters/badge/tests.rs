//! What a badge writes of a count, and how wide it is for what it tells.

use egui::pos2;

use super::{Badge, Shown, short};
use crate::features::simulation::counters::Tally;

#[test]
fn a_count_of_ten_thousand_or_more_is_shortened() {
    let written = [0, 7, 999, 9_999, 10_000, 12_449, 12_999, 999_999, 1_000_000, 1_250_000].map(short);
    assert_eq!(written, ["0", "7", "999", "9,999", "10k", "12.4k", "12.9k", "999.9k", "1M", "1.2M"]);
}

fn badge(shown: Shown) -> Badge {
    let tally = Tally { completed: 12_404, inside: 3, waiting: 1 };
    Badge::new(1, tally, shown, pos2(100.0, 50.0), |words: &str| f32::from(u8::try_from(words.len()).unwrap()) * 6.0)
}

#[test]
fn the_tip_tells_the_whole_numbers_of_what_the_badge_shows() {
    assert_eq!(badge(Shown::Done).words(), "Completed: 12,404");
    assert_eq!(badge(Shown::Inside).words(), "Completed: 12,404\nInside: 3");
    assert_eq!(badge(Shown::Waiting).words(), "Completed: 12,404\nInside: 3\nWaiting: 1");
}

#[test]
fn a_badge_is_wider_for_more_counts_and_hangs_at_its_top_middle() {
    let [done, inside, waiting] = [Shown::Done, Shown::Inside, Shown::Waiting].map(|shown| badge(shown).rect);
    assert!(done.width() < inside.width() && inside.width() < waiting.width());
    for rect in [done, inside, waiting] {
        assert!((rect.center().x - 100.0).abs() < 0.01 && (rect.top() - 50.0).abs() < 0.01, "{rect:?}");
    }
}
