//! The flows that leave each element of a process: each counted once, at the element it begins at.
//!
//! **Not proved here:** several flows, for the lists that grow: two took 426 seconds and three ran out of 32 GB. A unit test goes over all begins of four and holds their order.

use super::by_begin;

/// A flow that begins at any element, at none, or at one that is not there: it stands once, in the list of its element and in no other, and one without an element is in none.
#[kani::proof]
#[kani::unwind(4)]
fn a_flow_is_counted_once_at_the_element_it_begins_at() {
    let begin: Option<usize> = kani::any();
    let leaving = by_begin(2, std::iter::once(begin));
    assert!(leaving.len() == 2);
    for element in 0..2 {
        let is_its = begin == Some(element);
        assert!(leaving[element].len() == usize::from(is_its));
        assert!(!is_its || leaving[element][0] == 0);
    }
    kani::cover!(leaving[1].len() == 1, "the second element");
    kani::cover!(begin == Some(usize::MAX), "an element that is not there");
    kani::cover!(begin.is_none(), "a loose end");
}
