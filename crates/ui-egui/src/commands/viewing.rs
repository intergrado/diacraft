//! The window commands of the view: zoom, pan, the page breaks, AutoConnect and the grid and ruler dialogs.

use diacraft_engine::doc::WindowFlags;
use diacraft_engine::{Result, shown};
use serde_json::{Map, Value, json};

use super::{UiCommand, bad, flag, number, text};
use crate::app::DiacraftApp;
use crate::canvas::view::{self, TOP_FLOOR, View};
use crate::window::drawing_views::fit_of;

/// Zoom and Fit Page.
pub(super) const ZOOM_ROWS: &[UiCommand] = &[
    UiCommand { id: "view.zoomIn", label: "Zoom In", menu: &["View"], shortcut: Some("Cmd+="), params: "none" },
    UiCommand { id: "view.zoomOut", label: "Zoom Out", menu: &["View"], shortcut: Some("Cmd+-"), params: "none" },
    UiCommand {
        id: "view.zoom",
        label: "Zoom",
        menu: &["View"],
        shortcut: None,
        params: "percent: number, the zoom in percent from 1 to the page's top, at least 1000. A number past either end stops there; x: number, a screen x to zoom about (optional); y: number, a screen y to zoom about (optional, with x)",
    },
    UiCommand { id: "view.fitPage", label: "Fit Page to Window", menu: &["View"], shortcut: None, params: "none" },
];

/// Page Width and Page Breaks.
pub(super) const PAGE_WIDTH_ROWS: &[UiCommand] = &[
    UiCommand { id: "view.fitWidth", label: "Page Width", menu: &["View"], shortcut: None, params: "none" },
    UiCommand {
        id: "view.pageBreaks",
        label: "Page Breaks",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the box is toggled (View, Show, Page Breaks). It is the box of the window in front. From the first window it is one `page_breaks.set`, which a save keeps and which is no undo step. On draws the lines where the page passes the printer paper",
    },
];

/// The Zoom and Ruler & Grid dialogs.
pub(super) const VIEW_DIALOG_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.zoomDialog",
        label: "Zoom",
        menu: &["View", "Zoom"],
        shortcut: None,
        params: "close: pass true to close the Zoom dialog without changing the zoom. Otherwise it opens at the current zoom. (OK runs `view.zoom` for a listed percentage or a typed one, \
                 `view.fitWidth` for Page width and `view.fitPage` for Whole page, and Cancel changes nothing)",
    },
    UiCommand {
        id: "window.rulerGrid",
        label: "Ruler & Grid",
        menu: &["View", "Show"],
        shortcut: None,
        params: "close: true to close the Ruler & Grid dialog without sending anything, and without it the dialog opens on the page on \
                 view with what its cells say, per axis. OK sends one `page.ruler_grid` with the fields that were changed, and none \
                 when nothing was. A value out of range is refused in words with the dialog left open. Cancel and Escape send nothing",
    },
];

