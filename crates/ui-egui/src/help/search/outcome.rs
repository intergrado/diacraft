//! What a row of the search box says where the window shows nothing of it: why a greyed row cannot run, why a program may not run a row, and what a
//! row did that left the window as it was.

use diacraft_i18n::{nc_, reason, tc, tl};
use serde_json::Value;

use super::{Row, RowTarget, drops, side_menu};
use crate::app::DiacraftApp;
use crate::help::candidates::{self, What};
use crate::ribbon::controls::reason_of;
use crate::ribbon::spec::{Ctl, Kind};
use crate::window::sentence::capitalised;

/// Why a control without a reason of its own is greyed.
pub(super) const NOT_YET: &str = nc_!("ribbon", "Not available yet");

/// The commands a program cannot run from a row, since they ask a person for a file.
const ASKS_FOR_A_FILE: [&str; 4] = ["file.export", "orgchart.import", "window.insertPicture", "shapes.openStencil"];

/// The commands that can run and find nothing to change: the shape is at the front already, the pointer tool is the tool, one window is open.
const MAY_FIND_NOTHING: [&str; 11] = [
    "arrange.convert_to_group",
    "arrange.moveOffPageBreaks",
    "arrange.order",
    "edit.selectAll",
    "format.text",
    "text.update_fields",
    "theme.apply",
    "tool.pointer",
    "window.arrangeAll",
    "window.autoSpace",
    "window.cascade",
];

/// The drawing and the window as they are before a row runs, with what the status bar says.
pub(super) type Seen = (u64, Value, Option<String>);

/// The window as it stands now.
pub(super) fn seen(app: &DiacraftApp) -> Seen {
    (app.session.revision(), app.window_state(), app.notice().map(str::to_owned))
}

/// Says what the row `name` of `command` did, where nothing on the screen says it: a setting that was turned, or nothing to change.
pub(super) fn say_unseen(app: &mut DiacraftApp, before: &Seen, command: &str, name: &str) {
    // The window said something itself.
    if app.notice().is_some_and(|said| before.2.as_deref() != Some(said)) {
        return;
    }
    let on = match command {
        "theme.apply_to_new_shapes" => Some(app.session.apply_theme_to_new_shapes()),
        "comment.markers" => Some(app.comment_markers_on()),
        _ => None,
    };
    let said = match on {
        Some(true) => tl!("{name} is on."),
        Some(false) => tl!("{name} is off."),
        None if MAY_FIND_NOTHING.contains(&command) && before.0 == app.session.revision() && before.1 == app.window_state() => {
            tl!("{name} found nothing to change.")
        }
        None => return,
    };
    app.set_notice(&said.replace("{name}", name));
}

/// Why a greyed control cannot run, as its tip and the status bar say it to a person.
pub(super) fn greyed_reason(app: &DiacraftApp, ctl: &Ctl) -> String {
    reason_of(app, ctl).map_or_else(|| tc!("ribbon", "Not available yet").to_owned(), |why| capitalised(&reason(&why)))
}

/// The words a program gets for a row that asks a person for a file.
pub(super) fn asks_for_a_file(row: &Row) -> Option<&'static str> {
    let RowTarget::Candidate(index) = row.target else { return None };
    (match candidates::all().get(index)?.what {
        What::Command(id) => ASKS_FOR_A_FILE.contains(&id),
        What::Control { ctl: c, .. } => !drops(c) && !(side_menu(c) && c.kind == Kind::Menu) && ASKS_FOR_A_FILE.contains(&c.command.unwrap_or("")),
    })
    .then_some("That row asks for a file: run its command with a path.")
}
