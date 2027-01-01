//! No test here asks a desktop: the question is the test's own.

use std::sync::mpsc::channel;

use super::*;

#[test]
fn an_answer_counts_at_once_and_none_in_two_seconds_is_no_wish() {
    let almost = PATIENCE - Duration::from_millis(1);
    for answer in [true, false] {
        assert_eq!(known(Some(answer), Duration::ZERO), Some(answer));
        assert_eq!(known(Some(answer), PATIENCE * 9), Some(answer), "one that came late counts from then on");
    }
    assert_eq!(known(None, almost), None, "it may still come");
    assert_eq!(known(None, PATIENCE), Some(false));
}

#[test]
fn the_question_runs_on_a_thread_of_its_own_and_holds_nobody_back() {
    let (word, gate) = channel::<bool>();
    let (done, ended) = channel::<()>();
    let asked = Asked::with(move || {
        let wish = gate.recv().unwrap_or(false);
        let _ = done.send(());
        wish
    });
    assert_eq!(asked.answer.get(), None, "the window goes on while the desktop thinks");
    word.send(true).unwrap();
    ended.recv().unwrap();
    // The thread sets the answer right after its word; a deadline only stops a test that would hang.
    let begun = Instant::now();
    while asked.answer.get().is_none() && begun.elapsed() < Duration::from_secs(30) {
        std::thread::yield_now();
    }
    assert_eq!(asked.wish(), Some(true));
}
