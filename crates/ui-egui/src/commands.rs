//! The window's own commands: the ones that change what the window shows and not the document.
//!
//! The engine's registry holds the commands that change the document. These belong to the window (its zoom, its folded
//! panels, which tab is open, which page it shows), so they live here and are reached the same ways: a ribbon button, the
//! control channel's `engine.execute`, a test. `engine.commands` lists both kinds. Each has an id, a label, a parameter
//! doc and an enabled check, as the engine's have, and a key it does not list is an error. Their rows and functions are in `commands/`, by area.
//!
//! The ribbon enables a control only if the command it names is in one of the two registries ([`known`]) and is enabled
//! now ([`DiacraftApp::command_enabled`]); a test walks the ribbon to hold it to that.

pub mod shortcuts;

mod app_views;
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) mod browser_rows;
mod data;
mod diagrams;
mod format_arrange;
mod held_keys;
mod help;
mod insert;
pub(crate) mod label;
mod page_print;
mod panes;
pub(crate) mod params;
mod patterns;
mod quick_access;
pub(crate) mod refusal;
mod repeat;
mod review;
mod shapes_window;
mod sheet;
mod state;
mod tools;
mod typing_rows;
mod undo_limit;
mod viewing;

pub(crate) use held_keys::shortcut_allowed;
pub(crate) use params::{bad, flag, number, optional_text, optional_whole};

use diacraft_engine::{EngineError, Result, find_command, param_keys, shown};
use params::{optional_wholes, points, signed, text};
use serde_json::{Map, Value};

use crate::app::DiacraftApp;

/// The window commands' enabled checks, one for each area of `commands/`: each answers for its own ids and gives `None` for the rest, and no two answer for one id.
/// An id that none answers for can always run.
const ENABLED_AREAS: &[EnabledCheck] = &[
    DiacraftApp::view_enabled,
    DiacraftApp::data_enabled,
    DiacraftApp::sheet_enabled,
    DiacraftApp::shapes_window_enabled,
    DiacraftApp::panes_enabled,
    DiacraftApp::help_enabled,
    DiacraftApp::format_arrange_enabled,
    DiacraftApp::page_print_enabled,
    DiacraftApp::app_views_enabled,
    DiacraftApp::insert_enabled,
    DiacraftApp::diagrams_enabled,
    DiacraftApp::tools_enabled,
    DiacraftApp::review_enabled,
    DiacraftApp::repeat_enabled,
    DiacraftApp::patterns_enabled,
];

/// The window commands' apply functions, one or more for each area of `commands/`: each runs its own ids and gives `None` for the rest, and no two run one id.
const APPLY_AREAS: &[ApplyCommand] = &[
    DiacraftApp::view_command,
    DiacraftApp::data_command,
    DiacraftApp::data_graphic_command,
    DiacraftApp::sheet_command,
    DiacraftApp::shapes_window_command,
    DiacraftApp::panes_command,
    DiacraftApp::help_area_command,
    DiacraftApp::format_command,
    DiacraftApp::arrange_command,
    DiacraftApp::operations_command,
    DiacraftApp::clipboard_command,
    DiacraftApp::page_print_command,
    DiacraftApp::app_views_command,
    DiacraftApp::preferences_command,
    DiacraftApp::insert_command,
    DiacraftApp::diagrams_command,
    DiacraftApp::tools_command,
    DiacraftApp::review_command,
    DiacraftApp::quick_access_command,
    DiacraftApp::repeat_command,
    DiacraftApp::patterns_command,
];

