//! The window commands of the panes: docking, the explorer, comments and the issues of a drawing check.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, optional_text, optional_whole, points, text};
use crate::app::DiacraftApp;
use crate::window::inner_window::FloatAsk;

/// Floating a pane.
pub(super) const PANE_FLOAT_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.paneFloat",
    label: "Float Window",
    menu: &["View", "Task Panes"],
    shortcut: None,
    params: "pane: text, shapes (the Shapes window) or a pane as window.pane names it, size_position and so on or its title. The Help pane stays \
                 docked; floating: true to float it over the drawing, opening it if it is closed. False docks it, and without it a window that is \
                 docked floats and one that floats docks; x: number, optional. The distance in points from the left of the program window to the left \
                 of the floating window; y: number, optional. The distance in points from the top of the program window to its top; width: number, \
                 optional, its width in points; height: number, optional, its height in points. What is left out is where and as large as the window \
                 floated last, or as it is docked. The window is kept whole inside the program window and never smaller than its least size",
}];

/// Showing a pane.
pub(super) const PANE_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.pane",
    label: "Task Pane",
    menu: &["View", "Show", "Task Panes"],
    shortcut: None,
    params: "pane: text, size_position, format_shape, pan_zoom, drawing_explorer, shape_data, shape_data_sets, comments, accessibility, issues, help, compare, data_graphic_fields, external_data, refresh_conflicts or simulation (or the pane's title, Size & Position and \
                 so on). It is the pane at the right of the drawing area. external_data is the External Data window, which is shown where it docks, as window.externalData shows it; shown: true to open it, false to close it, and without it the pane is toggled",
}];

/// Alt text, findings, issues and new comments.
pub(super) const FINDING_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.altText",
        label: "Edit Alt Text",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "of: text, optional, shape (the default) or page. A shape opens the Format Shape pane at its Alt Text section, with the Title box ready for \
                 typing. A page opens Page Setup on its Alt Text tab. The shape's right-click menu and the Accessibility pane's Add Alt Text fix run it; id: \
                 whole number, optional, the shape when of is shape, shown and selected on its page. The default is the shapes selected, and with none the \
                 command is refused; page: whole number, optional, the page's id (default: the page on view for a page, the page holding the shape for a shape)",
    },
    UiCommand {
        id: "window.showFinding",
        label: "Show Accessibility Finding",
        menu: &["Review", "Accessibility"],
        shortcut: None,
        params: "rule: text, the id of the finding's rule as review.check_accessibility gives it (alt_text_missing_on_shape \
                 and the others). The finding's page is shown, its shape selected and the Accessibility pane opened; page: \
                 whole number, the id of the finding's page; shape: whole number, optional, the id of the finding's shape. \
                 A finding of a page has none; row: optional, the row of a hyperlink finding as the check gives it",
    },
    UiCommand { id: "window.checkDiagram", label: "Check Diagram", menu: &["Process", "Diagram Validation"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.showIssue",
        label: "Show Issue",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "issue: whole number, the id of the issue as process.issues lists it. The issue's page is shown, its shape selected (an issue of a page selects none) and the Issues pane opened with the issue marked",
    },
    UiCommand {
        id: "window.ignoreIssue",
        label: "Ignore This Issue",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "rule: true or false, whether the issue selected in the Issues pane or its rule is meant; on: true to ignore, false to stop ignoring. It is refused in words when no issue is selected or the issue is in the state the choice leads to",
    },
    UiCommand {
        id: "window.showIgnoredIssues",
        label: "Show Ignored Issues",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "on: true or false, optional, whether the ignored issues are listed, and without it the other way than it is (process.show_ignored)",
    },
    UiCommand {
        id: "window.importRules",
        label: "Import Rules From a Drawing",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "window.newComment",
        label: "New Comment",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "id: whole number, optional, the shape the comment is for (default: the shape selected when one is, else the page); page: whole number, optional, the id of the page (default: the page on view). \
                 Opens the Comments pane with a box for the comment, and the comment is made by `comment.add` when it is posted",
    },
];

/// Comments, pane docking and Drawing Explorer.
pub(super) const EXPLORER_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.showComment",
        label: "Show Comment",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "comment: whole number, the comment to show: its page is shown, its shape selected, its card opened in the Comments pane",
    },
    UiCommand {
        id: "window.stepComment",
        label: "Step Through Comments",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "forward: true for the next comment, false for the previous one, from the comment that is open (`comment.next` and `comment.previous` say how they are ordered)",
    },
    UiCommand {
        id: "window.paneDock",
        label: "Dock a Pane",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, the pane to put in a space (it is opened if it is not open); with: text, optional, another pane that is open. The \
                 pane shares its space, with tabs along the bottom, and without it the pane takes a space of its own at the bottom of the stack",
    },
    UiCommand {
        id: "window.paneTab",
        label: "Show a Pane's Tab",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, an open pane that shares a space with others: its tab comes to the top of the space",
    },
    UiCommand {
        id: "window.paneMove",
        label: "Move a Pane's Space",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, an open pane; up: true to move its space one place up the stack, false to move it one place down",
    },
    UiCommand {
        id: "window.explorerBranch",
        label: "Fold or Unfold a Branch of Drawing Explorer",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "branch: text, foreground_pages, background_pages, styles, masters, fill_patterns, line_patterns or line_ends (or its title). Or page, \
                 shapes (a page's or a group's Shapes folder), layers (a page's Layers folder) or group; page: whole number, optional, the id of the \
                 page, needed for page, shapes, layers and group; shape: whole number, optional. The id of the group, needed for group, and for shapes \
                 it names the group's folder and not the page's; open: true to unfold it, false to fold it, and without it the branch is toggled",
    },
    UiCommand {
        id: "window.explorerPick",
        label: "Select a Shape of Drawing Explorer",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "id: whole number, the shape; page: whole number, optional, the id of its page (default: the page on view). The page is shown and the shape selected alone and brought into view. A member of a group is selected inside it. A shape that cannot be selected is told in words: its layer is locked or hidden, or its LockSelect is on while Protect Document protects shapes",
    },
    UiCommand {
        id: "window.explorerRename",
        label: "Rename in Drawing Explorer",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "of: text, page, shape, layer, style or master; id: whole number, its id (a layer's number); page: whole number, optional, the page of a shape or a layer (default: the page on view). Opens the name box of the row, which F2 does on the row that has the keyboard. A folder, a pattern and a built-in style keep their names",
    },
];