/// Pan, the view settings, AutoConnect and Snap & Glue.
pub(super) const VIEW_SETTING_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "view.pan",
        label: "Pan",
        menu: &["View"],
        shortcut: None,
        params: "dx: number, points to move the page to the right; dy: number, points to move it down",
    },
    UiCommand {
        id: "view.grid",
        label: "Grid",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the grid is toggled. It is the box of the window in front",
    },
    UiCommand {
        id: "view.rulers",
        label: "Ruler",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the rulers are toggled. It is the box of the window in front",
    },
    UiCommand {
        id: "view.guides",
        label: "Guides",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the guides are toggled. It is the box of the window in front",
    },
    UiCommand {
        id: "view.connectionPoints",
        label: "Connection Points",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "on: true or false, and without it the connection points are toggled. It is the box of the window in front. On, the connection points \
                 of the shapes in view are marked whatever the tool. Off, they are marked only while the Connector tool is on or a connector's end is dragged",
    },
    UiCommand {
        id: "view.autoConnect",
        label: "AutoConnect",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "on: true or false, and without it the box is toggled (View, Visual Aids, AutoConnect: the drawing's own setting, one `autoconnect.set` which a save keeps, and on means \
                 the pointer resting on a shape shows its four arrows). Refused while the program-wide setting is off",
    },
    UiCommand {
        id: "window.enableAutoConnect",
        label: "Enable AutoConnect",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is toggled (File, Options, Advanced, Enable AutoConnect: the program-wide setting, on at first and kept with your settings, and off means no \
                 drawing shows arrows and the View box is greyed out)",
    },
    UiCommand {
        id: "window.transitions",
        label: "Enable Transitions",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off. On, shapes glide to their new places when a person runs a layout, Align or Distribute, and the view glides when it is moved \
                 in the Pan & Zoom pane. The drawing changes at once either way, and a program's commands never glide. One of the person's settings, on at first. The system's wish for less motion wins over it",
    },
    UiCommand {
        id: "window.drawingAids",
        label: "Drawing Aids",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "on: true or false, and without it the setting is toggled (Snap & Glue, Drawing aids: the person's setting, on at first and kept with your settings, and no part of the drawing. While \
                 Snap is on, a line or arc drawn within 12 pixels of one of eight directions from its start is pulled onto it, and a rectangle or ellipse onto a diagonal)",
    },
    UiCommand {
        id: "window.zoomWithWheel",
        label: "Zoom with the mouse wheel",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off (File, Options, Advanced, Zoom with the mouse wheel). One of the person's settings, off at first and \
                 kept with them. On, the mouse wheel alone or with Shift zooms about the pointer, Ctrl with the wheel scrolls up and down, and Ctrl and Shift with the wheel scrolls across. A touchpad's \
                 two-finger scroll is not the wheel where the system tells them apart, and counts as the wheel where it does not",
    },
    UiCommand {
        id: "window.snapGlue",
        label: "Snap & Glue",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "tab: text, General or Advanced: the Snap & Glue dialog opens on it with the document's settings and the person's snap strengths (OK sends one `snap.set` with what was changed, the options and the six \
                 snap strengths); close: true to close the dialog without sending anything",
    },
];

