//! The window commands of the drawing tools and of selecting and finding.

use diacraft_engine::Result;
use diacraft_engine::doc::MAX_SHAPES_PER_PAGE;
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, number};
use crate::app::DiacraftApp;

/// Find.
pub(super) const FIND_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.find",
    label: "Find",
    menu: &["Home", "Editing", "Find"],
    shortcut: Some("Cmd+F"),
    params: "mode: text, find or replace, default find (or the mode the open dialog has): the dialog to open, a floating window that does not shade \
                 the drawing area. An open one changes to it and keeps what was typed; what: text, optional, for Find what; with: text, optional, for \
                 Replace with; scope: text, optional, selection, page or all; in: array of text, shape_data, shape_name or user_cell, optional. It is what \
                 the Find dialog looks in, and the Replace dialog replaces shape text; match_case: true or false, optional; match_width: true or false, optional; \
                 match_kana: true or false, optional; whole_words: true or false, optional; action: text, optional, next, replace or replace_all. It does what the button of that name does. Find Next runs `edit.find` \
                 from the match the dialog is at, then shows its page and selects its shape. Replace runs `edit.replace` of that match and goes on. \
                 Replace All runs `edit.replace` for every match as one undo step. The answer's `find` says what it did; close: true to close the dialog",
}];

/// The Pointer and Connector tools.
pub(super) const POINTER_ROWS: &[UiCommand] = &[
    UiCommand { id: "tool.pointer", label: "Pointer Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+1"), params: "none" },
    UiCommand { id: "tool.connector", label: "Connector Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+3"), params: "none" },
];

/// Area, lasso and type selection.
pub(super) const AREA_SELECT_ROWS: &[UiCommand] = &[
    UiCommand { id: "tool.area_select", label: "Area Select", menu: &["Home", "Editing", "Select"], shortcut: None, params: "none" },
    UiCommand { id: "tool.lasso_select", label: "Lasso Select", menu: &["Home", "Editing", "Select"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.selectByType",
        label: "Select by Type",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "close: true to close the dialog without selecting, and without it the Select by Type dialog opens. It has three modes, one at a time, Shape type, Shape role \
                 and Layer, and opens on Shape type, the lists of the other two gray. It lists the seven types, the three roles, and `{No Layer}` with the layers of the page on view. \
                 All and None tick and clear the list in use. OK sends one `edit.selectByType` with the mode and what is ticked of its list, and a list with nothing ticked selects nothing. \
                 Cancel and Escape select nothing",
    },
];

/// Selecting by type and by region.
pub(super) const SELECT_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "edit.selectByType",
        label: "Select by Type",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "mode: text, optional, type, role or layer, as the dialog's modes. One list alone is read, and an empty one selects nothing; \
                 types: array of words, optional, any of shape, group, guide, ole, metafile, bitmap and ink. The shapes of any \
                 of these types are selected; roles: array of words, optional, connector, container and callout; layers: array of layer \
                 names or numbers, optional (the numbers being the IX of the page's layers); no_layer: true or false, optional. It takes the shapes on no layer. \
                 The shapes of the page on view that the engine's `select.by_type` takes for them are selected, with no dialog. Without a mode, the lists are put together \
                 by and, and at least one must be given",
    },
    UiCommand {
        id: "edit.selectRegion",
        label: "Select in a Region",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "polygon: array of [x, y] pairs, inches from the page's left and bottom edges. The region's last point joins the \
                 first; rect: array of four numbers [x0, y0, x1, y1] in inches, instead of polygon; partial: true or false, optional \
                 (default: the window's option, `window.selectPartially`). True also selects the shapes the region touches, not only \
                 those wholly inside it; add: true to keep what is selected and add the shapes after it. The shapes of the page on \
                 view that the engine's `select.by_region` takes are selected, as a net or a loop with the pointer does",
    },
    UiCommand {
        id: "window.selectPartially",
        label: "Select shapes partially within area",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is toggled (File, Options, Advanced, Select shapes partially within area). It is the \
                 person's setting, off at first and kept with them. On means that a net, Area Select and Lasso Select also select the shapes they touch",
    },
];

/// The text and drawing tools.
pub(super) const DRAWING_TOOL_ROWS: &[UiCommand] = &[
    UiCommand { id: "tool.text", label: "Text Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+2"), params: "none" },
    UiCommand { id: "tool.vertical_text", label: "Vertical Text Box Tool", menu: &["Insert", "Text"], shortcut: None, params: "none" },
    UiCommand { id: "tool.text_block", label: "Text Block Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+Shift+4"), params: "none" },
    // The six drawing tools: Home, Tools, Drawing Tools, with the keys.
    UiCommand { id: "tool.rectangle", label: "Rectangle Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+8"), params: "none" },
    UiCommand { id: "tool.ellipse", label: "Ellipse Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+9"), params: "none" },
    UiCommand { id: "tool.line", label: "Line Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+6"), params: "none" },
    UiCommand { id: "tool.freeform", label: "Freeform Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+5"), params: "none" },
    UiCommand { id: "tool.arc", label: "Arc Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+7"), params: "none" },
    UiCommand { id: "tool.pencil", label: "Pencil Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+4"), params: "none" },
];

