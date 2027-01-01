//! Kani proofs of the search for a free relationship id ([`first_free`], the loop of `IdWalk::next` and of [`least_free_rid`]): never an id in use, never one number twice, and no wrap at the end of
//! the numbers.
//!
//! Which ids are in use is any answer to each question, so any set.
//!
//! **Not proved here:** the text of an id, which is made with `format!` and has a stand-in, and the set in which `IdWalk` keeps the ids in use, as they are written: unit tests hold both.

use std::cell::Cell;

use super::{first_free, least_free_rid};

/// The most ids that are in use before a free one is met: two put the walk over the last number from either side of it and let it take a step before.
const MOST_USED: u32 = 2;

/// In place of the text of an id.
#[expect(dead_code, reason = "the stub's stand-in for `format!`: only `kani::stub` names it")]
fn no_text(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

/// What a walk that began at `from` and asked for `asked` ids came to: `found` says whether it gave one, and `at` is the number it stands at. It gives an id exactly when a number was left for each
/// id it asked for, and it goes up by one for each, so that no number is given twice and none past the last one is asked for.
fn went_up(from: u32, asked: u32, found: bool, at: u32) {
    assert!(u64::from(at) == u64::from(from) + u64::from(asked));
    if found {
        assert!(asked > 0 && at > from);
    } else {
        assert!(at == u32::MAX);
    }
}

/// [`least_free_rid`] from **every** number, for any ids in use: the id given is the last one that was asked for and was free, `tried` is told of each, and past the last number there is none.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(std::fmt::format, no_text)]
fn the_least_free_id_is_one_that_is_not_in_use_and_the_numbers_do_not_wrap() {
    let from: u32 = kani::any();
    let mut n = from;
    let (asked, last_used, tried) = (Cell::new(0_u32), Cell::new(true), Cell::new(0_usize));
    let has = |_: &str| {
        let used = asked.get() < MOST_USED && kani::any();
        asked.set(asked.get() + 1);
        last_used.set(used);
        used
    };
    let got = least_free_rid(&mut n, has, |more| tried.set(tried.get() + more));
    assert!(got.is_some() != last_used.get());
    assert!(tried.get() == asked.get() as usize);
    went_up(from, asked.get(), got.is_some(), n);
    kani::cover!(got.is_some() & (from == 0) & (n == 3), "two ids in use");
    kani::cover!(got.is_some() & (n == u32::MAX), "the last number");
    kani::cover!(got.is_none() & (asked.get() == 0), "no number is left");
    kani::cover!(got.is_none() & (asked.get() == 2), "the last two numbers are in use");
}

/// [`first_free`], the loop of [`IdWalk::next`] and of [`least_free_rid`], from **every** number and for any ids in use, twice as a walk goes on: it gives an id exactly when it asked for one that is
/// free, the numbers go up by one for each question, so that the second id is never the first, and past the last number there is none.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(std::fmt::format, no_text)]
fn a_walk_gives_no_id_twice_and_none_past_the_last_number() {
    let from: u32 = kani::any();
    let mut n = from;
    let (asked, last_free) = (Cell::new(0_u32), Cell::new(false));
    let is_free = |_: &str| {
        let free = asked.get() >= MOST_USED || kani::any();
        asked.set(asked.get() + 1);
        last_free.set(free);
        free
    };
    let first = first_free(&mut n, is_free);
    assert!(first.is_some() == last_free.get());
    went_up(from, asked.get(), first.is_some(), n);
    let (between, of_the_first) = (n, asked.get());
    last_free.set(false);
    let second = first_free(&mut n, is_free);
    assert!(second.is_some() == last_free.get());
    went_up(between, asked.get() - of_the_first, second.is_some(), n);
    kani::cover!(first.is_some() & second.is_some() & (asked.get() == 4), "two ids in use before two that are free");
    kani::cover!(first.is_some() & second.is_none(), "the last number is given once");
}
