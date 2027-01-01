//! What a control is now: the row of its menu that its own part runs, and the caption that changes with what the window does.

use diacraft_i18n::n_;

use crate::app::DiacraftApp;
use crate::ribbon::linked_rows;
use crate::ribbon::spec::{Body, Ctl};
use crate::window::icons::{Base, Icon};

/// The Insert tab's Text Box button: a split button whose own part is the row of its menu chosen last, Draw Horizontal Text Box or Vertical Text Box.
pub(super) const TEXT_BOX_SPLIT: &str = "TextBoxInsertMenu";
/// The Process tab's Run button, and what it runs while it reads Pause.
const SIMULATION_RUN: &str = "SimulationRun";
const PAUSE_ARGS: &str = r#"{"action":"pause"}"#;

/// Whether `ctl` is a Drawing Tools button, Home's or Developer's: a split button whose own part is the drawing tool used last in the window (ribbon map
/// R255: choosing Ellipse from the menu changed the own part's caption from Rectangle to Ellipse; "the button face shows the last tool used").
pub(super) fn follows_last_tool(ctl: &Ctl) -> bool {
    matches!(ctl.id, "DrawingToolsMenu" | "DeveloperDrawingTools")
}

/// The row of its menu a split button's own part runs now: the window's drawing tool for a Drawing Tools button ([`DiacraftApp::drawing_tools_tool`]: the one
/// used last, Rectangle in a new window), and the row chosen last for the Text Box button, Draw Horizontal Text Box in a new window. Every other control runs
/// no row of a menu.
fn own_row(app: &DiacraftApp, ctl: &Ctl) -> Option<&'static Ctl> {
    use diacraft_engine::draw::pen::Tool;
    if follows_last_tool(ctl) {
        let tool = app.drawing_tools_tool();
        ctl.items.iter().find(|item| item.command.and_then(|c| c.strip_prefix("tool.")).and_then(Tool::from_name) == Some(tool))
    } else if ctl.id == TEXT_BOX_SPLIT {
        let command = if app.ui.edit.vertical_text_box { "tool.vertical_text" } else { "tool.text" };
        ctl.items.iter().find(|item| item.command == Some(command))
    } else {
        None
    }
}

/// The control as its own part is drawn and pressed now. A Drawing Tools button takes the caption, the icon and the command of the row of its menu for the
/// window's drawing tool, so Home's and Developer's show and run the same tool. The Text Box button takes the icon and the command of the row chosen last, and
/// keeps the table's caption "Text Box" whatever the row, so its face does not change as the choice does. Every other control is itself. The menu keeps the
/// table's name ("Drawing Tools", "Text Box options"), and the fit planner the table's width, so the ribbon does not move as the choice changes.
pub(crate) fn own_part(app: &DiacraftApp, ctl: &Ctl) -> Ctl {
    match own_row(app, ctl) {
        Some(item) if ctl.id == TEXT_BOX_SPLIT => Ctl { icon: item.icon, command: item.command, args: item.args, ..*ctl },
        Some(item) => Ctl {
            label: item.label,
            context: item.context,
            confirmed: item.confirmed,
            icon: item.icon,
            command: item.command,
            args: item.args,
            ..*ctl
        },
        None => *ctl,
    }
}

/// The name the own part is called by assistive technology and in its tip: the row it runs in the window's language, so the Text Box button is Draw Horizontal
/// Text Box in a new window and Vertical Text Box after that row, though its face keeps the table's caption.
pub(super) fn own_part_name(app: &DiacraftApp, ctl: &Ctl) -> &'static str {
    own_row(app, ctl).map_or_else(|| ctl.caption(), |item| item.caption())
}

/// The row of a menu as it reads now. The row that runs `format.paper` reads Remove Paper on a page that shows the paper, and Show Linked Row opens the list of the data sets for a
/// shape linked to rows of several (`linked_rows.rs`); every other row is itself.
pub(super) fn menu_item_now(app: &DiacraftApp, item: &Ctl) -> Ctl {
    match item.command {
        Some("format.paper") => Ctl { label: app.paper_caption(), ..*item },
        Some("window.showLinkedRow") if !linked_rows::read(app).is_empty() => Ctl { body: Body::LinkedRows, ..*item },
        _ => app.quick_access_row_now(item),
    }
}

/// A control of a group as it is drawn and pressed now: the Simulation group's Run is Pause while its run goes on. The fit planner measures Run, so the ribbon does not move.
pub(super) fn shown_now(app: &DiacraftApp, ctl: &Ctl) -> Ctl {
    if ctl.id == SIMULATION_RUN && app.simulation_goes_on() {
        return Ctl { label: n_!("Pause"), icon: Icon::of(Base::Pause), args: PAUSE_ARGS, ..*ctl };
    }
    *ctl
}
