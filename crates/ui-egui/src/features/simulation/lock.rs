//! The drawing cannot be changed while the simulation view is on: which commands are refused then, and why.

use diacraft_engine::find_command;
use diacraft_i18n::tl;
use serde_json::Value;

use crate::app::DiacraftApp;

/// The engine's journaled commands that run in the view although they are no command of the simulation.
const LET_THROUGH: &[&str] = &[
    // The list of people and tools, which a run takes its resources from.
    "bpmn.resource_add",
    "bpmn.resource_set",
    "bpmn.resource_delete",
    "edit.undo",
    "edit.redo",
    // A drawing is saved, printed, exported, opened and closed as ever.
    "file.new",
    "file.open",
    "file.save",
    "file.save_as",
    "file.export",
    "file.print",
    "orgchart.export",
    "process.document",
    "report.export",
    // Saving goes from a master that is open to the drawing.
    "document.activate",
    // A copy takes nothing from the drawing.
    "edit.copy",
    "edit.copy_drawio",
    "edit.copy_excalidraw",
    "edit.copy_page_excalidraw",
    // What the window shows of the page: no undo step and no other revision.
    "window.settings.set",
    // The person's own choices, which no drawing holds.
    "dictionary.add_word",
    "dictionary.attach",
    "dictionary.clear",
    "dictionary.detach",
    "dictionary.new",
    "dictionary.remove_word",
    "dictionary.set_default",
    "dictionary.set_language",
    "language.add_dictionary",
    "language.remove_dictionary",
    "proofing.options",
    "spelling.ignore",
    "spelling.ignore_all",
];

/// The areas of the window's commands that only change the drawing.
const CHANGING_AREAS: &[&str] = &["arrange.", "format.", "operations."];

/// The tools that change nothing by themselves. Every other tool draws.
const TOOLS_THAT_POINT: &[&str] = &["tool.pointer", "tool.area_select", "tool.lasso_select"];

/// The window's other commands that change the drawing, or open what changes it.
const CHANGING: &[&str] = &[
    "clipboard.cut",
    "clipboard.duplicate",
    "clipboard.paste",
    "draw.closeShape",
    "edit.repeat",
    "shapes.insertSelected",
    "view.autoConnect",
    "view.pageBreaks",
    "window.addShapeDataSet",
    "window.assignLayer",
    "window.autoAlign",
    "window.autoAlignAndSpace",
    "window.autoSpace",
    "window.behavior",
    "window.callout",
    "window.calloutFields",
    "window.checkDiagram",
    "window.colorsDialog",
    "window.columnSettings",
    "window.configureRefresh",
    "window.connectionPointsDo",
    "window.containerAdd",
    "window.containerDo",
    "window.customProperties",
    "window.dataField",
    "window.dataGraphicConfigure",
    "window.dataGraphicItem",
    "window.dataGraphicPosition",
    "window.dataSelector",
    "window.defineShapeData",
    "window.deleteDataGraphic",
    "window.deleteShapeDataSet",
    "window.alignShapes",
    "window.distributeShapes",
    "window.editDataGraphic",
    "window.editText",
    "window.field",
    "window.headerFooter",
    "window.hyperlinks",
    "window.ignoreIssue",
    "window.importRules",
    "window.insertPage",
    "window.insertPicture",
    "window.language",
    "window.layerProperties",
    "window.linkData",
    "window.linkRow",
    "window.newComment",
    "window.newDataGraphic",
    "window.orgChartDo",
    "window.pageSetup",
    "window.pasteAsHyperlink",
    "window.pasteSpecial",
    "window.processProperties",
    "window.protection",
    "window.patternProperties",
    "window.deletePattern",
    "window.quickImport",
    "window.refreshAll",
    "window.refreshData",
    "window.relayout",
    "window.relayoutOptions",
    "window.renameDataGraphic",
    "window.renameDataSet",
    "window.reorderPages",
    "window.rulerGrid",
    "window.screenTip",
    "window.selectMatchingRow",
    "window.sheetAddRow",
    "window.sheetDeleteRow",
    "window.sheetDeleteSection",
    "window.sheetEditFormula",
    "window.sheetInsertRow",
    "window.sheetInsertSection",
    "window.showIgnoredIssues",
    "window.snapGlue",
    "window.sourceProperties",
    "window.spacingOptions",
    "window.swimlaneDo",
    "window.symbol",
    "window.symbols",
    "window.textDialog",
    "window.themeColors",
    "window.unlinkFromRow",
];

impl DiacraftApp {
    /// Why the command `id` is refused: it would change the drawing, which the simulation view keeps as it is, or whose file is being written. None for a command that changes nothing.
    pub(crate) fn refused(&self, id: &str) -> Option<String> {
        let by_the_view = (self.is_drawing_locked() && changes_the_drawing(id)).then(|| words().to_owned());
        by_the_view.or_else(|| self.refused_in_a_group(id)).or_else(|| self.refused_by_a_save(id))
    }

    /// The same of a call with its parameters. A dialog that was open when the view came can be closed.
    pub(crate) fn refused_call(&self, id: &str, params: &Value) -> Option<String> {
        let is_closing = find_command(id).is_none() && params.get("close") == Some(&Value::Bool(true));
        if is_closing { None } else { self.refused(id).or_else(|| self.replacing_refused_by_a_save(id)) }
    }

    /// Whether the simulation view keeps the drawing as it is: no press moves, joins or draws a shape, and no text is typed.
    pub(crate) fn is_drawing_locked(&self) -> bool {
        self.ui.simulation.on()
    }

    /// Says why the drawing cannot be changed, where a press or a key would have changed it. → whether it cannot.
    pub(crate) fn says_the_drawing_is_locked(&mut self) -> bool {
        let is_locked = self.is_drawing_locked();
        if is_locked {
            self.set_notice(words());
        }
        is_locked
    }
}

/// Whether the command `id` changes the drawing, or opens what changes it.
pub(crate) fn changes_the_drawing(id: &str) -> bool {
    if let Some(spec) = find_command(id) {
        return spec.journal && !id.starts_with("simulation.") && !LET_THROUGH.contains(&id);
    }
    let is_drawing_tool = id.starts_with("tool.") && !TOOLS_THAT_POINT.contains(&id);
    is_drawing_tool || CHANGING_AREAS.iter().any(|area| id.starts_with(area)) || CHANGING.contains(&id)
}

fn words() -> &'static str {
    // i18n: Said when a person tries to change the drawing while the view in which a process is tried out is open. The view keeps the drawing as it is.
    tl!("Close the simulation view to change the drawing.")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/lock/tests.rs"]
mod tests;
