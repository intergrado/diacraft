use super::Part;

const NAMES: [&str; 3] = ["part_1", "part_2", "part_3"];

#[test]
fn a_part_takes_every_third_case_from_its_place() {
    let second = Part::named("part_2", &NAMES);
    assert_eq!(second.of(0..10).collect::<Vec<_>>(), [1, 4, 7]);
    assert!(second.takes(1) && second.takes(4) && !second.takes(2) && !second.takes(3));
}

#[test]
fn the_parts_together_hold_each_case_once() {
    let mut held: Vec<usize> = NAMES.iter().flat_map(|name| Part::named(name, &NAMES).of(0..100)).collect();
    held.sort_unstable();
    assert_eq!(held, (0..100).collect::<Vec<_>>());
    Part::assert_cover(&NAMES);
}

#[test]
#[should_panic(expected = "is not one of the parts")]
fn a_part_that_is_not_listed_is_refused() {
    let _ = Part::named("part_4", &NAMES);
}