/// The window's command tables, in the order the window's commands are listed: `engine.commands`, the help search and the help's lists read them in this order. Each area's
/// rows stand in its file of `commands/`; a new table is listed here.
const COMMAND_TABLES: &[&[UiCommand]] = &[
    viewing::ZOOM_ROWS,
    tools::FIND_ROWS,
    viewing::PAGE_WIDTH_ROWS,
    format_arrange::arrange_rows::LAYOUT_ROWS,
    review::REVIEW_ROWS,
    data::IMPORT_ROWS,
    viewing::VIEW_DIALOG_ROWS,
    format_arrange::format_rows::COLORS_ROWS,
    data::DATA_GRAPHIC_ROWS,
    format_arrange::format_rows::THEME_COLORS_ROWS,
    viewing::VIEW_SETTING_ROWS,
    format_arrange::arrange_rows::LAYER_PROPERTIES_ROWS,
    data::SHAPE_DATA_ROWS,
    format_arrange::arrange_rows::ASSIGN_LAYER_ROWS,
    diagrams::CONTAINER_ROWS,
    app_views::RECOVERY_ROWS,
    undo_limit::UNDO_LIMIT_ROWS,
    diagrams::SWIMLANE_ROWS,
    diagrams::BPMN_ROWS,
    diagrams::SIMULATION_ROWS,
    app_views::RIBBON_ROWS,
    quick_access::QUICK_ACCESS_ROWS,
    shapes_window::STENCIL_ROWS,
    panes::PANE_FLOAT_ROWS,
    shapes_window::SHAPES_TIPS_ROWS,
    app_views::TIP_ROWS,
    shapes_window::COLLAPSE_SEARCH_ROWS,
    typing_rows::MINI_TOOLBAR_ROWS,
    help::PROOFING_ROWS,
    app_views::FILE_VIEW_ROWS,
    page_print::PRINT_ROWS,
    app_views::DEVELOPER_ROWS,
    typing_rows::TYPING_ROWS,
    sheet::SHEET_ROWS,
    page_print::PAGE_ROWS,
    tools::POINTER_ROWS,
    panes::PANE_ROWS,
    data::EXTERNAL_DATA_ROWS,
    help::HELP_ROWS,
    panes::FINDING_ROWS,
    insert::EDIT_TEXT_ROWS,
    panes::EXPLORER_ROWS,
    patterns::PATTERN_ROWS,
    tools::AREA_SELECT_ROWS,
    format_arrange::arrange_rows::SHAPE_DESIGN_ROWS,
    tools::SELECT_ROWS,
    insert::INSERT_ROWS,
    tools::DRAWING_TOOL_ROWS,
    format_arrange::arrange_rows::CLOSE_SHAPE_ROWS,
    tools::FREEFORM_ROWS,
    format_arrange::format_rows::ROTATE_TEXT_ROWS,
    page_print::PAGE_SETUP_ROWS,
    format_arrange::format_rows::TEXT_DIALOG_ROWS,
    page_print::PAGE_ORDER_ROWS,
    format_arrange::arrange_rows::COPY_PICTURE_ROWS,
    tools::SELECT_ALL_ROWS,
    format_arrange::format_rows::FORMAT_ROWS,
    format_arrange::arrange_rows::ARRANGE_ROWS,
    format_arrange::arrange_rows::CLIPBOARD_ROWS,
    format_arrange::arrange_rows::GROUP_ROWS,
    format_arrange::operation_rows::OPERATION_ROWS,
    app_views::PROGRAM_ROWS,
    repeat::REPEAT_ROWS,
];

