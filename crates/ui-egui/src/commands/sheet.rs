//! The window commands of the ShapeSheet window.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::UiCommand;
use crate::app::DiacraftApp;

/// The ShapeSheet window.
pub(super) const SHEET_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.shapesheet",
        label: "Show ShapeSheet",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "of: text, shape or page or document or style or master, and without it the sheet of the first shape \
                 selected, or of the page on view when none is; id: whole number. The shape (of shape), or the shape of \
                 the master (of master); page: whole number. The page of the shape, or the page itself (of page), \
                 default the page on view; style: whole number, the style (of style); master: whole number, the master \
                 (of master). Its page sheet opens unless id names a shape of it. It opens the sheet in a tab of the \
                 sheet area, or brings forward the tab that shows that sheet already, and gives the sheet the focus",
    },
    UiCommand {
        id: "window.sheetTab",
        label: "Show a ShapeSheet Tab",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "tab: whole number from 0, or text, the title of the tab: the tab comes on top",
    },
    UiCommand {
        id: "window.sheetClose",
        label: "Close a ShapeSheet Tab",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "tab: whole number from 0, or text, the title of the tab, and without it the tab on top: the tab closes, and the sheet area goes with the last one",
    },
    UiCommand {
        id: "window.sheetDock",
        label: "Dock the ShapeSheet",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "at: text, below or beside or fill: where the sheet area sits (beside is shown below while the middle band is narrower than 640 points)",
    },
    UiCommand {
        id: "window.sheetView",
        label: "Formulas and Values",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "formulas: true or false, whether a cell box shows its formula; values: true or false, whether it shows its value (both are on at first, and at least one stays on)",
    },
    UiCommand {
        id: "window.sheetSections",
        label: "Show Sections",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "shown: array of text, the names of the sections to show, as the sheet names them (Shape Transform, Geometry1, User), the others being hidden, and without it every section shows",
    },
    UiCommand {
        id: "window.sheetCollapse",
        label: "Fold or Open a Section",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "section: text, the name of a section of the sheet on top, in any letter case; open: true or false, and without it the section is folded or opened the other way",
    },
    UiCommand {
        id: "window.sheetSelect",
        label: "Select a Cell of the ShapeSheet",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "cell: text, the reference of a cell as `sheet.read` gives it in `ref` (Width, Geometry1.X2, \
                 Prop.Cost.Value). With section, it is the name of a cell of it; section: text, the name of a section \
                 of the sheet on top; row: whole number or text. It is a row of the section as `sheet.read` gives it \
                 (a number, or a name), and with no cell the whole row is selected. The selection is brought on view",
    },
    UiCommand {
        id: "window.sheetEdit",
        label: "Edit a ShapeSheet Cell",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "text: text, the formula to type in the selected cell. It begins an edit there, or replaces the text of the open edit; commit: \
                 true, the edit is committed as the formula bar's accept does it. That is one sheet.set_cell, and the selection stays; cancel: \
                 true, the edit is given up and nothing is sent. With none of them an edit begins on the formula's own text. What the engine \
                 answered is in the answer's sheet.last: a refused text is an answer, with its words and the fault marked, and the edit stays open",
    },
    UiCommand {
        id: "window.sheetInsertRow",
        label: "Insert a ShapeSheet Row",
        menu: &["ShapeSheet Design", "Rows"],
        shortcut: None,
        params: "at: text, after or before, optional: where the row goes beside the selected row, after it (the default, the ribbon's Insert) or before it (the \
                 right-click menu's Insert Row). With a header or a cell of the section's own selected, the row goes at the end. It sends one sheet.add_row for the \
                 selected cell's or row's section (one undo step), selects the added row and says what it did in the footer. A refusal shows there and in sheet.last",
    },
    UiCommand { id: "window.sheetDeleteRow", label: "Delete a ShapeSheet Row", menu: &["ShapeSheet Design", "Rows"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.sheetInsertSection",
        label: "Insert a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Sections"],
        shortcut: None,
        params: "sections: array of text, optional, the labels of the sections to insert as sheet.sections lists them in can_add (Scratch, Shape Data, Geometry, \
                 Ellipse, Infinite Line). They are inserted with no card by one command.batch of sheet.add_section (one undo step). Without it the Insert Section card \
                 opens, whose OK sends the same batch for the boxes ticked and whose Cancel sends nothing; close: true to close the card without sending anything",
    },
    UiCommand {
        id: "window.sheetDeleteSection",
        label: "Delete a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Sections"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "window.sheetEditFormula",
        label: "Edit a ShapeSheet Formula",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "text: text, optional, the formula to put in the Edit Formula card, which opens on the selected cell when it is not open; commit: true to \
                 commit what the card holds as OK does. That is one sheet.set_cell with force, and a refused text keeps the card open with the fault marked \
                 and the engine's words; close: true to close the card as Cancel does. With none of them the card opens on the selected cell's formula",
    },
    UiCommand {
        id: "window.sheetAddRow",
        label: "Add a Row to a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "section: text, Prop or Hyperlink or Actions (or their labels Shape Data and Hyperlinks). A row is added at the end of that section of the sheet \
                 on top, as the Editing group's Shape Data, Link and Shape Action do. The section is made first, with its one row, when the sheet has none",
    },
];

impl DiacraftApp {
    /// Whether the ShapeSheet command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn sheet_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // A sheet opens on a drawing, and the rest act on a sheet that is open (`sheet.rs`).
            "window.shapesheet" => self.sheet_open_verdict("{}"),
            "window.sheetTab"
            | "window.sheetClose"
            | "window.sheetDock"
            | "window.sheetView"
            | "window.sheetSections"
            | "window.sheetCollapse"
            | "window.sheetSelect"
            | "window.sheetEdit" => self.sheet_acts_verdict(),
            // The rows, sections and Editing group: what the selection allows, as the ribbon's controls say it (`sheet/rows.rs`).
            "window.sheetInsertRow"
            | "window.sheetDeleteRow"
            | "window.sheetInsertSection"
            | "window.sheetDeleteSection"
            | "window.sheetEditFormula"
            | "window.sheetAddRow" => self.sheet_command_verdict(id),
            _ => return None,
        })
    }

    /// Runs the ShapeSheet command `id`; `None` for an id of another area.
    pub(super) fn sheet_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.shapesheet"
            | "window.sheetTab"
            | "window.sheetClose"
            | "window.sheetDock"
            | "window.sheetView"
            | "window.sheetSections"
            | "window.sheetCollapse"
            | "window.sheetSelect"
            | "window.sheetEdit"
            | "window.sheetInsertRow"
            | "window.sheetDeleteRow"
            | "window.sheetInsertSection"
            | "window.sheetDeleteSection"
            | "window.sheetEditFormula"
            | "window.sheetAddRow" => self.sheet_window_command(id, p)?,
            _ => return Ok(None),
        }
        // What the sheet on top and its selection allow is read again now: a program's next command is judged by it with no frame between.
        self.sheet_prepare();
        Ok(Some(self.window_state()))
    }
}