impl DiacraftApp {
    /// Whether the view command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn view_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            "view.zoomIn" | "view.zoomOut" | "view.zoom" | "view.fitPage" | "view.fitWidth" | "window.zoomDialog" | "view.pan" => {
                self.drawing_verdict()
            }
            // The dialog sends `snap.set`, which needs a document.
            "window.snapGlue" => self.command_enabled("snap.set"),
            // The Ruler & Grid dialog sends `page.ruler_grid`, which needs a document ("a drawing page is open").
            "window.rulerGrid" => self.command_enabled("page.ruler_grid"),
            "view.pageBreaks" => self.command_enabled("page_breaks.set"),
            "view.autoConnect" => {
                if !self.enable_autoconnect() {
                    Err("AutoConnect is turned off for the program (File, Options, Advanced, Enable AutoConnect)".to_owned())
                } else {
                    self.command_enabled("autoconnect.set")
                }
            }
            _ => return None,
        })
    }

    /// Runs the view command `id`; `None` for an id of another area.
    pub(super) fn view_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "view.zoomIn" => self.zoom_step(true),
            "view.zoomOut" => self.zoom_step(false),
            "view.zoom" => {
                let percent = number(id, p, "percent")?.ok_or_else(|| bad(id, "missing `percent`"))?;
                let (x, y) = (number(id, p, "x")?, number(id, p, "y")?);
                let anchor = match (x, y) {
                    (Some(x), Some(y)) => Some(egui::pos2(x as f32, y as f32)),
                    (None, None) => None,
                    _ => return Err(bad(id, "`x` and `y` go together")),
                };
                self.zoom_to(percent / 100.0, anchor);
            }
            "view.fitPage" => self.fit(false),
            "view.fitWidth" => self.fit(true),
            "window.zoomDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_zoom_dialog();
                } else {
                    self.open_zoom_dialog();
                }
            }
            "window.rulerGrid" => self.ruler_grid_command(id, p)?,
            "view.pan" => {
                let (dx, dy) = (number(id, p, "dx")?.unwrap_or(0.0), number(id, p, "dy")?.unwrap_or(0.0));
                self.with_view(|v, _| v.pan_by(egui::vec2(dx as f32, dy as f32)));
            }
            // The View settings are the drawing's: the box turned is shown, and written into the drawing by `window.settings.set` (`window_settings.rs`).
            "view.grid" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_grid);
                self.turn_view_settings(WindowFlags { grid: Some(on), ..WindowFlags::default() });
            }
            "view.rulers" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_rulers);
                self.turn_view_settings(WindowFlags { rulers: Some(on), ..WindowFlags::default() });
            }
            "view.guides" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_guides);
                self.turn_view_settings(WindowFlags { guides: Some(on), ..WindowFlags::default() });
            }
            "view.connectionPoints" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.ui.show_connection_points);
                self.turn_view_settings(WindowFlags { connection_points: Some(on), ..WindowFlags::default() });
            }
            // The drawing's own box (`autoconnect.set`: a change a save keeps and no undo step) and the program-wide switch over it.
            "view.autoConnect" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.autoconnect_box());
                self.execute("autoconnect.set", &json!({ "on": on }))?;
            }
            "window.enableAutoConnect" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.enable_autoconnect());
                self.set_enable_autoconnect(on);
            }
            "window.transitions" => self.set_transitions(flag(id, p, "on")?.unwrap_or(!self.transitions())),
            "window.drawingAids" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.drawing_aids());
                self.set_drawing_aids(on);
            }
            "window.zoomWithWheel" => {
                let on = flag(id, p, "on")?.unwrap_or(!self.zoom_with_wheel());
                self.set_zoom_with_wheel(on);
            }
            "window.snapGlue" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_snap_dialog();
                } else {
                    let name = text(id, p, "tab")?;
                    let tab = crate::dialogs::snap::SnapTab::from_name(name)
                        .ok_or_else(|| bad(id, format!("no tab `{}`; the tabs are: General, Advanced", shown(name, 32))))?;
                    self.open_snap_dialog(tab)?;
                }
            }
            "view.pageBreaks" => self.window_page_breaks(flag(id, p, "on")?)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// View, Show's launcher (`window.rulerGrid {close?}`): opens the Ruler & Grid dialog, or closes it.
    fn ruler_grid_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_ruler_grid();
            Ok(())
        } else {
            self.open_ruler_grid()
        }
    }

    pub(crate) fn view_area(&self) -> egui::Rect {
        self.ui.canvas_rect.unwrap_or_else(fallback_area)
    }

    /// Changes the current page's view with `f`, which is given the view and the drawing area. A page with no view yet
    /// starts from Fit.
    pub(crate) fn with_view(&mut self, f: impl FnOnce(&mut View, egui::Rect)) {
        let Some(page) = self.current_page() else { return };
        let area = self.view_area();
        let size = self.current_page_size();
        let whole = self.whole_view(page, area, size);
        let view = self.ui.views.entry(page).or_insert(whole);
        f(view, area);
    }

    /// The zoom of the current page, as a fraction.
    pub fn zoom(&self) -> f64 {
        self.ui.page.and_then(|p| self.ui.views.get(&p)).map_or(1.0, |v| v.zoom)
    }

    /// Zooms the current page to `zoom` about `anchor`, else the middle of the drawing area; the view holds it to 1% and the page's top (`View::zoom_about`).
    pub(crate) fn zoom_to(&mut self, zoom: f64, anchor: Option<egui::Pos2>) {
        self.with_view(|v, area| v.zoom_about(area, anchor.unwrap_or(area.center()), zoom));
    }

    /// The zoom keys (`view.zoomIn`, `view.zoomOut`): the next preset at least a quarter away, about the middle of the drawing area.
    fn zoom_step(&mut self, up: bool) {
        let (zoom, top) = self.ui.page.and_then(|p| self.ui.views.get(&p)).map_or((1.0, TOP_FLOOR), |v| (v.zoom, v.top));
        self.zoom_to(view::key_step(zoom, up, top), None);
    }

    /// Fit Page and Page Width, keeping the page's top the view had.
    ///
    /// In the window of a group the box round the members, as they are now, takes the place of the page (`window/drawing_views/group_view.rs`).
    pub(crate) fn fit(&mut self, width: bool) {
        let group = if self.fit_to_the_group() { self.ui.drawing_views.shown_group() } else { None };
        let size = self.current_page_size();
        self.with_view(|v, area| {
            let top = v.top;
            *v = fit_of(group, area, size, width);
            v.top = v.top.max(top);
        });
    }
}

/// The rectangle the zoom and fit commands work in before the window has drawn a frame to say how big the drawing area is.
fn fallback_area() -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0))
}
