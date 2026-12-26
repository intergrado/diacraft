//! The names of undo steps: each one that a command gives has a row in the list of translated words, so that the window can show it in its language.

use std::collections::BTreeSet;

use crate::cmd::command_sweep::{set_up, undoable_samples};
use crate::session_with_history;

/// The English texts of the list's rows of a command's name and of the ribbon.
fn listed() -> BTreeSet<&'static str> {
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/source.tsv"))
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let (context, english) = (columns.next()?, columns.next()?);
            matches!(context, "command" | "ribbon").then_some(english)
        })
        .collect()
}

#[test]
fn every_step_a_command_makes_has_a_name_in_the_list() {
    let listed = listed();
    let mut missing = BTreeSet::new();
    let mut named = 0;
    // (A batch is called what its caller calls it.)
    for (id, params) in undoable_samples().into_iter().filter(|(id, _)| *id != "command.batch") {
        let mut s = session_with_history();
        set_up(&mut s, id);
        let steps = s.history().map_or(0, |history| history.undo_len());
        if s.execute(id, &params).is_err() || s.history().map_or(0, |history| history.undo_len()) <= steps {
            continue;
        }
        if let Some(name) = s.history().and_then(|history| history.next_undo_label()) {
            named += 1;
            if !listed.contains(name) {
                missing.insert(format!("{id}: {name}"));
            }
        }
    }
    assert!(named > 100, "the samples made {named} steps");
    assert!(missing.is_empty(), "no row in the list: {missing:#?}");
}
