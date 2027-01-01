//! The words of a run: its counts, its time on the clock, and how it ended.

use diacraft_engine::simulation::{Ended, Level, Limit, Progress, Ticks, TimeUnit};

use super::super::fixtures::{a_run, process};
use super::super::portion::Portion;
use super::{end, ended, status, time};
use crate::window::i18n::numbers::grouped;

fn progress(created: u64, completed: u64, ended: Option<Ended>) -> Progress {
    Progress { at: Ticks::ZERO, events: 0, created, completed, share: None, ended }
}

#[test]
fn a_number_has_a_comma_after_each_three_digits() {
    let told = [0, 7, 999, 1_000, 6_000, 25_000, 1_234_567, u64::MAX].map(grouped);
    assert_eq!(told, ["0", "7", "999", "1,000", "6,000", "25,000", "1,234,567", "18,446,744,073,709,551,615"]);
}

/// One decimal, in the scenario's unit or in a shorter one where the time is less than one of that.
#[test]
fn a_time_is_told_in_the_unit_that_suits_it() {
    for (value, given, base, words) in [
        (12.4, TimeUnit::Day, TimeUnit::Day, "12.4 days"),
        (1.0, TimeUnit::Day, TimeUnit::Day, "1 day"),
        (1.5, TimeUnit::Day, TimeUnit::Day, "1.5 days"),
        (1.04, TimeUnit::Day, TimeUnit::Day, "1 day"),
        (0.5, TimeUnit::Day, TimeUnit::Day, "12 hours"),
        (120.0, TimeUnit::Minute, TimeUnit::Minute, "120 minutes"),
        (90.0, TimeUnit::Second, TimeUnit::Minute, "1.5 minutes"),
        (90.0, TimeUnit::Second, TimeUnit::Second, "90 seconds"),
        (0.0, TimeUnit::Hour, TimeUnit::Hour, "0 hours"),
        (1_234.5, TimeUnit::Hour, TimeUnit::Hour, "1,234.5 hours"),
        (3.0, TimeUnit::Year, TimeUnit::Year, "3 years"),
        (1.0, TimeUnit::Millisecond, TimeUnit::Year, "1 millisecond"),
    ] {
        assert_eq!(time(Ticks::of(value, given), base), words);
    }
}

#[test]
fn each_way_a_run_ends_has_its_words() {
    for (how, words) in [
        (Ended::Done, "Simulation finished: 1,000 tokens came in and 998 completed in 12.4 days."),
        (Ended::Duration, "The simulation reached the end of its duration. 1,000 tokens came in and 998 completed in 12.4 days."),
        (Ended::Stopped, "The simulation was stopped. 1,000 tokens came in and 998 completed in 12.4 days."),
        (
            Ended::Limit(Limit::Tokens),
            "The simulation ended after 1,000,000 tokens, the most it makes. 1,000 tokens came in and 998 completed in 12.4 days.",
        ),
        (
            Ended::Limit(Limit::Events),
            "The simulation ended after 20,000,000 steps, the most it takes. 1,000 tokens came in and 998 completed in 12.4 days.",
        ),
        (
            Ended::Limit(Limit::Time),
            "The simulation ended after 100 years, the longest it lasts. 1,000 tokens came in and 998 completed in 12.4 days.",
        ),
    ] {
        assert_eq!(ended(&progress(1_000, 998, Some(how)), Some("12.4 days")).unwrap(), words);
    }
    assert_eq!(ended(&progress(1_000, 998, None), Some("12.4 days")), None);
}

/// At the first level all times are 0, so none is told, and one token takes the form for one.
#[test]
fn a_run_without_a_clock_tells_no_time() {
    let one = ended(&progress(1, 1, Some(Ended::Done)), None).unwrap();
    assert_eq!(one, "Simulation finished: 1 token came in and 1 completed.");
    let stopped = ended(&progress(1, 0, Some(Ended::Stopped)), None).unwrap();
    assert_eq!(stopped, "The simulation was stopped. 1 token came in and 0 completed.");
}

#[test]
fn the_status_line_follows_a_run_from_its_start_to_its_end() {
    assert_eq!(status(None), "Not run yet.");
    let mut run = a_run(&process(2), Level::Resources);
    assert_eq!(status(Some(&run)), "Running · 0 tokens in, 0 completed · 0 minutes on the clock · 0 % done");
    run.pass(Portion { events: 1, times: 1 }, std::time::Duration::ZERO, || false);
    run.hold(true);
    let held = status(Some(&run));
    assert!(held.starts_with("Paused · 1 token in, 0 completed · "), "{held}");
    assert_eq!(end(&run), None);
    run.hold(false);
    run.pass(Portion { events: 1_000, times: 1 }, std::time::Duration::ZERO, || false);
    let words = "Simulation finished: 2 tokens came in and 2 completed in 120 minutes.";
    assert_eq!((status(Some(&run)).as_str(), end(&run).as_deref()), (words, Some(words)));
}

#[test]
fn a_run_of_the_first_level_has_no_clock() {
    let run = a_run(&process(2), Level::Validation);
    let words = status(Some(&run));
    assert!(words.starts_with("Running · 0 tokens in, 0 completed") && !words.contains("clock"), "{words}");
}
