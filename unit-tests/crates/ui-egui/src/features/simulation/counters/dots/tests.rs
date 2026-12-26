//! The dots live as long as their way, and no more than [`MOST`] at once.

use std::time::Duration;

use diacraft_engine::simulation::{FlowId, Move, Ticks};

use super::{Dots, LIFE, MOST};

fn moves(n: u32) -> Vec<Move> {
    (0..n).map(|flow| Move { at: Ticks::ZERO, flow: FlowId(flow) }).collect()
}

#[test]
fn a_dot_goes_its_way_in_its_time_and_is_then_gone() {
    let mut dots = Dots::default();
    dots.add(&moves(1), Duration::ZERO);
    for (now, share) in [(Duration::ZERO, 0.0), (LIFE / 2, 0.5), (LIFE, 1.0)] {
        let seen: Vec<_> = dots.on_the_way(now).collect();
        assert_eq!(seen.len(), 1);
        assert!((seen[0].1 - share).abs() < 1e-6, "{now:?}: {}", seen[0].1);
    }
    dots.expire(LIFE - Duration::from_millis(1));
    assert!(!dots.is_empty());
    dots.expire(LIFE);
    assert!(dots.is_empty());
}

#[test]
fn no_more_than_the_most_are_on_the_way_at_once() {
    let mut dots = Dots::default();
    dots.add(&moves(100_000), Duration::ZERO);
    assert_eq!(dots.on_the_way(Duration::ZERO).count(), MOST);
    dots.add(&moves(10), Duration::ZERO);
    assert_eq!(dots.on_the_way(Duration::ZERO).count(), MOST);
    dots.expire(LIFE);
    dots.add(&moves(10), LIFE);
    assert_eq!(dots.on_the_way(LIFE).count(), 10);
}