impl DiacraftApp {
    /// Whether the pane command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn panes_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "window.ignoreIssue" => self.ignore_issue_verdict(""),
            "window.showIgnoredIssues" => self.show_ignored_verdict(),
            "window.pane"
            | "window.paneDock"
            | "window.paneFloat"
            | "window.paneTab"
            | "window.paneMove"
            | "window.explorerBranch"
            | "window.explorerPick"
            | "window.explorerRename"
            | "window.newComment"
            | "window.showComment"
            | "window.stepComment"
            | "window.altText"
            | "window.showFinding"
            | "window.checkDiagram"
            | "window.importRules"
            | "window.showIssue" => self.drawing_verdict(),
            _ => return None,
        })
    }

    /// Runs the pane command `id`; `None` for an id of another area.
    pub(super) fn panes_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.paneFloat" => {
                let ask =
                    FloatAsk { x: points(id, p, "x")?, y: points(id, p, "y")?, width: points(id, p, "width")?, height: points(id, p, "height")? };
                self.pane_float_command(text(id, p, "pane")?, flag(id, p, "floating")?, ask)?;
            }
            "window.pane" => self.pane_command(text(id, p, "pane")?, flag(id, p, "shown")?)?,
            "window.paneDock" => {
                let with = match p.get("with") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(w)) => Some(w.as_str()),
                    Some(_) => return Err(bad(id, "`with` must be text")),
                };
                self.pane_dock_command(text(id, p, "pane")?, with)?;
            }
            "window.paneTab" => self.pane_tab_command(text(id, p, "pane")?)?,
            "window.paneMove" => self.pane_move_command(text(id, p, "pane")?, flag(id, p, "up")?.ok_or_else(|| bad(id, "missing `up`"))?)?,
            "window.explorerBranch" => self.explorer_branch_command(
                text(id, p, "branch")?,
                optional_whole(id, p, "page")?,
                optional_whole(id, p, "shape")?,
                flag(id, p, "open")?,
            )?,
            "window.explorerPick" => {
                let shape = optional_whole(id, p, "id")?.ok_or_else(|| bad(id, "missing `id`"))?;
                self.explorer_pick_command(shape, optional_whole(id, p, "page")?)?;
            }
            "window.explorerRename" => {
                let item = optional_whole(id, p, "id")?.ok_or_else(|| bad(id, "missing `id`"))?;
                self.explorer_rename_command(text(id, p, "of")?, item, optional_whole(id, p, "page")?)?;
            }
            "window.newComment" => {
                self.new_comment_command(optional_whole(id, p, "id")?, optional_whole(id, p, "page")?)?;
            }
            "window.showComment" => {
                let comment = optional_whole(id, p, "comment")?.ok_or_else(|| bad(id, "`comment` must be a whole number"))?;
                self.show_comment_command(comment)?;
            }
            "window.stepComment" => self.step_comment_command(flag(id, p, "forward")?.unwrap_or(true))?,
            "window.altText" => {
                let of = optional_text(id, p, "of")?;
                self.alt_text_command(of, optional_whole(id, p, "id")?, optional_whole(id, p, "page")?)?;
            }
            "window.checkDiagram" => self.check_diagram_command()?,
            "window.importRules" => self.import_rules_command()?,
            "window.showIssue" => {
                let issue = optional_whole(id, p, "issue")?.ok_or_else(|| bad(id, "missing `issue`"))?;
                self.show_issue_command(issue)?;
            }
            "window.ignoreIssue" => {
                let rule = flag(id, p, "rule")?.ok_or_else(|| bad(id, "missing `rule`"))?;
                let on = flag(id, p, "on")?.ok_or_else(|| bad(id, "missing `on`"))?;
                self.ignore_issue_command(rule, on)?;
            }
            "window.showIgnoredIssues" => self.show_ignored_command(flag(id, p, "on")?)?,
            "window.showFinding" => {
                let rule = text(id, p, "rule")?;
                let page = optional_whole(id, p, "page")?.ok_or_else(|| bad(id, "missing `page`"))?;
                let row = p.get("row").filter(|v| !v.is_null()).cloned();
                self.show_finding_command(rule, page, optional_whole(id, p, "shape")?, row)?;
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