/// The dialogs that may always close.
const CLOSABLE: &[&str] = &[
    "window.templateDetail",
    "window.iconEditor",
    "window.sampleDetail",
    "window.textDialog",
    "window.pageSetup",
    "window.headerFooter",
    "window.reorderPages",
    "window.snapGlue",
    "window.layerProperties",
    "window.customProperties",
    "window.assignLayer",
    "window.defineShapeData",
    "window.addShapeDataSet",
    "window.deleteShapeDataSet",
    "window.deleteDataGraphic",
    "window.renameDataGraphic",
    "window.askShapeData",
    "window.linkData",
    "window.linkRow",
    "window.refreshData",
    "window.configureRefresh",
    "window.selectMatchingRow",
    "window.columnSettings",
    "window.renameDataSet",
    "window.sourceProperties",
    "window.options",
    "window.language",
    "window.customDictionaries",
    "window.autoCorrectOptions",
    "window.zoomDialog",
    "window.shapeReports",
    "window.compareDrawings",
    "window.quickImport",
    "window.dataSelector",
    "window.pasteSpecial",
    "window.rulerGrid",
    "operations.offsetDialog",
    "operations.fitCurveDialog",
    "window.colorsDialog",
    "window.themeColors",
    "window.dataGraphicItem",
    "window.newDataGraphic",
    "window.editDataGraphic",
    "window.relayoutOptions",
    "window.spacingOptions",
    "window.alignShapes",
    "window.distributeShapes",
    "arrange.array_shapes",
    "arrange.move_shapes",
    "window.find",
    "window.hyperlinks",
    "window.screenTip",
    "window.processDocument",
    "window.processProperties",
    "window.resources",
    "window.documentation",
    "window.scenarioSettings",
    "window.field",
    "window.symbols",
    "window.sheetInsertSection",
    "window.sheetEditFormula",
    "window.protection",
    "window.patternProperties",
    "window.deletePattern",
    "window.behavior",
    "window.masterProperties",
    "window.help",
    "window.search",
    "app.about",
    "app.licenses",
];
/// `format.*` send what was typed themselves, because they need the characters selected in the box before it closes (`format.rs`). `arrange.rotate`, `arrange.flip` and `arrange.order`
/// leave it to the engine's command each sends, which leaves the editor open or ends the edit (`edit/typing/kept_open.rs`).
const ENDS_TEXT_EDIT: &[&str] = &[
    "page.select",
    "window.insertPage",
    "edit.select",
    "edit.selectAll",
    "window.editText",
    "edit.selectByType",
    "edit.selectRegion",
    "window.selectByType",
    "window.iconEditor",
    "window.protection",
    "window.patternProperties",
    "window.deletePattern",
    "window.behavior",
    "window.masterProperties",
    "window.themeColors",
    "window.dataGraphicItem",
    "window.newDataGraphic",
    "window.editDataGraphic",
    "window.insertPicture",
    "window.callout",
    "window.calloutFields",
    "window.relayout",
    "window.autoSpace",
    "window.autoAlign",
    "window.autoAlignAndSpace",
    "arrange.moveOffPageBreaks",
    "arrange.avoidPageBreaks",
    "arrange.rotate_diagram",
    "window.followLink",
    "window.presentation",
    "window.backstage",
    "window.customProperties",
    "window.openView",
    "window.pageSetup",
    "window.altText",
    "window.linkData",
    "window.linkRow",
    "window.unlinkFromRow",
    "window.showFinding",
    "window.checkDiagram",
    "window.importRules",
    "window.showIssue",
    "window.processDocument",
    "window.processProperties",
    "window.resources",
    "window.documentation",
    "window.scenarioSettings",
    "window.simulation",
    "window.ignoreIssue",
    "window.showIgnoredIssues",
    "window.reorderPages",
    "window.snapGlue",
    "window.layerProperties",
    "window.assignLayer",
    "window.defineShapeData",
    "window.addShapeDataSet",
    "window.deleteShapeDataSet",
    "window.deleteDataGraphic",
    "window.renameDataGraphic",
    "window.askShapeData",
    "window.columnSettings",
    "window.showLinkedShapes",
    "window.renameDataSet",
    "window.sourceProperties",
    "window.dataGraphicPosition",
    "window.dataGraphicConfigure",
    "window.containerAdd",
    "window.containerDo",
    "window.connectionPointsDo",
    "window.swimlaneDo",
    "window.orgChartDo",
    "window.zoomDialog",
    "window.rulerGrid",
    "window.find",
    "window.quickImport",
    "window.dataSelector",
    "format.rotateText",
    "format.painter",
    "window.tab",
    "arrange.reverseEnds",
    "arrange.align",
    "arrange.distribute",
    "arrange.array_shapes",
    "arrange.move_shapes",
    "arrange.changeShape",
    "arrange.group",
    "arrange.ungroup",
    "arrange.convert_to_group",
    "arrange.add_to_group",
    "arrange.remove_from_group",
    "clipboard.copy",
    "clipboard.copyDrawio",
    "clipboard.copyExcalidraw",
    "clipboard.copyPageExcalidraw",
    "clipboard.copyMermaid",
    "clipboard.copyPageMermaid",
    "clipboard.cut",
    "clipboard.paste",
    "window.pasteSpecial",
    "window.pasteAsHyperlink",
    "clipboard.duplicate",
    "operations.union",
    "operations.combine",
    "operations.fragment",
    "operations.intersect",
    "operations.subtract",
    "operations.join",
    "operations.trim",
    "operations.offset",
    "operations.fitCurve",
    "operations.updateAlignmentBox",
];

