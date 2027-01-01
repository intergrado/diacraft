//! A run is worked through in portions, held and stopped, and its status line is told a few times a second.

use std::cell::Cell;
use std::time::Duration;

use diacraft_engine::simulation::{Ended, Level};

use super::super::counters::pace::Pace;
use super::super::fixtures::{a_run, process};
use super::super::portion::Portion;
use super::TOLD_FOR;

const NEVER: fn() -> bool = || false;

fn at(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// The events of a pass are those of its portion, whatever is left of the run.
#[test]
fn a_pass_takes_as_many_events_as_its_portion_has() {
    let mut run = a_run(&process(50), Level::Resources);
    for (events, times, reached) in [(1, 1, 1), (3, 1, 4), (2, 5, 14)] {
        run.pass(Portion { events, times }, at(0), NEVER);
        assert_eq!(run.run.progress().events, reached);
    }
    assert!(run.goes_on() && !run.has_ended());
}

/// The time is looked at after each part of a portion, so a pass that is late does one part and no more.
#[test]
fn a_pass_whose_time_is_over_ends_after_the_part_it_does() {
    let mut run = a_run(&process(50), Level::Resources);
    let looks = Cell::new(0);
    let is_over = || {
        looks.set(looks.get() + 1);
        looks.get() >= 2
    };
    run.pass(Portion { events: 5, times: 50 }, at(0), is_over);
    assert_eq!((run.run.progress().events, looks.get()), (10, 2));
}

#[test]
fn the_shares_of_the_passes_change_no_result() {
    let s = process(20);
    let results = [(1, 1), (2_000, 1), (7, 3)].map(|(events, times)| {
        let mut run = a_run(&s, Level::Resources);
        for _ in 0..10_000 {
            if run.has_ended() {
                break;
            }
            run.pass(Portion { events, times }, at(0), NEVER);
        }
        run.results.expect("the run ends")
    });
    assert!(results.windows(2).all(|pair| pair[0] == pair[1]));
    assert_eq!(results[0].ended, Some(Ended::Done));
}

#[test]
fn the_numbers_are_told_again_after_a_quarter_of_a_second() {
    let mut run = a_run(&process(50), Level::Resources);
    let portion = Portion { events: 5, times: 1 };
    run.pass(portion, at(0), NEVER);
    run.pass(portion, TOLD_FOR - at(1), NEVER);
    assert_eq!(run.told().events, 0);
    run.pass(portion, TOLD_FOR, NEVER);
    assert_eq!(run.told().events, 15);
    run.pass(portion, TOLD_FOR + at(100), NEVER);
    assert_eq!(run.told().events, 15);
    // A person who holds the run sees where it stands.
    run.hold(true);
    assert_eq!(run.told().events, 20);
}

#[test]
fn a_run_is_held_and_goes_on() {
    let mut run = a_run(&process(50), Level::Resources);
    assert!(run.goes_on() && !run.is_paused());
    run.hold(true);
    assert!(!run.goes_on() && run.is_paused() && !run.has_ended());
    run.hold(false);
    assert!(run.goes_on() && !run.is_paused());
}

#[test]
fn a_run_that_is_stopped_keeps_what_came_of_it() {
    let mut run = a_run(&process(50), Level::Resources);
    run.pass(Portion { events: 30, times: 1 }, at(0), NEVER);
    run.hold(true);
    run.stop();
    assert!(run.has_ended() && !run.is_paused() && !run.goes_on());
    let results = run.results.clone().unwrap();
    assert_eq!((results.ended, run.told().events), (Some(Ended::Stopped), 30));
    run.stop();
    assert_eq!(run.results.unwrap(), results, "another Stop changes nothing");
}

/// Every run of a process comes to the same tables: fast, watched at the slowest and at the fastest pace, and with the pace changed on the way.
#[test]
fn the_pace_of_a_run_changes_no_result() {
    let s = process(20);
    let watched = |at| Pace { watching: true, at, dots: true };
    let slowest = |_: u64| watched(0);
    let fastest = |_: u64| watched(11);
    let fast = |_: u64| Pace::default();
    let changed = |pass: u64| [Pace::default(), watched(0), watched(11), watched(5)][usize::try_from(pass / 7 % 4).unwrap()];
    let paces: [&dyn Fn(u64) -> Pace; 4] = [&fast, &slowest, &fastest, &changed];
    let results = paces.map(|pace| {
        let mut run = a_run(&s, Level::Resources);
        for pass in 0..100_000_u64 {
            if run.has_ended() {
                break;
            }
            run.pace = pace(pass);
            run.pass(Portion { events: 3, times: 2 }, at(pass * 250), NEVER);
        }
        run.results.expect("the run ends")
    });
    assert!(results.windows(2).all(|pair| pair[0] == pair[1]));
    assert_eq!(results[0].ended, Some(Ended::Done));
}

/// Watched, the run does not go far ahead of the pace: a pass at the start does the events of the start and the first after them.
#[test]
fn a_watched_run_waits_for_the_pace() {
    let mut run = a_run(&process(50), Level::Resources);
    run.pace = Pace { watching: true, at: 0, dots: true };
    run.pass(Portion::default(), at(0), NEVER);
    let first = run.run.progress();
    run.pass(Portion::default(), at(0), NEVER);
    assert_eq!(run.run.progress().events, first.events, "no time went by");
    assert!(!run.dots.is_empty(), "the tokens that moved are seen");
    run.pass(Portion::default(), at(1_000), NEVER);
    assert!(run.run.progress().events >= first.events);
}

/// Each step of a watched pass is one event, so a pass takes no more than its portion says.
#[test]
fn a_watched_pass_takes_as_many_events_as_its_portion_has() {
    let mut run = a_run(&process(50), Level::Validation);
    run.pace = Pace { watching: true, at: 11, dots: true };
    run.pass(Portion { events: 4, times: 2 }, at(0), NEVER);
    assert_eq!(run.run.progress().events, 8);
}
