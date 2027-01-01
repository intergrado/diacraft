//! The index of a drawing kept through generated edits, held to the walk of the whole page: the property of `tests.rs` over generated drawings and
//! edits, its cases shared among parts that run beside each other.

use diacraft_testkit_base::parts::Part;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::{generate, run};

/// The index of a drawing, kept through generated edits, is the walk of the page each edit made before it: the graph, the cells an edit reaches and the
/// document after the commit (see the documentation of `tests.rs`). The parts together make 1,000 cases.
fn the_index_kept_through_edits_is_the_walk_of_the_whole_page(share: Part) {
    let cases = u32::try_from(share.of(0..1_000).count()).unwrap();
    proptest!(ProptestConfig { cases, max_shrink_iters: 0, failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() },
    |(seed in any::<u64>(), shapes in 2u32..28, steps in 1usize..14)| {
        if let Err(why) = run(seed, shapes, steps, generate) {
            prop_assert!(false, "seed {seed}, {shapes} shapes, {steps} steps: {why}");
        }
    });
}
diacraft_testkit_base::in_parts!(the_index_kept_through_edits_is_the_walk_of_the_whole_page: part_1, part_2, part_3, part_4);
