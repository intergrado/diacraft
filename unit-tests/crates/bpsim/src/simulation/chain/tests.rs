use super::*;

#[test]
fn every_scenario_is_asked_once_wherever_a_circle_closes() {
    let parents = [Some(1), Some(2), Some(1), Some(3), None, Some(9)];
    let walk = |from| Chain::new(&parents, from).collect::<Vec<_>>();
    assert_eq!((walk(0), walk(2), walk(3), walk(4)), (vec![0, 1, 2], vec![2, 1], vec![3], vec![4]));
    assert_eq!(walk(5), [5, 9], "a place that is not there ends the walk");
    assert_eq!(walk(64), Vec::<usize>::new());
}

#[test]
fn the_longest_chain_is_walked_to_its_end() {
    let parents: Vec<Option<usize>> = (1..64).map(Some).chain([Some(0)]).collect();
    assert_eq!(Chain::new(&parents, 0).count(), 64);
}
