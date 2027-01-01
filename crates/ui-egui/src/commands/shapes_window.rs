//! The window commands of the Shapes window.

use diacraft_engine::{Result, shown};
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, optional_text, signed, text};
use crate::app::DiacraftApp;
use crate::window::inner_window::Window;

/// The Shapes window and its stencils.
pub(super) const STENCIL_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.shapes",
        label: "Shapes Window",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "shown: true or false, and without it the Shapes window is toggled",
    },
    UiCommand {
        id: "window.stencil",
        label: "Show a Stencil",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "stencil: text, the id or the name of a stencil in `stencil.list`: the Shapes window shows its masters",
    },
    UiCommand {
        id: "window.documentStencil",
        label: "Show Document Stencil",
        menu: &["Developer", "Show/Hide"],
        shortcut: None,
        params: "shown: true or false, and without it the Document Stencil, the drawing's own masters, is shown or hidden in the Shapes window",
    },
    UiCommand {
        id: "window.shapeFilter",
        label: "Filter this stencil",
        menu: &["Window", "Shapes"],
        shortcut: None,
        params: "query: text, case-insensitive substring of current stencil master names (scan at most 4096 input Unicode characters, CR/LF become spaces, other controls are removed, then cap at 128 Unicode characters)",
    },
    UiCommand {
        id: "shapes.search",
        label: "Search for Shapes",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "text: text, optional, the words to look for in the names and search words of the masters of every stencil (at most 128 characters, whole words, any case, and when no shape matches so, a word of five letters or more may be one letter from a whole word, the first letter staying). The results show as the stencil `search`: one heading for each stencil with a match, the open stencils first and each run in the order of the names. Each shows its first four results in the order of theirs (`shapes.moreResults` shows them all). Blank text clears the search and shows the stencil shown before it. Without `text`, the words of the last search are searched again; mode: text, optional, `all` (the default, a master must have every word) or `any` (one word is enough)",
    },
    UiCommand {
        id: "shapes.moreResults",
        label: "More Results",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "stencil: text, the id of a stencil that has results in the search that is shown (a group of `stencil.search`): its heading shows all of them. Refused in words when no search is shown, the stencil has no result or all of its results are shown",
    },
    UiCommand {
        id: "shapes.openStencil",
        label: "Open Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "path: text, optional, the stencil file (.diacraft-stencil, .vssx or .vssm) to open (the stencil is then the one the Shapes window shows). Without it a person's click shows the file dialog, and a program's call is refused in words",
    },
    UiCommand {
        id: "shapes.closeStencil",
        label: "Close Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of an open stencil (see `stencil.list`), a built-in one or one opened from a file: it leaves the title list, and More Shapes opens a built-in one again",
    },
    UiCommand {
        id: "shapes.retryStencil",
        label: "Try Again",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of a built-in stencil whose file could not be loaded in the browser (the Shapes window shows why, under its title): the file is asked for once more, and the gallery shows Loading until it comes. Refused in words for a stencil that has not failed",
    },
    UiCommand {
        id: "shapes.moveStencil",
        label: "Move Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of a stencil in the title list (not Quick Shapes or the search results); to: whole number, optional. The place it takes among the stencils, from 0; by: whole number, optional, how many places it moves, negative for up. Give to or by, one of them",
    },
    UiCommand {
        id: "window.masterProperties",
        label: "Master Properties",
        menu: &["Home", "Shapes"],
        shortcut: None,
        params: "stencil: text, the id of the stencil of the master as master.properties takes it, document for the drawing's own masters; master: the id or the name of a master, optional, and without it the dialog is New Master; close: true closes the dialog",
    },
    UiCommand { id: "shapes.insertSelected", label: "Insert Selected Shapes", menu: &["Home", "Shapes"], shortcut: None, params: "none" },
    UiCommand {
        id: "shapes.copy",
        label: "Copy Masters",
        menu: &["Home", "Shapes"],
        shortcut: None,
        params: "master: text, optional, the id of one master to copy, and without it the masters selected in the Shapes window are copied; stencil: text, optional, the id of the stencil of master as shape.drop takes it",
    },
    UiCommand {
        id: "window.iconEditor",
        label: "Edit Icon",
        menu: &["Home", "Shapes"],
        shortcut: None,
        params: "stencil: text, optional, the id of the stencil of the master, as master.icon takes it; master: text or number, the master's id or name; close: true to close the dialog without keeping the picture, and without it the Edit Icon dialog opens on the master's icon, or on what its shapes give where it has none. It refuses a master of a stencil that is not open for editing, one that is gone and one whose window is in front, in the engine's words. It has a Pencil and a Bucket, a color for each mouse button, From Shape, its own Undo and Redo, OK and Cancel. OK sends one `master.icon`, and nothing when the picture is as it was",
    },
];

