//! The walk for a free relationship id: which ids it takes for one, and where the numbers end.

use std::collections::HashSet;

use super::{IdWalk, least_free_rid};

fn used(ids: &[&str]) -> HashSet<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn a_walk_tells_ids_apart_by_their_case_as_the_reader_does_and_gives_none_twice() {
    let mut walk = IdWalk { used: used(&["RID1", "rId2", "rid3"]), n: 0 };
    assert_eq!([walk.next(), walk.next(), walk.next()].map(Option::unwrap), ["rId1", "rId3", "rId4"]);
}

#[test]
fn a_search_that_is_asked_in_lower_case_passes_over_an_id_of_another_case() {
    let (taken, mut n) = (used(&["rid1", "rid3"]), 0);
    let mut next = || least_free_rid(&mut n, |id| taken.contains(id), |_| {});
    assert_eq!([next(), next()].map(Option::unwrap), ["rId2", "rId4"]);
}

#[test]
fn past_the_last_number_a_walk_gives_no_id() {
    let mut walk = IdWalk { used: used(&["rId4294967294"]), n: u32::MAX - 2 };
    assert_eq!(walk.next().as_deref(), Some("rId4294967295"));
    assert_eq!(walk.next(), None);
}
