//! The phases of running a ribbon command.

use serde_json::{Value, json};

use super::names_the_shape_clicked;
use crate::app::DiacraftApp;
use crate::edit::autoconnect::Side;
use crate::ribbon::spec::{Ctl, Kind, Press};

impl DiacraftApp {
    /// Runs a command that asks for a file or about changes not saved, as the File view does. → whether `command` is one.
    fn file_command(&mut self, ctx: &egui::Context, command: &str) -> bool {
        match command {
            "file.new" => self.ask_then(ctx, crate::files::save::Then::New),
            "file.save" => self.save(ctx),
            "file.save_as" => self.save_as(ctx),
            "file.print" => self.open_print_view(),
            "window.openView" if self.browser_files() => self.pick_and_open(ctx),
            "window.closeDrawing" => self.close_front_drawing(ctx),
            _ => return false,
        }
        true
    }
}

/// The open text's Paste and the text strip's own buttons, which act on the text box.
pub(super) fn text_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl) -> bool {
    // The open text's Paste goes into the box, and the text strip's own buttons do what they do (`edit/typing/text_menu.rs`, `mini_toolbar/text.rs`).
    app.text_menu_run(ctx, ctl) || app.mini_order_run(ctx, ctl)
}

/// Commands that ask the person first: for a file, or what becomes of changes that are not saved.
pub(super) fn asking_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // Add and Remove of the two menus of the Quick Access Toolbar are about what was right-clicked and carry no parameters of their own.
    if command == "window.quickAccess" && ctl.args.is_empty() {
        app.quick_access_from_menu();
        return true;
    }
    // Save, New, Save As, Print, Open and Close Drawing ask as the File view and the search do, so a button of the Quick Access Toolbar does too.
    if app.file_command(ctx, command) {
        return true;
    }
    // A command that needs a file (`file.export` takes a path) asks for one with the native dialog first, as the File view does.
    if command == "orgchart.import" {
        app.open_employee_import();
        return true;
    }
    if command == "file.export" {
        app.export_dialog(ctx);
        return true;
    }
    // Close Window closes the drawing with its last window, where the command alone refuses (`state/drawings/close.rs`).
    if command == "window.closeView" {
        app.close_front_window(ctx);
        return true;
    }
    false
}

/// The verdict of Save, which has nowhere to save to in some windows.
fn save_verdict(app: &DiacraftApp, ctl: &Ctl) -> Option<Result<(), String>> {
    (ctl.command == Some("file.save") && !app.can_save()).then(|| Err("there is nothing to save to".to_owned()))
}

/// Why the simulation view refuses the control: its command would change the drawing. `None` when the view is off or lets the command run.
pub(super) fn locked_verdict(app: &DiacraftApp, ctl: &Ctl) -> Option<Result<(), String>> {
    ctl.command.and_then(|command| app.refused(command)).map(Err)
}

/// The verdict of Close Window, else that of a control of the Subprocess group.
pub(super) fn other_verdict(app: &DiacraftApp, ctl: &Ctl) -> Option<Result<(), String>> {
    close_window_verdict(app, ctl)
        .or_else(|| save_verdict(app, ctl))
        .or_else(|| app.subprocess_verdict(ctl))
        .or_else(|| app.simulation_verdict(ctl))
        .or_else(|| app.org_verdict(ctl))
        .or_else(|| app.quick_access_row_verdict(ctl))
        .or_else(|| app.word_tile_verdict(ctl))
        .or_else(|| app.table_pane_verdict(ctl))
}

/// Whether Close Window can be pressed: with a drawing open, also with one window, which its command alone refuses.
fn close_window_verdict(app: &DiacraftApp, ctl: &Ctl) -> Option<Result<(), String>> {
    (ctl.command == Some("window.closeView")).then(|| app.close_drawing_verdict())
}

/// Paste in the context menu, which goes where the right click was.
pub(super) fn context_paste_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // Paste in the context menu goes where the right click was; from the ribbon and the keys the copies land a step from the originals.
    if matches!(ctl.id, "CanvasPaste" | "ConnectorPaste" | "CanvasPasteSpecial")
        && let Some((x, y)) = app.ui.edit.context_at()
    {
        app.run_ribbon_params(ctx, command, &json!({"x": x, "y": y}));
        return true;
    }
    false
}

