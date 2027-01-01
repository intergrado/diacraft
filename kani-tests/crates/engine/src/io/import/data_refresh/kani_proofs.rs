//! Kani harnesses of when a data set is due for a refresh by the clock ([`is_due`], for every interval, last time and time now) and of whose yes to a file is noted ([`takes`]).
//!
//! **Not proved here** (out of Kani's reach, or holding by reading): [`match_rows`] through `by_place` and `by_key`, which keep their rows in a `HashSet` and a `HashMap`
//! of `VecDeque`s. By reading, a new row id comes from `checked_add` (refused, never wrapped), and the kept, added and removed counts add up because each new row is either
//! kept or added, once.

use super::{MAX_TRUSTED_FILES, is_due, takes};

/// [`is_due`] for **every** interval, last time and time now: it never overflows or panics; 0 minutes is never due; a set never read is due at once; otherwise it is due
/// exactly when at least the interval has passed, the time passed taken as an exact number (so a clock set back is never due, and no difference is cut short); and a set
/// due at one time is due at every later time.
#[kani::proof]
fn a_set_is_due_exactly_when_its_minutes_have_passed_since_its_last_read() {
    let minutes: u32 = kani::any();
    let last: Option<i64> = kani::any();
    let now: i64 = kani::any();
    let due = is_due(minutes, last, now);
    // The interval in seconds, exactly: a u32 of minutes times 60 is below 2^38.
    let interval = i128::from(minutes) * 60;
    if minutes == 0 {
        assert!(!due);
    } else if let Some(at) = last {
        let passed = i128::from(now) - i128::from(at);
        assert_eq!(due, passed >= interval);
    } else {
        assert!(due);
    }
    let later: i64 = kani::any();
    kani::assume(later >= now);
    if due {
        assert!(is_due(minutes, last, later));
    }
    kani::cover!(due & last.is_some(), "due after its interval");
    kani::cover!(!due & (minutes > 0) & last.is_some(), "not due yet");
    kani::cover!(last.is_some_and(|at| now < at) & (minutes > 0), "a clock set back");
    kani::cover!(last.is_some_and(|at| now.checked_sub(at).is_none()) & due, "a difference past i64 that is due");
    kani::cover!((minutes == u32::MAX) & due & last.is_some(), "the longest interval, passed");
}

/// [`takes`], for any three yeses to one file, one after another, each the person's or a program's, among any number of files: once the yes is the person's it stays so, whoever says
/// yes after; the person's takes the place of a program's; and the list never passes its limit, which keeps out a file with no yes and none that has one.
#[kani::proof]
#[kani::unwind(4)]
fn the_persons_yes_is_never_replaced_and_the_list_never_passes_its_limit() {
    let mut known: Option<bool> = kani::any();
    let mut files: usize = kani::any();
    kani::assume(files <= MAX_TRUSTED_FILES); // the list begins empty, and the assertion below holds it there
    kani::assume(known.is_none() || files > 0); // a file with a yes is one of the list
    let mut kept_out = false;
    for of_the_person in [kani::any::<bool>(), kani::any(), kani::any()] {
        let was = known;
        if takes(known, files) {
            files += usize::from(known.is_none());
            known = Some(of_the_person);
        }
        assert!(files <= MAX_TRUSTED_FILES);
        assert!(was != Some(true) || known == Some(true));
        assert!(!(was.is_some() && of_the_person) || known == Some(true));
        assert!(known.is_some() || files == MAX_TRUSTED_FILES);
        kept_out |= known.is_none();
    }
    kani::cover!(kept_out, "a full list");
    kani::cover!((files == MAX_TRUSTED_FILES) & (known == Some(true)), "the person's yes in a full list");
}