/// Freeform Precision and Smoothing.
pub(super) const FREEFORM_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.freeformPrecision",
        label: "Freeform Precision",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "precision: number, 0 to 10, how near the curve of the Freeform tool stays to the way of the pointer: 0 (Tight) is the nearest and 10 (Loose) the \
                 farthest. It is the window's setting, 5 at first and kept with your settings, and only read when it is left out",
    },
    UiCommand {
        id: "window.freeformSmoothing",
        label: "Freeform Smoothing",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "smoothing: number, 0 to 10, how much a stroke of the Freeform tool is smoothed before its curve is fitted. It is the \
                 window's setting, 5 at first and kept with your settings, and only read when it is left out; percent: number, 0 to 100, the \
                 former name and scale of the same setting, still taken as an alias. Give either `smoothing` or `percent`, not both",
    },
];

/// Select Shapes and Select All.
pub(super) const SELECT_ALL_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "edit.select",
        label: "Select Shapes",
        menu: &["Home", "Editing"],
        shortcut: None,
        params: "ids: array of whole numbers, the shapes of the page shown to select (an empty array clears the selection)",
    },
    UiCommand { id: "edit.selectAll", label: "Select All", menu: &["Home", "Editing"], shortcut: Some("Cmd+A"), params: "none" },
];

impl DiacraftApp {
    /// Whether the tool or selection command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn tools_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "window.find"
            | "tool.pointer"
            | "tool.connector"
            | "tool.text"
            | "tool.vertical_text"
            | "tool.text_block"
            | "tool.rectangle"
            | "tool.ellipse"
            | "tool.line"
            | "tool.freeform"
            | "tool.arc"
            | "tool.pencil"
            | "tool.area_select"
            | "tool.lasso_select"
            | "window.selectByType"
            | "edit.selectByType"
            | "edit.selectRegion"
            | "edit.select"
            | "edit.selectAll" => self.drawing_verdict(),
            // Settings of the window, not of a drawing: File, Options sets them with no drawing open.
            "window.selectPartially" | "window.freeformPrecision" | "window.freeformSmoothing" => Ok(()),
            _ => return None,
        })
    }

    /// Runs the tool or selection command `id`; `None` for an id of another area.
    pub(super) fn tools_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.find" => self.find_command(p)?,
            "tool.pointer" => self.set_tool(crate::edit::Tool::Pointer),
            "tool.connector" => self.set_tool(crate::edit::Tool::Connector),
            "tool.area_select" => self.set_tool(crate::edit::Tool::AreaSelect),
            "tool.lasso_select" => self.set_tool(crate::edit::Tool::Lasso),
            "window.selectByType" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_select_by_type();
                } else {
                    self.open_select_by_type()?;
                }
            }
            "edit.selectByType" => self.select_by_type_command(p)?,
            "edit.selectRegion" => self.select_region_command(p)?,
            "window.selectPartially" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.select_partial());
                self.set_select_partial(on);
            }
            "tool.text" => self.set_tool(crate::edit::Tool::Text),
            "tool.vertical_text" => self.set_tool(crate::edit::Tool::VerticalText),
            "tool.text_block" => self.set_tool(crate::edit::Tool::TextBlock),
            "tool.rectangle" | "tool.ellipse" | "tool.line" | "tool.freeform" | "tool.arc" | "tool.pencil" => {
                if let Some(pen) = crate::edit::tool_of_command(id) {
                    self.set_tool(crate::edit::Tool::Draw(pen));
                }
            }
            "window.freeformPrecision" => match number(id, p, "precision")? {
                Some(precision) if !(0.0..=10.0).contains(&precision) => {
                    return Err(bad(id, "`precision` must be a number from 0 to 10"));
                }
                Some(precision) => self.set_freeform_precision(precision),
                None => {}
            },
            "window.freeformSmoothing" => {
                let smoothing = number(id, p, "smoothing")?;
                let percent = number(id, p, "percent")?;
                match (smoothing, percent) {
                    (Some(_), Some(_)) => return Err(bad(id, "`smoothing` and `percent` name the same setting; give one, not both")),
                    (Some(smoothing), None) => {
                        if !(0.0..=10.0).contains(&smoothing) {
                            return Err(bad(id, "`smoothing` must be a number from 0 to 10"));
                        }
                        self.set_freeform_smoothing(smoothing);
                    }
                    (None, Some(percent)) => {
                        if !(0.0..=100.0).contains(&percent) {
                            return Err(bad(id, "`percent` must be a number from 0 to 100"));
                        }
                        self.set_freeform_smoothing(percent / 10.0);
                    }
                    (None, None) => {}
                }
            }
            "edit.select" => self.select_by_command(p)?,
            "edit.selectAll" => self.select_all(),
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// `edit.selectRegion`: selects what `select.by_region` takes for the page on view, with the window's option unless `partial` is given, after what was selected when `add` is true.
    fn select_region_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "edit.selectRegion";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let add = flag(ID, p, "add")?.unwrap_or(false);
        let mut params = Map::new();
        for key in ["polygon", "rect", "partial"] {
            if let Some(value) = p.get(key) {
                params.insert(key.to_owned(), value.clone());
            }
        }
        let base = if add && self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection().to_vec() } else { Vec::new() };
        self.select_in_region(page, Value::Object(params), base)
    }

    fn select_by_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "edit.select";
        let Some(Value::Array(list)) = p.get("ids") else { return Err(bad(ID, "`ids` must be an array of whole numbers")) };
        let mut ids = Vec::with_capacity(list.len().min(MAX_SHAPES_PER_PAGE));
        for value in list.iter().take(MAX_SHAPES_PER_PAGE) {
            let id = value.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(ID, "`ids` must hold whole numbers"))?;
            ids.push(id);
        }
        self.select(&ids);
        Ok(())
    }
}
