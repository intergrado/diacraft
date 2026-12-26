use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::Lists;

#[test]
fn each_key_has_its_items_in_their_order() {
    let pairs = [(2, 'a'), (0, 'b'), (2, 'c'), (3, 'd'), (0, 'e')];
    let lists = Lists::new(4, pairs.iter().copied());
    assert_eq!([lists.of(0), lists.of(1), lists.of(2), lists.of(3)], [&['b', 'e'][..], &[], &['a', 'c'], &['d']]);
    assert_eq!(lists.all(), ['b', 'e', 'a', 'c', 'd']);
    assert_eq!(lists.span(2), (2, 4));
}

#[test]
fn a_key_past_the_last_has_nothing() {
    let lists = Lists::new(1, [(0, 'a'), (1, 'b'), (usize::MAX, 'c')].into_iter());
    assert_eq!((lists.of(0), lists.of(1), lists.of(usize::MAX - 1)), (&['a'][..], &[][..], &[][..]));
    assert_eq!(lists.all(), ['a']);
    let none = Lists::new(0, std::iter::empty::<(usize, char)>());
    assert_eq!((none.of(0), none.all().len()), (&[][..], 0));
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// Whatever the pairs, the lists hold what a list of its own for each key would, and nothing for a key that is not one of them.
    #[test]
    fn the_lists_are_those_that_each_key_would_have_alone(keys in 0_usize..12, pairs in prop::collection::vec((0_usize..16, any::<u8>()), 0..60)) {
        let lists = Lists::new(keys, pairs.iter().copied());
        for key in 0..20 {
            let alone: Vec<u8> = pairs.iter().filter(|(of, _)| *of == key && key < keys).map(|(_, item)| *item).collect();
            prop_assert_eq!(lists.of(key), alone);
        }
    }
}
