//! What a run at the limits costs: 1,000,000 tokens alive at once, each waiting at one resource, in a process of their own under an address-space
//! limit. Linux only, as `ulimit -v` and `/proc/self/status` are.

#![cfg(target_os = "linux")]

use std::time::Instant;

use diacraft_sim::limits::MAX_TOKENS;
use diacraft_sim::{Ended, How, Level, Limit, NodeId};
use diacraft_testkit_base::cost;

use crate::models::{Draft, finish};

/// The variable that names what the child does.
const SCENARIO: &str = "SIM_MEMORY_SCENARIO";

/// The child's address-space limit: enough for the run and its vectors as they grow, and no more than twice the bound.
const LIMIT_KIB: u64 = 500_000;

/// The most that the run may hold at its peak, the test binary among it.
const BOUND: u64 = 256_000_000;

/// Start with a million arrivals at once, and a task that the one clerk does.
fn a_million_waiting() -> (Draft, NodeId) {
    let mut draft = Draft::new();
    let start = draft.start("Start", u32::try_from(MAX_TOKENS).unwrap());
    let (task, end) = (draft.task("Task", 1.0), draft.node("End", finish()));
    draft.chain(&[start, task, end]);
    let clerk = draft.resource("Clerk", 1);
    draft.needs(task, How::All, &[(clerk, 1)]);
    (draft, task)
}

#[test]
#[ignore = "the child of a_million_tokens_that_wait_are_held_in_little_memory"]
fn child() {
    if std::env::var(SCENARIO).is_err() {
        return;
    }
    let (draft, task) = a_million_waiting();
    let mut run = draft.begun(Level::Resources).unwrap();
    while run.counts(task).started < MAX_TOKENS {
        assert_eq!(run.step(100_000).ended, None);
    }
    let waiting = run.counts(task).waiting;
    run.stop();
    let results = run.results();
    let made = results.processes[0].created;
    println!("RESULT {} {waiting} {made}", cost::peak_rss_bytes());
}

#[test]
fn a_million_tokens_that_wait_are_held_in_little_memory() {
    let (ok, stdout) = cost::run_child("cost::child", SCENARIO, "waiting", LIMIT_KIB);
    assert!(ok, "the run must end, not abort:\n{stdout}");
    let line = stdout.lines().find_map(|line| line.split_once("RESULT ").map(|(_, rest)| rest)).unwrap_or_else(|| panic!("{stdout}"));
    let figures: Vec<u64> = line.split(' ').map(|word| word.parse().unwrap()).collect();
    eprintln!("MEASURED a million waiting tokens: {} bytes at the peak", figures[0]);
    assert_eq!(&figures[1..], [MAX_TOKENS - 1, MAX_TOKENS]);
    assert!(figures[0] > 0 && figures[0] < BOUND, "{} bytes at the peak", figures[0]);
}

/// A million tokens through ten tasks: each takes 22 events, so the run ends at its limit of events.
#[test]
#[ignore = "a timing for a person to run"]
fn timed_a_million_tokens_through_ten_tasks() {
    let mut draft = Draft::new();
    let start = draft.start("Start", u32::try_from(MAX_TOKENS).unwrap());
    let mut chain = vec![start];
    chain.extend((0..10).map(|_| draft.task("Task", 1.0)));
    chain.push(draft.node("End", finish()));
    draft.chain(&chain);
    let began = Instant::now();
    let results = draft.results(Level::Time);
    eprintln!("MEASURED {} tokens through ten tasks in {:?}, ended {:?}", results.processes[0].created, began.elapsed(), results.ended);
    assert_eq!(results.ended, Some(Ended::Limit(Limit::Events)));
}
