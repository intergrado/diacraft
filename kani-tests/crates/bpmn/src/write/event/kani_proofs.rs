//! What an event is in the file, for every place of it in the flow.

use super::{Key, Position, Stand, boundary_of, catches, stand};

fn any_position() -> Position {
    match kani::any::<u8>() % 6 {
        0 => Position::Start,
        1 => Position::StartNonInterrupting,
        2 => Position::Intermediate,
        3 => Position::IntermediateNonInterrupting,
        4 => Position::IntermediateThrowing,
        _ => Position::End,
    }
}

/// Any event: it is on the edge of an activity only when it is an intermediate one that names the activity, and the activity is then the one it names.
#[kani::proof]
fn only_an_intermediate_event_is_on_the_edge_of_an_activity() {
    let position = any_position();
    let activity = Key::Shape { page: kani::any(), shape: kani::any() };
    let is_attached: bool = kani::any();
    let got = boundary_of(position, is_attached.then_some(activity));
    let may_be = matches!(position, Position::Intermediate | Position::IntermediateNonInterrupting);
    assert!(got.is_some() == (may_be && is_attached));
    if let Some(named) = got {
        assert!(named == activity);
    }
    kani::cover!(got.is_some(), "on an edge");
    kani::cover!(is_attached && got.is_none(), "beside the activity");
}

/// Any event: data comes out of it just when its element is one that catches.
#[kani::proof]
fn data_comes_out_of_the_events_whose_element_catches() {
    let position = any_position();
    let (is_attached, has_trigger): (bool, bool) = (kani::any(), kani::any());
    let element = stand(position, is_attached.then_some(Key::Definitions), has_trigger);
    let is_catching = matches!(element, Stand::Start | Stand::Catching | Stand::Boundary(_));
    assert!(catches(position, is_attached, has_trigger) == is_catching);
    kani::cover!(is_catching, "an event that catches");
    kani::cover!(!is_catching && has_trigger, "an event that throws");
}