/// The ShapeSheet and shape-clicked commands whose parameters come from the box, the click or the shape's row.
pub(super) fn shape_context_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // The Subprocess buttons work on the shapes selected, and Browse to Other Document asks for a file (`features/subprocess.rs`).
    if app.subprocess_press(ctl) {
        return true;
    }
    // A box of the ShapeSheet window's View group sends the other way from how it is; the right-click row opens the sheet of the shape under the click, or the page's.
    if command == "window.sheetView" {
        let params = app.sheet_view_press(ctl.args);
        app.run_ribbon_params(ctx, command, &params);
        return true;
    }
    // Edit Text in the shape's or a connector's menu opens the text of the shape right-clicked, and Show Linked Row goes to that shape's row.
    if names_the_shape_clicked(ctl) {
        // A row of Auto Connect does what Alt with its arrow key does, for the shape right-clicked.
        if command == "connector.autoconnect" {
            let args = serde_json::from_str::<Value>(ctl.args).unwrap_or_default();
            let side = args.get("direction").and_then(Value::as_str).and_then(Side::of_word);
            if let (Some(page), Some(from), Some(side)) = (app.current_page(), app.ui.edit.context_hit(), side) {
                app.auto_make(page, from, side, None);
            }
            return true;
        }
        let params = app.ui.edit.context_hit().map_or_else(|| json!({}), |id| json!({ "id": id }));
        app.run_ribbon_params(ctx, command, &params);
        return true;
    }
    // Resources... opens the card of every activity selected, not the card of the list, which the tile opens.
    if ctl.id == "CanvasResources" {
        if let Some((page, ids)) = app.selected_activities() {
            app.run_ribbon_params(ctx, command, &json!({"ids": ids, "page": page}));
        }
        return true;
    }
    // Add Simulation Rows takes the shapes selected, which `simulation.rows_add` passes over where they take no row.
    if command == "simulation.rows_add" {
        if let Some((page, ids)) = app.shapes_for_simulation_rows() {
            app.run_ribbon_params(ctx, command, &json!({"ids": ids, "page": page}));
        }
        return true;
    }
    // Remove Data Graphic takes the shapes selected on the page on view, as the Data tab's gallery tile does.
    if command == "data_graphic.remove" {
        if let Some((page, ids)) = app.selection_here() {
            let ids: Vec<u32> = ids.into_iter().take(diacraft_engine::draw::data_graphic::MAX_HOSTS).collect();
            app.run_ribbon_params(ctx, command, &json!({"ids": ids, "page": page}));
        }
        return true;
    }
    if ctl.id == "CanvasShowShapeSheet" {
        let params = match app.ui.edit.context_hit() {
            Some(id) => json!({"of": "shape", "id": id}),
            None => json!({"of": "page"}),
        };
        app.run_ribbon_params(ctx, command, &params);
        return true;
    }
    false
}

/// Refresh All, whose data files are read while the window goes on (`features/data/refresh.rs`): the command itself answers with what it read.
pub(super) fn refresh_command(app: &mut DiacraftApp, command: &str) -> bool {
    if command == "window.refreshAll" {
        app.press_refresh_all();
        return true;
    }
    false
}

/// Delete, which acts on the selection.
pub(super) fn delete_command(app: &mut DiacraftApp, command: &str) -> bool {
    // Delete acts on the selection and takes the connectors glued to it along (`edit/keyboard/keys.rs`).
    if command == "shape.delete" {
        app.delete_selection();
        return true;
    }
    false
}

/// The page commands: Auto Size's toggle and the Insert tab's Pages group.
pub(super) fn page_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // Auto Size is a toggle of the page on view: the control sends the state it is not in.
    if ctl.press == Press::AutoSize {
        let on = !app.auto_size_on();
        app.run_ribbon_params(ctx, command, &json!({"on": on}));
        return true;
    }
    // The Insert tab's Pages group works on the page on view (`page_tabs.rs`), New Page's own part as its Blank Page does; Background Page... opens Page Setup with the parameters it carries.
    if matches!(ctl.id, "BlankPageInsertMenu" | "BlankPageInsert" | "DuplicateThisPage" | "InsertPage") {
        app.run_pages_control(ctx, ctl.id);
        return true;
    }
    false
}

/// The theme and Design tab commands.
pub(super) fn design_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // The Hand-Drawn button is a toggle of the drawing: it sends the state the drawing is not in. The two rows of its menu carry theirs.
    if ctl.press == Press::Sketch {
        let params = app.sketch_toggle_params();
        app.run_ribbon_params(ctx, command, &params);
        return true;
    }
    // Apply Theme to New Shapes is the person's setting: the box sends the state it is not in.
    if command == "theme.apply_to_new_shapes" {
        let on = !app.session.apply_theme_to_new_shapes();
        app.run_ribbon_params(ctx, command, &json!({"on": on}));
        return true;
    }
    // The Design tab's connector and theme commands name the page on view, and a style the connectors selected (`ribbon/design.rs`).
    if matches!(command, "connector.style" | "connector.line_jumps" | "connector.reroute" | "connector.reset" | "theme.apply" | "theme.embellishment")
    {
        match app.design_params(ctl) {
            Ok(params) => app.run_ribbon_params(ctx, command, &params),
            Err(why) => app.set_notice(&why),
        }
        return true;
    }
    false
}

/// A Snap & Glue option's check box, which sends the option the other way from how the document has it.
pub(super) fn snap_command(app: &mut DiacraftApp, ctx: &egui::Context, ctl: &Ctl, command: &str) -> bool {
    // So is a check box of a Snap & Glue option (Dynamic Grid): it sends `snap.set` with the option the other way from how the document has it.
    if ctl.kind == Kind::Check && command == "snap.set" {
        match app.snap_box_toggle(ctl.args) {
            Some(params) => app.run_ribbon_params(ctx, command, &params),
            None => app.set_notice(&format!("internal error: `{}` names no Snap & Glue option; please report this bug", ctl.id)),
        }
        return true;
    }
    false
}
