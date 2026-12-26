//! The ids of the recovery copies.

use super::{is_id, new_id};

#[test]
fn a_new_id_is_one_and_says_its_time() {
    assert_eq!(new_id(1_790_000_000_123.9, 42), "recovery-1790000000123-42");
    for (now, random) in [(0.0, 0), (-5.0, 7), (f64::NAN, 7), (8.64e15, u64::MAX)] {
        let id = new_id(now, random);
        assert!(is_id(&id), "{id}");
    }
}

#[test]
fn any_other_key_is_none() {
    let long = format!("recovery-{}-1", "9".repeat(80));
    for key in [
        "",
        "recovery",
        "recovery-",
        "recovery--",
        "recovery-1",
        "recovery-1-",
        "recovery--1",
        "recovery-1-2-3",
        "recovery-1.5-2",
        "recovery-1- 2",
        "recovery-1-2 ",
        " recovery-1-2",
        "Recovery-1-2",
        "recovery-1-٣",
        "copy-1-2",
        &long,
    ] {
        assert!(!is_id(key), "{key:?}");
    }
}
