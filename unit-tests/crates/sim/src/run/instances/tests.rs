use super::Instances;
use crate::run::slots::Place;
use crate::run::token::Doing;
use crate::{FlowId, NodeId, ProcessId, Ticks};

/// Begins an instance of the seventh case.
fn begin(live: &mut Instances) -> Place {
    live.begin(ProcessId(0), 7, Ticks::ZERO, None).unwrap()
}

/// The tokens of the instance `scope`, by its links, and the same links read backwards.
fn tokens_in(live: &Instances, scope: Place) -> Vec<Place> {
    let (mut there, mut last) = (Vec::new(), None);
    let mut next = live.scope(scope).unwrap().first;
    while let Some(place) = next {
        assert_eq!(live.token(place).unwrap().before, last);
        there.push(place);
        last = next;
        next = live.token(place).unwrap().after;
    }
    there
}

#[test]
fn an_instance_knows_its_tokens_and_is_complete_with_the_last() {
    let mut live = Instances::default();
    let (one, other) = (begin(&mut live), begin(&mut live));
    let [a, b, c] = [(); 3].map(|()| live.make(one, NodeId(0)).unwrap());
    let alone = live.make(other, NodeId(0)).unwrap();
    assert_eq!((tokens_in(&live, one), tokens_in(&live, other)), (vec![c, b, a], vec![alone]));
    // From the middle, from the end and from the front.
    assert_eq!((live.end(b), tokens_in(&live, one)), (None, vec![c, a]));
    let d = live.make(one, NodeId(0)).unwrap();
    assert_eq!((live.end(a), tokens_in(&live, one)), (None, vec![d, c]));
    assert_eq!((live.end(d), tokens_in(&live, one)), (None, vec![c]));
    assert_eq!(live.end(c).map(|scope| (scope.case, scope.first)), Some((7, None)));
    assert!(live.scope(one).is_none() && live.end(c).is_none());
    assert_eq!((tokens_in(&live, other), live.tokens().count()), (vec![alone], 1));
}

/// Also when it comes back to the same element.
#[test]
fn a_token_that_goes_on_or_ends_leaves_its_visit() {
    let mut live = Instances::default();
    let scope = begin(&mut live);
    let token = live.make(scope, NodeId(3)).unwrap();
    let first = live.visit(token).unwrap();
    assert!(live.is_on(first));
    let second = live.send(token, NodeId(3), Some(FlowId(1))).unwrap();
    assert!(live.is_on(second) && !live.is_on(first));
    assert_eq!(live.token(token).unwrap().doing, Doing::Comes(Some(FlowId(1))));
    live.end(token);
    assert!(!live.is_on(second));
}

/// The numbers go on when a place is used again.
#[test]
fn instances_have_numbers_in_the_order_in_which_they_began() {
    let mut live = Instances::default();
    let first = begin(&mut live);
    let token = live.make(first, NodeId(0)).unwrap();
    assert_eq!(live.end(token).map(|scope| scope.number.get()), Some(1));
    let second = begin(&mut live);
    let third = begin(&mut live);
    assert_eq!((second, live.scope(second).unwrap().number.get(), live.scope(third).unwrap().number.get()), (first, 2, 3));
}

/// What a token keeps goes when it leaves its activity and when it ends, and its place is used again.
#[test]
fn what_a_token_keeps_goes_with_it() {
    let mut live = Instances::default();
    let scope = begin(&mut live);
    let [a, b] = [(); 2].map(|()| live.make(scope, NodeId(0)).unwrap());
    live.stay_mut(a).unwrap().asks(Ticks(5));
    assert_eq!((live.stay(a).and_then(|stay| stay.asked()), live.stay(b)), (Some(Ticks(5)), None));
    live.drop_stay(a);
    assert_eq!((live.stay(a), live.token(a).unwrap().stay), (None, None));
    live.stay_mut(b).unwrap().asks(Ticks(6));
    live.end(b);
    assert_eq!(live.stay_mut(a).unwrap().asked(), None);
    assert_eq!(live.stays.each().count(), 1);
}
