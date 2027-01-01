//! The lists of the lock name commands that exist, each once, and say of the others that they change nothing.

use std::collections::HashSet;

use diacraft_engine::find_command;

use super::{CHANGING, CHANGING_AREAS, LET_THROUGH, TOOLS_THAT_POINT, changes_the_drawing};
use crate::commands::{find_ui_command, ui_commands};

#[test]
fn what_is_let_through_is_a_journaled_command_of_the_engine() {
    for id in LET_THROUGH {
        assert!(find_command(id).is_some_and(|spec| spec.journal), "{id}");
        assert!(!changes_the_drawing(id), "{id}");
    }
}

#[test]
fn what_changes_the_drawing_is_a_command_of_the_window() {
    for id in CHANGING.iter().chain(TOOLS_THAT_POINT) {
        assert!(find_ui_command(id).is_some(), "{id}");
        assert!(find_command(id).is_none(), "{id} is the engine's, which says by itself whether it changes the drawing");
    }
    for area in CHANGING_AREAS {
        assert!(ui_commands().any(|command| command.id.starts_with(area)), "{area}");
        assert!(!CHANGING.iter().any(|id| id.starts_with(area)), "{area} is named twice");
    }
}

#[test]
fn repeat_waits_in_the_view_and_while_a_save_is_under_way_as_an_edit_does() {
    assert!(changes_the_drawing("edit.repeat"));
}

#[test]
fn no_command_stands_twice_in_a_list() {
    for list in [LET_THROUGH, CHANGING, TOOLS_THAT_POINT] {
        assert_eq!(list.iter().collect::<HashSet<_>>().len(), list.len());
    }
}

#[test]
fn a_tool_that_draws_waits_and_one_that_points_does_not() {
    let waiting: Vec<&str> = ui_commands().map(|command| command.id).filter(|id| id.starts_with("tool.") && !changes_the_drawing(id)).collect();
    assert_eq!(waiting.iter().collect::<HashSet<_>>(), TOOLS_THAT_POINT.iter().collect::<HashSet<_>>());
}

/// What is no command at all is not refused by the view: the call says by itself that there is none.
#[test]
fn the_commands_of_the_simulation_and_what_only_looks_run() {
    for id in [
        "simulation.set",
        "simulation.scenario_add",
        "bpmn.resource_add",
        "edit.undo",
        "document.inspect",
        "window.simulation",
        "view.zoomIn",
        "no.such",
    ] {
        assert!(!changes_the_drawing(id), "{id}");
    }
    for id in ["shape.drop", "shape.delete", "page.add", "command.batch", "clipboard.paste", "format.shape", "window.editText"] {
        assert!(changes_the_drawing(id), "{id}");
    }
}