/// A command of the window.
pub struct UiCommand {
    pub id: &'static str,
    pub label: &'static str,
    pub menu: &'static [&'static str],
    pub shortcut: Option<&'static str>,
    /// What it takes, in the engine's format (`none`, or `name: description` entries joined by `;`). The browser version holds the short form
    /// (`browser_rows`): the names, without the prose.
    pub params: &'static str,
}

/// One area's enabled check of the window command `id`: `None` for an id of another area.
type EnabledCheck = fn(&DiacraftApp, &str) -> Option<std::result::Result<(), String>>;

/// One area's run of the window command `id` with its parameters: `None` for an id of another area.
type ApplyCommand = fn(&mut DiacraftApp, &str, &Map<String, Value>) -> Result<Option<Value>>;

impl DiacraftApp {
    /// Runs the window command `id` if there is one. `None`: it is not a window command, so the engine has it.
    pub(crate) fn run_window_command(&mut self, id: &str, params: &Value) -> Option<Result<Value>> {
        let spec = find_ui_command(id)?;
        Some(self.run_ui_spec(spec, params))
    }

    fn run_ui_spec(&mut self, spec: &UiCommand, params: &Value) -> Result<Value> {
        let map = match params {
            Value::Null => Map::new(),
            Value::Object(m) => m.clone(),
            _ => return Err(bad(spec.id, "parameters must be a JSON object")),
        };
        let keys = param_keys(spec.params).map_err(|e| EngineError::Internal { cmd: spec.id.to_owned(), msg: e })?;
        if let Some(unknown) = map.keys().find(|k| !keys.contains(&k.as_str())) {
            let known =
                if keys.is_empty() { "the command takes no parameters".to_owned() } else { format!("the command takes: {}", keys.join(", ")) };
            return Err(bad(spec.id, format!("unknown parameter `{}`; {known}", shown(unknown, 64))));
        }
        // A dialog can always be closed.
        let closing = matches!(map.get("close"), Some(Value::Bool(true))) && CLOSABLE.contains(&spec.id);
        let names_own_target = state::names_its_own_target(spec.id, &map);
        // Copy and Cut while a text box is open belong to the box: it copies or cuts the characters selected in it, and refuses in words while it holds a caret.
        let of_the_text_box = matches!(spec.id, "clipboard.copy" | "clipboard.cut") && self.ui.edit.editing_text();
        // The Org Chart tab's family is chosen on a page with no position too: it is asked about as `orgchart.change_family` is, not as the chart's commands are.
        let family = spec.id == "window.orgChartDo" && optional_text(spec.id, &map, "op")? == Some("family");
        if family {
            self.command_enabled("orgchart.change_family").map_err(|reason| EngineError::Disabled { cmd: spec.id.to_owned(), reason })?;
        } else if !closing && !names_own_target && !of_the_text_box {
            self.window_command_enabled(spec.id).map_err(|reason| EngineError::Disabled { cmd: spec.id.to_owned(), reason })?;
        }
        self.apply_window_command(spec.id, &map)
    }

    /// Whether the command `id` belongs to the open text box — Copy and Cut, which copy or cut the characters selected in it, or refuse in words
    /// while it holds a caret — and so leaves the box open.
    pub(crate) fn acts_on_the_box_text(&self, id: &str) -> bool {
        // Ignore, Ignore All and Add to Dictionary change no drawing: the rows of the text's menu run them with the box left open.
        matches!(id, "clipboard.copy" | "clipboard.cut" | "spelling.ignore" | "spelling.ignore_all" | "dictionary.add_word")
            && self.ui.edit.editing_text()
            || id == "format.painter" && self.painter_fits_the_box()
    }

