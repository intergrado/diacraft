use std::collections::HashSet;

use super::*;

/// Each member is named once, after the tie that puts its holder in its own.
fn assert_in_order(inside: &[Option<usize>], ties: &[(usize, usize)]) {
    let mut placed: HashSet<usize> = (0..inside.len()).filter(|at| inside[*at].is_none()).collect();
    for (holder, member) in ties {
        assert_eq!(inside[*member], Some(*holder), "{ties:?}");
        assert!(placed.contains(holder), "{holder} is in nothing yet: {ties:?}");
        assert!(placed.insert(*member), "{member} is named twice: {ties:?}");
    }
}

#[test]
fn the_outermost_holder_is_first_whatever_the_order_of_the_page() {
    type Case = (&'static [Option<usize>], &'static [(usize, usize)]);
    let lists: [Case; 4] = [
        (&[], &[]),
        (&[None, None], &[]),
        // The members stand in front of what holds them, and the innermost is the first of the page.
        (&[Some(1), Some(2), Some(3), None], &[(3, 2), (2, 1), (1, 0)]),
        (&[None, Some(0), Some(0), Some(1), Some(1), None], &[(0, 1), (0, 2), (1, 3), (1, 4)]),
    ];
    for (inside, wanted) in lists {
        let ties = outermost_first(inside);
        assert_eq!(ties, wanted);
        assert_in_order(inside, &ties);
    }
}

/// Every list of four shapes, each in one of the four or in none, a circle and a shape in itself too: the ties end, and what a circle holds is in none.
#[test]
fn every_list_of_four_shapes_is_in_order() {
    for code in 0..5_usize.pow(4) {
        let inside: Vec<Option<usize>> = (0..4).map(|at| (code / 5_usize.pow(at) % 5).checked_sub(1)).collect();
        let ties = outermost_first(&inside);
        assert_in_order(&inside, &ties);
        let has_end = |at: usize| std::iter::successors(Some(at), |at| inside[*at]).nth(inside.len()).is_none();
        let wanted = (0..4).filter(|at| inside[*at].is_some() && has_end(*at)).count();
        assert_eq!(ties.len(), wanted, "{inside:?}");
    }
}

/// A place that the list does not have holds nothing, and what names it is in nothing.
#[test]
fn a_holder_that_is_not_there_is_no_holder() {
    let ties = outermost_first(&[Some(7), Some(0), None]);
    assert!(ties.is_empty(), "{ties:?}");
}

/// One sub-process with as many steps as a page may have: a tie for each step.
#[test]
fn as_many_shapes_as_a_page_has_give_one_tie_each() {
    let inside: Vec<Option<usize>> = std::iter::once(None).chain(std::iter::repeat_n(Some(0), diacraft_bpmn::MAX_NODES - 1)).collect();
    let ties = outermost_first(&inside);
    assert_eq!(ties.len(), diacraft_bpmn::MAX_NODES - 1);
    assert_in_order(&inside, &ties);
}
