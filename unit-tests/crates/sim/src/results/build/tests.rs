use crate::book::Book;
use crate::test_support::{Draft, task};
use crate::{Ended, Level, Note, NoteKind, Place, ProcessId, ResourceResult, Spread, Ticks};

#[test]
fn a_level_shows_its_own_figures() {
    let mut draft = Draft::new();
    let work = draft.node("A", task());
    draft.data(work).fixed_cost = Some(3.0);
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Resources);
    book.created(ProcessId(0), Ticks::ZERO);
    book.entered(work, Ticks::ZERO);
    book.started(work, Ticks(5), Ticks(5));
    book.left(work, Ticks(15), Ticks(15));
    book.completed(ProcessId(0), Ticks(15), Ticks(15));
    let clerk = ResourceResult { uses: 1, ..ResourceResult::default() };
    let shown = |level| book.results(level, Ticks(15), Some(Ended::Done), vec![clerk.clone()], Vec::new());

    let first = shown(Level::Validation);
    assert_eq!((first.nodes[0].started, first.nodes[0].completed, first.processes[0].completed), (1, 1, 1));
    assert_eq!([first.nodes[0].time, first.nodes[0].wait, first.processes[0].time], [Spread::default(); 3]);
    assert_eq!((first.nodes[0].fixed_cost, first.processes[0].task_total, first.resources.len()), (0.0, 0, 0));

    let second = shown(Level::Time);
    assert_eq!((second.nodes[0].time.count, second.processes[0].time.count, second.processes[0].task_total), (1, 1, 15));
    assert_eq!((second.nodes[0].wait, second.nodes[0].fixed_cost, second.resources.len()), (Spread::default(), 0.0, 0));

    let third = shown(Level::Resources);
    assert_eq!((third.nodes[0].wait.count, third.nodes[0].wait.most, third.nodes[0].fixed_cost), (1, Ticks(5), 3.0));
    assert_eq!(third.resources, [clerk]);
}

#[test]
fn what_the_run_and_the_caller_say_stands_in_the_results() {
    let mut draft = Draft::new();
    draft.node("A", task());
    let mut book = Book::new(&draft.model, &draft.scenario, Level::Time);
    book.created(ProcessId(0), Ticks::ZERO);
    book.entered(crate::NodeId(0), Ticks::ZERO);
    book.started(crate::NodeId(0), Ticks::ZERO, Ticks::ZERO);
    book.left(crate::NodeId(0), Ticks(9), Ticks(9));
    let note = Note { at: Place::Model, kind: NoteKind::Limit, words: "The run ended.".to_owned() };
    let results = book.results(Level::Time, Ticks(9), Some(Ended::Duration), Vec::new(), vec![note.clone()]);
    assert_eq!((results.level, results.at, results.ended, results.notes), (Level::Time, Ticks(9), Some(Ended::Duration), vec![note]));
    assert_eq!((results.nodes.len(), results.processes.len(), results.processes[0].task_total), (1, 1, 9));
}