    /// Whether the window command `id` can run now, and if not why.
    pub(crate) fn window_command_enabled(&self, id: &str) -> std::result::Result<(), String> {
        // The simulation view keeps the drawing as it is.
        if let Some(why) = self.refused(id) {
            return Err(why);
        }
        // The shape operations ask the engine, once for each drawing, revision, page and selection (`operations.rs`).
        if let Some(op) = crate::features::operations::op_of_enabled_command(id) {
            return self.shape_op_verdict(op);
        }
        ENABLED_AREAS.iter().find_map(|area| area(self, id)).unwrap_or(Ok(()))
    }

    /// Refuses where there is no drawing.
    fn drawing_verdict(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() { Err("no document open".to_owned()) } else { Ok(()) }
    }

    /// Refuses where there is no drawing, or no shape is selected.
    fn selection_verdict(&self) -> std::result::Result<(), String> {
        self.drawing_verdict()?;
        if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// Whether the command `id`, the window's or the engine's, can run now, and if not why.
    pub fn command_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if let Some(why) = self.refused(id) {
            return Err(why);
        }
        if find_ui_command(id).is_some() {
            return self.window_command_enabled(id);
        }
        // What only the window knows the page and the selection of (`ribbon.rs`).
        if let Some(why) = self.design_refusal(id) {
            return Err(why);
        }
        match find_command(id) {
            // Delete acts on the selection, which only the window knows.
            Some(_) if id == "shape.delete" && self.ui.edit.selection().is_empty() && self.ui.edit.guides().is_empty() => {
                Err("nothing is selected".to_owned())
            }
            // Export from the window needs the app's Save dialog to name the file, as Open does, and one at a time.
            Some(_) if id == "file.export" && !self.export_dialog_available() => {
                Err(self.file_dialog_busy().unwrap_or_else(|| "there is no file dialog to name the picture with now".to_owned()))
            }
            Some(spec) => self.engine_verdict(spec),
            None => Err(format!("unknown command `{}`", shown(id, 64))),
        }
    }

    /// Runs the window command `id` through the area that has it (`commands/`), and answers with what the area says.
    fn apply_window_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Value> {
        for area in APPLY_AREAS {
            if let Some(answer) = area(self, id, p)? {
                return Ok(answer);
            }
        }
        Err(EngineError::UnknownCommand(shown(id, 64)))
    }
}

/// Every command of the window, in the order they are listed.
#[cfg(not(target_arch = "wasm32"))]
pub fn ui_commands() -> impl Iterator<Item = &'static UiCommand> {
    COMMAND_TABLES.iter().copied().flatten()
}

/// Every command of the window, in the order they are listed, with the short form of their `params`.
#[cfg(target_arch = "wasm32")]
pub fn ui_commands() -> impl Iterator<Item = &'static UiCommand> {
    browser_rows::ROWS.iter()
}

/// The window command with this id.
pub fn find_ui_command(id: &str) -> Option<&'static UiCommand> {
    ui_commands().find(|c| c.id == id)
}

/// Whether `id` names a command in either registry.
pub fn known(id: &str) -> bool {
    find_command(id).is_some() || find_ui_command(id).is_some()
}

/// Whether an Undo of the step the command `id` makes opens again the text editor it closed (`edit/typing/reopen.rs`): every command that changes the drawing, as a person or a program runs
/// it, but Undo and Redo themselves. A command that keeps the editor open (`edit/typing/kept_open.rs`) closes none.
pub(crate) fn reopens_editor_on_undo(id: &str) -> bool {
    !matches!(id, "edit.undo" | "edit.redo") && find_command(id).is_some_and(|spec| spec.journal)
}

/// Whether running the command `id` first ends a text edit that is open and sends what was typed: every engine
/// command that changes something (a query does not: a program that polls `document.inspect` must not close a person's text box), and the
/// window's commands that change the page or the shapes selected, or leave the drawing area for the File view. Zoom, panels, the theme and
/// the tool leave the box open, and so do Copy and Cut while a box is open ([`DiacraftApp::acts_on_the_box_text`]).
pub(crate) fn ends_text_edit(id: &str) -> bool {
    match find_command(id) {
        Some(spec) => spec.journal,
        None => ENDS_TEXT_EDIT.contains(&id),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/commands/tests.rs"]
mod tests;
