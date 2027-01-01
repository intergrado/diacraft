//! Every command of the engine that changes something has one row of the kind table, and the table names no other command.

use std::collections::HashSet;

use diacraft_engine::command_specs;

use super::{BATCH, COPIED, FROM_PANE, MADE, NEVER, SELECTION, TYPED};

fn rows() -> Vec<&'static str> {
    [MADE, COPIED, TYPED, SELECTION, FROM_PANE, BATCH, NEVER].concat()
}

#[test]
fn every_command_that_can_make_an_undo_step_has_one_row() {
    let named: HashSet<&str> = rows().into_iter().collect();
    assert_eq!(rows().len(), named.len(), "a command stands twice");
    let missing: Vec<&str> = command_specs().iter().filter(|spec| spec.journal && !named.contains(spec.id)).map(|spec| spec.id).collect();
    assert!(missing.is_empty(), "add a row to the kind table of Repeat for: {missing:?}");
}

#[test]
fn every_row_is_a_command_that_changes_something() {
    let changing: HashSet<&str> = command_specs().iter().filter(|spec| spec.journal).map(|spec| spec.id).collect();
    let stale: Vec<&str> = rows().into_iter().filter(|id| !changing.contains(id)).collect();
    assert!(stale.is_empty(), "rows of no command: {stale:?}");
}
