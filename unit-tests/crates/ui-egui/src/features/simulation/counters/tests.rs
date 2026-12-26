//! The counts are read a few times a second while a run goes on, and at once when it stands.

use std::time::Duration;

use diacraft_engine::simulation::Level;

use super::{Counters, EVERY};
use crate::features::simulation::fixtures::{a_run, process};

#[test]
fn the_counts_are_read_again_after_a_tenth_of_a_second() {
    let mut run = a_run(&process(50), Level::Resources);
    let mut counters = Counters::default();
    counters.follow(&run.run, Duration::ZERO);
    let start = counters.of(0).unwrap();
    assert_eq!(start.completed, 0);
    run.run.step(5);
    counters.follow(&run.run, EVERY - Duration::from_millis(1));
    assert_eq!(counters.of(0).unwrap(), start, "no time went by for a new number");
    counters.follow(&run.run, EVERY);
    assert_ne!(counters.of(0).unwrap(), start);
    let read = counters.of(0).unwrap();
    run.run.step(5);
    counters.read(&run.run);
    assert_ne!(counters.of(0).unwrap(), read, "a run that stands is read at once");
}
