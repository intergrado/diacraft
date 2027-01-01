//! What holds of the sizes of the tracks whatever a file states: none is below its least, a table never shrinks under its frame but where nothing in it can grow, and columns under one span share all of what they get.

use proptest::prelude::*;

use super::super::{CellWidth, columns, lay};

/// A size in hundredths of a millimetre: nothing, one, that of a table on a page, or one past every page.
fn size() -> impl Strategy<Value = i64> {
    prop_oneof![1 => Just(0i64), 1 => Just(1), 4 => 0..4000i64, 1 => 0..3_000_000i64]
}

/// The stated and the least size of each track.
fn tracks() -> impl Strategy<Value = Vec<(i64, i64)>> {
    proptest::collection::vec((size(), prop_oneof![Just(0i64), size()]), 1..10)
}

fn sum(sizes: &[i64]) -> i64 {
    sizes.iter().sum()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn no_track_is_laid_below_its_least_size_and_no_table_past_what_it_needs(tracks in tracks(), frame in prop_oneof![size(), 0..30_000i64]) {
        let (stated, least): (Vec<_>, Vec<_>) = tracks.into_iter().unzip();
        let laid = lay(&stated, &least, Some(frame));
        prop_assert_eq!(laid.len(), stated.len());
        prop_assert!(laid.iter().zip(&least).all(|(laid, least)| laid >= least), "{:?}", laid);
        // Cutting towards 0 takes less than one from each track that shrinks, and the last takes the rest.
        let most = frame.max(sum(&least)) + i64::try_from(laid.len()).unwrap();
        prop_assert!(sum(&laid) <= most, "{:?} is wider than {}", laid, most);
        let began = stated.iter().zip(&least).map(|(stated, least)| stated.max(least)).sum::<i64>();
        if began > 0 && began <= frame {
            prop_assert_eq!(sum(&laid), frame);
        }
    }

    #[test]
    fn columns_with_any_spans_fill_the_frame_that_is_wide_enough(
        stated in proptest::collection::vec(1..4000i64, 1..10), spans in proptest::collection::vec((0..10usize, 1..5usize, 0..3000i64), 0..12), more in 0..20_000i64,
    ) {
        let of = stated.len();
        let mut cells: Vec<_> = spans.into_iter().map(|(column, columns, least)| (column % of, columns, least)).collect();
        // Each table has a cell in its first column.
        cells.push((0, 1, 0));
        let cells: Vec<_> = cells.into_iter().map(|(column, columns, least)| CellWidth { column, columns: columns.min(of - column), least }).collect();
        let alone = columns(&stated, &cells, None);
        prop_assert!(alone.iter().zip(&stated).all(|(now, _)| *now >= 0), "{:?}", alone);
        let frame = sum(&alone) + more;
        prop_assert_eq!(sum(&columns(&stated, &cells, Some(frame))), frame);
    }
}
