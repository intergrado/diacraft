//! A lock's state read on a thread of its own: what the window gets of an answer in time, a late one and none. No system is asked: the reader is the test's.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// Longer than any test takes: a wait that ends by it is a test that would hang.
const LONG: Duration = Duration::from_secs(60);
/// A wait that ends by itself, for an answer that does not come.
const SHORT: Duration = Duration::from_millis(5);

/// A reader that answers when the test gives it an answer, and says each question.
struct Slow {
    questions: Receiver<()>,
    answers: Sender<Option<bool>>,
}

/// The lock over a [`Slow`] reader, which waits `within`.
fn slow(within: Duration) -> (Apart, Slow) {
    let (question, questions) = channel();
    let (answers, answered) = channel();
    let open = move || {
        Some(move || {
            question.send(()).unwrap();
            answered.recv().unwrap_or(None)
        })
    };
    (Apart::new(within, open).unwrap(), Slow { questions, answers })
}

/// Asks until something is known: the answer that came late is let go by one of the questions.
fn known(lock: &mut Apart) -> Option<bool> {
    (0..10_000).find_map(|_| {
        std::thread::sleep(Duration::from_millis(1));
        lock.is_on()
    })
}

#[test]
fn each_question_gets_the_state_as_it_is_then() {
    let states = [Some(true), Some(false), None, Some(true)];
    let mut left = states.into_iter();
    let mut lock = Apart::new(LONG, move || Some(move || left.next().flatten())).unwrap();
    for state in states {
        assert_eq!(lock.is_on(), state);
    }
}

/// The connection to an X server is made for a person who presses a key that scrolls, and for nobody else.
#[test]
fn the_reader_is_opened_at_the_first_question_and_once() {
    let opened = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&opened);
    let open = move || {
        count.fetch_add(1, Ordering::SeqCst);
        Some(|| Some(true))
    };
    let mut lock = Apart::new(LONG, open).unwrap();
    std::thread::sleep(SHORT);
    assert_eq!(opened.load(Ordering::SeqCst), 0, "nobody asked yet");
    assert_eq!((lock.is_on(), lock.is_on()), (Some(true), Some(true)));
    assert_eq!(opened.load(Ordering::SeqCst), 1);
}

#[test]
fn a_reader_that_cannot_be_had_is_never_known_and_opened_once() {
    let opened = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&opened);
    let open = move || {
        count.fetch_add(1, Ordering::SeqCst);
        None::<fn() -> Option<bool>>
    };
    let mut lock = Apart::new(LONG, open).unwrap();
    for _ in 0..3 {
        assert_eq!(lock.is_on(), None);
    }
    assert_eq!(opened.load(Ordering::SeqCst), 1);
}

/// One press waits for a system that does not answer. The presses after it do not: nothing more is asked while the answer is overdue.
#[test]
fn while_an_answer_is_overdue_nothing_more_is_asked() {
    let (mut lock, reader) = slow(SHORT);
    for _ in 0..5 {
        assert_eq!(lock.is_on(), None);
    }
    reader.questions.recv_timeout(LONG).unwrap();
    // The system answers at last. No press left a question behind for it.
    reader.answers.send(Some(true)).unwrap();
    assert!(reader.questions.recv_timeout(Duration::from_millis(50)).is_err(), "one question for five presses");
}

/// The lock was on when a press asked, and was put off before the answer came: the next press must not go by the old one.
#[test]
fn a_late_answer_is_not_taken_for_the_next_press() {
    let (mut lock, reader) = slow(SHORT);
    assert_eq!(lock.is_on(), None);
    reader.questions.recv_timeout(LONG).unwrap();
    lock.within = LONG;
    // The late answer, and then those of the presses to come.
    for state in [Some(true), Some(false)] {
        reader.answers.send(state).unwrap();
    }
    assert_eq!(known(&mut lock), Some(false));
}
