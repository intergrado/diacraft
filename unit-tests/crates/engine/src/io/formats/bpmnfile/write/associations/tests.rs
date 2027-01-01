//! What an association of the drawing is in the file, for every pair of ends and every direction.

use diacraft_bpmn::model::{Direction, Position, Trigger};

use super::{Said, Side, goes_along, said};
use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::graph::{Element, ElementKind, OddKinds};

const SIDES: [Side; 5] = [Side::Data, Side::Activity, Side::Catching, Side::Throwing, Side::Other];

/// Data goes into activities and events that throw, and comes out of activities and events that catch, along an association with one arrowhead. Everything else is an association.
#[test]
fn data_goes_in_and_comes_out_where_bpmn_has_it() {
    use Said::{Association, InputOfTarget, OutputOfSource};
    // Each row is a source and each place in it a target, both in the order of `SIDES`.
    let one = [
        [Association, InputOfTarget, Association, InputOfTarget, Association],
        [OutputOfSource, Association, Association, Association, Association],
        [OutputOfSource, Association, Association, Association, Association],
        [Association; 5],
        [Association; 5],
    ];
    for (from, row) in SIDES.into_iter().zip(one) {
        for (to, expected) in SIDES.into_iter().zip(row) {
            assert_eq!(said(from, to, Direction::One), expected, "{from:?} to {to:?}");
            assert_eq!(said(from, to, Direction::None), Association, "{from:?} to {to:?} without an arrowhead");
            assert_eq!(said(from, to, Direction::Both), Association, "{from:?} to {to:?} with two arrowheads");
        }
    }
}

/// Data on a sequence flow stands for two data associations only when the flow's source gives data and its target takes it.
#[test]
fn data_on_a_flow_needs_two_ends_that_take_it() {
    // Each row is the source of the flow and each place in it the target, both in the order of `SIDES`.
    let expected = [[false; 5], [false, true, false, true, false], [false, true, false, true, false], [false; 5], [false; 5]];
    for (source, row) in SIDES.into_iter().zip(expected) {
        for (target, expected) in SIDES.into_iter().zip(row) {
            assert_eq!(goes_along(source, target, Direction::One), expected, "{source:?} to {target:?}");
            assert!(!goes_along(source, target, Direction::None) && !goes_along(source, target, Direction::Both), "{source:?} to {target:?}");
        }
    }
}

fn side_of(kind: ElementKind, is_attached: bool) -> Side {
    let element = Element {
        shape: 1,
        kind,
        name: String::new(),
        pool: None,
        lane: None,
        scope: None,
        attached_to: None,
        subprocess: SubProcessLink::None,
        is_member: false,
        instantiates: false,
        odd_words: false,
        odd_kinds: OddKinds::default(),
    };
    Side::of(&element, is_attached)
}

/// An event is on the side that the file writes it on: a start event and an attached one catch, an intermediate event does when it has a trigger, and any other throws.
#[test]
fn an_event_catches_or_throws_as_the_file_has_it() {
    let event = |position, trigger, is_attached| side_of(ElementKind::Event { position, trigger }, is_attached);
    let cases = [
        (Position::Start, Trigger::None, false, Side::Catching),
        (Position::StartNonInterrupting, Trigger::Message, false, Side::Catching),
        (Position::Intermediate, Trigger::None, false, Side::Throwing),
        (Position::Intermediate, Trigger::None, true, Side::Catching),
        (Position::Intermediate, Trigger::Timer, false, Side::Catching),
        (Position::IntermediateNonInterrupting, Trigger::Signal, true, Side::Catching),
        (Position::IntermediateThrowing, Trigger::Signal, false, Side::Throwing),
        (Position::End, Trigger::Message, false, Side::Throwing),
    ];
    for (position, trigger, is_attached, side) in cases {
        assert_eq!(event(position, trigger, is_attached), side, "{position:?} {trigger:?} attached {is_attached}");
    }
    for (kind, side) in [
        (ElementKind::Data, Side::Data),
        (ElementKind::Store, Side::Data),
        (ElementKind::Message, Side::Other),
        (ElementKind::Annotation, Side::Other),
        (ElementKind::Group, Side::Other),
    ] {
        assert_eq!(side_of(kind, false), side, "{kind:?}");
    }
}
