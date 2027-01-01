use super::Cases;
use crate::NodeId;

/// A message never leaves its case.
#[test]
fn a_message_is_kept_for_its_case_and_its_element() {
    let mut cases = Cases::default();
    let (one, other) = (cases.begin(), cases.begin());
    cases.keep(one, NodeId(3));
    cases.keep(one, NodeId(3));
    assert!(!cases.take(other, NodeId(3)) && !cases.take(one, NodeId(4)));
    assert_eq!([(); 3].map(|()| cases.take(one, NodeId(3))), [true, true, false]);
    assert!(cases.kept.is_empty());
}

/// It is over when its last instance is, and none of its messages is under way.
#[test]
fn what_is_kept_goes_with_the_case() {
    let mut cases = Cases::default();
    let (one, other) = (cases.begin(), cases.begin());
    for case in [one, other, one] {
        cases.hold(case);
        cases.keep(case, NodeId(1));
        cases.keep(case, NodeId(2));
    }
    cases.let_go(one);
    assert_eq!((cases.over(), cases.kept.len()), (0, 4));
    cases.let_go(one);
    assert_eq!((cases.over(), cases.kept.len()), (1, 2));
    assert!(!cases.take(one, NodeId(1)) && cases.take(other, NodeId(1)));
}
