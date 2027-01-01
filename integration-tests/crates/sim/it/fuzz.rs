//! The fuzz target's law (`crates/sim/fuzz/src/lib.rs`), run on crafted bytes and on bytes made from a seed.

#[path = "../../../../crates/sim/fuzz/src/lib.rs"]
pub mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

/// The bytes of a ring of `tasks` tasks: the shape, the level of times, a step of 2,000, one process, minutes, no duration, no warm-up, the
/// seed, the number of tasks, a time of one minute and three arrivals.
fn ring(tasks: u16) -> Vec<u8> {
    let mut bytes = vec![law::RING, 1, 0xCF, 0x07, 1, 0, 0, 0, 0];
    bytes.extend([0; 8]);
    bytes.extend(tasks.to_le_bytes());
    bytes.extend([2, 3]);
    bytes
}

/// The same for `deep` sub-processes in each other.
fn nest(deep: u8) -> Vec<u8> {
    let mut bytes = vec![law::NESTED, 0, 0xCF, 0x07, 1, 0, 0, 0, 0];
    bytes.extend([0; 8]);
    bytes.extend([deep, 3]);
    bytes
}

#[test]
fn the_law_holds_for_no_bytes_and_for_all_ones() {
    let _ = law::exercise(&[]);
    for count in [1, 3, 64, 4_096] {
        let _ = law::exercise(&vec![0xFF; count]);
    }
}

#[test]
fn the_law_holds_for_a_ring_of_5_000_elements_and_refuses_a_longer_one() {
    let (model, ..) = law::build(&ring(4_999));
    assert_eq!((model.nodes.len(), model.flows.len()), (5_000, 5_000));
    assert_eq!(law::exercise(&ring(4_999)), Some(law::MOST_EVENTS));
    assert_eq!(law::exercise(&ring(5_000)), None);
}

#[test]
fn the_law_holds_for_sub_processes_32_deep_and_refuses_33() {
    let (model, ..) = law::build(&nest(32));
    assert_eq!(model.nodes.iter().filter(|node| node.parent.is_some()).count(), 32);
    assert!(law::exercise(&nest(32)).is_some_and(|events| events > 32));
    assert_eq!(law::exercise(&nest(33)), None);
}

/// Bytes made from a seed give every shape, and many of them run.
#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    let mut ran = 0;
    for seed in 0..3_000_u64 {
        let data = xorshift_bytes(seed, 16 + usize::try_from(seed % 600).unwrap());
        ran += u32::from(law::exercise(&data).is_some_and(|events| events > 0));
    }
    assert!(ran > 100, "{ran} of the inputs ran");
}