/// The Shapes window's ScreenTips.
pub(super) const SHAPES_TIPS_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.shapesTips",
    label: "Show Shapes Window ScreenTips",
    menu: &["View", "Task Panes"],
    shortcut: None,
    params: "shown: true or false, and without it the tooltips of the Shapes window's tiles are turned on or off",
}];

/// The collapsed Search box.
pub(super) const COLLAPSE_SEARCH_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.collapseSearch",
    label: "Collapse the Search Box by Default",
    menu: &["File", "Options", "General"],
    shortcut: None,
    params: "on: true or false, and without it the setting is turned on or off: the title bar's search box shrinks to a magnifier. One of the person's settings, off at first",
}];

impl DiacraftApp {
    /// Whether the Shapes window command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn shapes_window_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "shapes.insertSelected" => self.insert_selected_enabled(),
            "shapes.moreResults" => self.more_results_enabled(),
            "shapes.copy" => self.copy_masters_enabled(),
            "window.documentStencil" => self.session.document().map(|_| ()).ok_or_else(|| "no document open".to_owned()),
            "window.iconEditor" => self.drawing_verdict(),
            "window.masterProperties" => self.drawing_verdict(),
            _ => return None,
        })
    }

    /// Runs the Shapes window command `id`; `None` for an id of another area.
    pub(super) fn shapes_window_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.shapes" => {
                let shown = flag(id, p, "shown")?.unwrap_or(self.ui.shapes_collapsed);
                self.ui.shapes_collapsed = !shown;
                // The strip of the minimised window is one way to have it out of the way, and AutoHide is another.
                self.ui.panes.docks.shapes_hides &= shown;
                self.unfold(Window::Shapes);
            }
            "window.stencil" => {
                let which = text(id, p, "stencil")?;
                if !self.show_stencil(which) {
                    let names: Vec<String> = self.stencil_list().iter().map(|s| s.name.clone()).collect();
                    return Err(bad(id, format!("no stencil `{}`; the stencils are: {}", shown(which, 32), names.join(", "))));
                }
            }
            "window.documentStencil" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.document_stencil_shown());
                self.show_document_stencil(shown)?;
            }
            "window.shapeFilter" => self.set_shape_filter(text(id, p, "query")?),
            "shapes.search" => {
                let text = match p.get("text") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(text)) => Some(text.as_str()),
                    Some(_) => return Err(bad(id, "`text` must be text")),
                };
                let mode = match p.get("mode") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(mode)) => Some(mode.as_str()),
                    Some(_) => return Err(bad(id, "`mode` must be text")),
                };
                self.command_search(text, mode)?;
            }
            "shapes.moreResults" => self.command_more_results(text(id, p, "stencil")?)?,
            "shapes.openStencil" => {
                let path = match p.get("path") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(path)) => Some(path.as_str()),
                    Some(_) => return Err(bad(id, "`path` must be text")),
                };
                self.command_open_stencil(path)?;
            }
            "shapes.closeStencil" => self.close_stencil(text(id, p, "id")?)?,
            "shapes.retryStencil" => self.command_retry_stencil(text(id, p, "id")?)?,
            "shapes.moveStencil" => {
                let (to, by) = (signed(id, p, "to")?, signed(id, p, "by")?);
                self.command_move_stencil(text(id, p, "id")?, to, by)?;
            }
            "window.masterProperties" => self.master_properties_command(p)?,
            "shapes.insertSelected" => self.command_insert_selected()?,
            "shapes.copy" => self.command_copy_masters(optional_text(id, p, "master")?, optional_text(id, p, "stencil")?)?,
            "window.iconEditor" => {
                if flag(id, p, "close")? == Some(true) {
                    self.close_icon_editor();
                } else {
                    self.open_icon_editor(p.get("stencil"), p.get("master"))?;
                }
            }
            "window.shapesTips" => {
                let shown = flag(id, p, "shown")?.unwrap_or(!self.shapes_tips());
                self.set_shapes_tips(shown);
            }
            "window.collapseSearch" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.search_collapsed());
                self.set_search_collapsed(on);
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
