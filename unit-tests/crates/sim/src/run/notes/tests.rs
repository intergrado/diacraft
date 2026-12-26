use super::{Seen, notes, tokens};
use crate::run::queue::Queue;
use crate::run::token::Doing;
use crate::test_support::{Draft, minutes};
use crate::{Ended, Level, Limit, Note, NoteKind, Place, ProcessId, Run, Span, Ticks, TimeUnit};

fn words(notes: &[Note]) -> Vec<&str> {
    notes.iter().map(|note| note.words.as_str()).collect()
}

/// The words. The resources say who waits, so the tokens are put there by hand.
#[test]
fn tokens_wait_at_an_activity_for_resources_that_never_come_free() {
    let (mut draft, _, check, _) = Draft::sound();
    draft.scenario.nodes[0].arrivals = Some(2);
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    let scopes = [(); 2].map(|()| run.state.live.begin(ProcessId(0), 0, Ticks::ZERO, None).unwrap());
    run.state.queue = Queue::default();
    let mut found = Vec::new();
    for scope in scopes {
        let token = run.state.live.make(scope, check).unwrap();
        run.state.live.token_mut(token).unwrap().doing = Doing::Asks { takes: Ticks::ZERO };
        let mut ended = run.clone();
        assert_eq!(ended.step(1).ended, Some(Ended::Done));
        found.extend(notes(&ended.plan, &ended.state));
    }
    let wanted = ["1 token waits at Check for resources that never come free.", "2 tokens wait at Check for resources that never come free."];
    assert_eq!(words(&found), wanted);
    assert_eq!((found[0].at, found[0].kind), (Place::Node(check), NoteKind::WaitForResources));
}

/// A token that waits at an event, at a receive task or at an event gateway waits for a message, whichever of the two it is.
#[test]
fn tokens_wait_for_a_message_at_an_event_a_receive_task_and_a_gateway() {
    let (draft, _, check, _) = Draft::sound();
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    let scope = run.state.live.begin(ProcessId(0), 0, Ticks::ZERO, None).unwrap();
    run.state.queue = Queue::default();
    for doing in [Doing::Waits, Doing::Receives { takes: Ticks(3) }, Doing::Races(None), Doing::Joins { next: None }] {
        let token = run.state.live.make(scope, check).unwrap();
        run.state.live.token_mut(token).unwrap().doing = doing;
    }
    assert_eq!(run.step(1).ended, Some(Ended::Done));
    let found = notes(&run.plan, &run.state);
    // Those of one element stand in the order of the table.
    assert_eq!(words(&found), ["1 token waits at Check for a branch that never comes.", "3 tokens wait at Check for a message that never comes."]);
    assert_eq!((found[1].at, found[1].kind), (Place::Node(check), NoteKind::WaitForMessage));
}

/// The processes first, then a limit, then the warm-up. A process without a name is told as the process.
#[test]
fn the_notes_have_their_order_and_the_forms_of_one() {
    let (mut draft, _, check, _) = Draft::sound();
    draft.process("");
    draft.data(check).time = Some(minutes(1.0));
    draft.scenario.warm_up = Some(Span { value: 1.0, unit: TimeUnit::Hour });
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    run.state.seen = vec![Seen { begun: 1, complete: 0, at_ends: 2 }, Seen { begun: 1_000, complete: 1, at_ends: 1_001 }];
    assert_eq!(notes(&run.plan, &run.state), []);
    run.state.end.set(Ended::Limit(Limit::Time));
    let found = notes(&run.plan, &run.state);
    let wanted = [
        "1 token started in Orders and 2 reached an end event. A split may lack its join.",
        "1 token was still in the process when the run ended.",
        "1,000 tokens started in the process and 1,001 reached an end event. A split may lack its join.",
        "999 tokens were still in the process when the run ended.",
        "The run ended after 100 years, the longest it lasts.",
        "The run ended before the warm-up was over. It has no figures.",
    ];
    assert_eq!(words(&found), wanted);
    let kinds = [NoteKind::MoreEnds, NoteKind::Inside, NoteKind::MoreEnds, NoteKind::Inside, NoteKind::Limit, NoteKind::BeforeWarmUp];
    assert_eq!(found.iter().map(|note| note.kind).collect::<Vec<_>>(), kinds);
    assert_eq!((found[2].at, found[4].at), (Place::Process(ProcessId(1)), Place::Model));
}

#[test]
fn a_count_has_its_singular() {
    assert_eq!([0, 1, 2].map(tokens), ["0 tokens", "1 token", "2 tokens"]);
}
