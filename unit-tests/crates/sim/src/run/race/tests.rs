use super::{Racer, Races};
use crate::graph::Graph;
use crate::run::plan::Plan;
use crate::test_support::{Draft, minutes};
use crate::{Activity, Gateway, Kind, Level, NodeId, Trigger};

/// `G` leads to an event of ten minutes, to a message event with a sender (twice) and to a receive task with a sender. Gives the three and `G`.
fn three_after() -> (Draft, NodeId, [NodeId; 3]) {
    let mut draft = Draft::new();
    let gateway = draft.node("G", Kind::Gateway(Gateway::Event));
    let kinds = [Kind::Catch(Trigger::Timer), Kind::Catch(Trigger::Message), Kind::Activity(Activity { receives: true, repeats: false })];
    let after = kinds.map(|kind| draft.node("Next", kind));
    let tell = draft.node("Tell", Kind::Throw(Trigger::Message));
    draft.data(after[0]).time = Some(minutes(10.0));
    draft.message(tell, after[1]);
    draft.message(tell, after[2]);
    for at in [1, 0, 1, 2] {
        draft.flow(gateway, after[at]);
    }
    (draft, gateway, after)
}

fn races(draft: &Draft, level: Level) -> Races {
    let graph = Graph::new(&draft.model).unwrap();
    Plan::new(draft.model.clone(), draft.scenario.clone(), graph, level).races
}

/// They stand in the order of the flows, each once.
#[test]
fn events_race_when_each_has_a_sender_or_a_time() {
    let (draft, gateway, after) = three_after();
    for level in [Level::Time, Level::Resources] {
        let races = races(&draft, level);
        let wanted = [(0, after[1], true), (1, after[0], false), (3, after[2], true)];
        assert_eq!(races.after[&gateway], wanted.map(|(flow, node, has_sender)| Racer { flow: crate::FlowId(flow), node, has_sender }));
        assert_eq!((races.before(after[0]), races.before(after[1]), races.before(after[2])), (&[][..], &[gateway][..], &[gateway][..]));
        assert!(races.are_after(gateway) && !races.are_after(after[0]));
    }
    assert_eq!(races(&draft, Level::Validation), Races::default());
}

/// One that can never win keeps the others from a race. The time of a receive task is that of its work, and no time to wait.
#[test]
fn one_event_without_a_sender_and_a_time_makes_it_a_choice() {
    type Change = fn(&mut Draft, [NodeId; 3]);
    let changes: [Change; 3] = [
        |draft, after| draft.data(after[0]).time = None,
        |draft, _| draft.model.messages.truncate(1),
        |draft, after| {
            draft.model.messages.truncate(1);
            draft.data(after[2]).time = Some(minutes(5.0));
        },
    ];
    for change in changes {
        let (mut draft, _, after) = three_after();
        change(&mut draft, after);
        assert_eq!(races(&draft, Level::Time), Races::default());
    }
    // A gateway that leads nowhere has no race either.
    let mut draft = Draft::new();
    draft.node("G", Kind::Gateway(Gateway::Event));
    assert_eq!(races(&draft, Level::Time), Races::default());
}
