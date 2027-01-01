use super::{NotRun, Run};
use crate::test_support::Draft;
use crate::{Counts, Ended, Level, NodeId, Refusal, RefusalKind, ResourceId};

#[test]
fn a_sound_process_gives_a_run_with_results_for_each_of_its_parts() {
    let (draft, start, ..) = Draft::sound();
    let mut run = Run::new(draft.model, draft.scenario, Level::Time).unwrap();
    run.keep_moves(10);
    while run.step(1_000).ended.is_none() {}
    run.stop();
    assert_eq!(run.progress().ended, Some(Ended::Done));
    assert_eq!((run.counts(start), run.in_use(ResourceId(0)), run.moves().len()), (Counts { started: 1, completed: 1, waiting: 0 }, 0, 2));
    let results = run.results();
    assert_eq!((results.level, results.processes.len(), results.nodes.len(), results.flows.len()), (Level::Time, 1, 3, 2));
}

#[test]
fn a_broken_model_gives_no_run() {
    let (mut draft, ..) = Draft::sound();
    draft.model.flows[0].to = NodeId(99);
    let refused = Run::new(draft.model, draft.scenario, Level::Time);
    assert!(matches!(refused, Err(NotRun::Refused(Refusal { kind: RefusalKind::Missing, .. }))), "{refused:?}");
}
