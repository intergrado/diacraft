//! The order in which findings are told: that of their places, whatever order the parts of the check made them in.

use super::{FindingKind, Findings, Place, Weight};
use crate::ids::{FlowId, NodeId, ProcessId, ResourceId};

fn any_place() -> Place {
    let id: u32 = kani::any();
    match kani::any::<u8>() % 5 {
        0 => Place::Model,
        1 => Place::Process(ProcessId(id)),
        2 => Place::Node(NodeId(id)),
        3 => Place::Flow(FlowId(id)),
        _ => Place::Resource(ResourceId(id)),
    }
}

/// Three findings about any places, each known by its weight: all three are there, in the order of their places, and two about one place stand as they were made. So there is one order for them, and
/// three findings about three places have it whichever is made first.
#[kani::proof]
#[kani::unwind(5)]
fn findings_stand_in_the_order_of_their_places_whatever_order_they_came_in() {
    let places = [any_place(), any_place(), any_place()];
    let mut found = Findings::default();
    found.stops(places[0], FindingKind::NoStart, String::new());
    found.missing(places[1], FindingKind::NoStart, String::new());
    found.warns(places[2], FindingKind::NoStart, String::new());
    let told = found.in_order();
    assert!(told.len() == 3);
    let made = |weight| match weight {
        Weight::Stops => 0_usize,
        Weight::Missing => 1,
        Weight::Warns => 2,
    };
    let mut is_told = [false; 3];
    for at in 0..3 {
        let number = made(told[at].weight);
        assert!(!is_told[number] && told[at].at == places[number]);
        is_told[number] = true;
        if at > 0 {
            let before = &told[at - 1];
            assert!(before.at < told[at].at || (before.at == told[at].at && made(before.weight) < number));
        }
    }
    kani::cover!((places[0] > places[1]) & (places[1] > places[2]), "made from the last place to the first");
    kani::cover!((places[0] == places[2]) & (places[1] < places[0]), "two about one place, one about a place before it");
}
