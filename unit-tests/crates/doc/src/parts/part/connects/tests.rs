use super::*;

/// A record from the shape `from`, worked out from a formula or not.
fn connect(from: u32, derived: bool) -> Connect {
    Connect { from_sheet: from, derived, ..Connect::default() }
}

fn order(connects: &Connects) -> Vec<u32> {
    connects.iter().map(|connect| connect.from_sheet).collect()
}

/// An event is glued by its pin, and then a flow is drawn: an open of the saved page has the flow's records first.
#[test]
fn the_derived_records_stand_after_the_others_in_whatever_order_they_come() {
    let mixed = Connects::from_vec(vec![connect(1, true), connect(2, false), connect(3, true), connect(4, false)]);
    assert_eq!(order(&mixed), [2, 4, 1, 3]);
    let mut pushed = Connects::new();
    for (from, derived) in [(1, true), (2, false), (3, true), (4, false)] {
        pushed.push(connect(from, derived));
    }
    assert_eq!(pushed, mixed);
    assert_eq!(order(&mixed.written()), [2, 4]);
}

#[test]
fn records_with_none_derived_keep_their_order() {
    let mut connects = Connects::from_vec(vec![connect(7, false), connect(3, false)]);
    connects.push(connect(5, false));
    assert_eq!(order(&connects), [7, 3, 5]);
    let shared = connects.clone();
    assert!(connects.written().shares_with(&shared), "the very list");
}
