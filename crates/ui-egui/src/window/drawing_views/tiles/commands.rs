//! The commands that put the windows together and take them apart: Arrange All, Cascade, Maximize Window and Restore Window.

use diacraft_engine::{EngineError, Result};
use egui::{Rect, Vec2, vec2};
use serde_json::{Map, Value};

use super::{Layout, Tiles, Tiling};
use crate::app::DiacraftApp;
use crate::canvas::grid::RULER_THICKNESS;
use crate::window::page_tabs::ROW_H;

impl DiacraftApp {
    /// Whether one of the four commands can run now, and if not why.
    pub(crate) fn tiles_verdict(&self, id: &str) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        if id == "window.maximizeView" && !self.drawings.tiles.is_on() {
            return Err("the window in front fills the drawing area".to_owned());
        }
        if id == "window.restoreView" && (self.drawings.tiles.large_from.is_none() || self.all_tabs().len() < 2) {
            return Err("no window was made large".to_owned());
        }
        // With one window the two others change nothing.
        Ok(())
    }

    /// Runs one of the four commands.
    pub(crate) fn run_tiles_command(&mut self, id: &str, params: &Map<String, Value>) -> Result<()> {
        // The text box that is open is sent, as the other commands on windows send it.
        self.commit_pending_text();
        match id {
            "window.maximizeView" => {
                if params.get("view").is_some_and(|view| !view.is_null()) {
                    self.run_view_command("window.showView", params)?;
                }
                let tiles = &mut self.drawings.tiles;
                let stood = tiles.tiling.zip(Some(tiles.layout.clone()));
                self.end_tiling();
                self.drawings.tiles.large_from = stood;
            }
            "window.restoreView" => {
                if let Some((tiling, layout)) = self.drawings.tiles.large_from.take() {
                    self.stand(tiling, layout);
                }
            }
            "window.cascade" => self.put_together(Tiling::Cascade),
            _ => self.put_together(tiling_param(id, params)?),
        }
        Ok(())
    }

    /// Puts the windows together, each at its first place. One window alone stays as it is.
    fn put_together(&mut self, tiling: Tiling) {
        if self.all_tabs().len() > 1 {
            self.stand(tiling, Layout::default());
        }
    }

    /// Has the windows stand as `tiling` says, those that `layout` knows at the places they had there.
    fn stand(&mut self, tiling: Tiling, layout: Layout) {
        // Before the first frame no area is known: the frame gives the places then.
        let room = self.drawings.tiles.room().or_else(|| {
            let rulers = if self.ui.show_rulers { RULER_THICKNESS } else { 0.0 };
            // The room is the drawing area with its rulers, the column of its right scroll bar and the row of page tabs below it.
            let bar = self.ui.scroll.thickness();
            let room = |area: Rect| Rect::from_min_max(area.min - Vec2::splat(rulers), area.max + vec2(bar, ROW_H));
            self.ui.canvas_rect.map(room)
        });
        self.drawings.tiles = Tiles { tiling: Some(tiling), layout, room, strip: self.drawings.tiles.strip, ..Tiles::default() };
        self.give_areas();
    }
}

/// The way of standing that `window.arrangeAll` names: side by side when it names none.
fn tiling_param(cmd: &str, params: &Map<String, Value>) -> Result<Tiling> {
    let known = [Tiling::SideBySide, Tiling::Stacked];
    match params.get("tiling") {
        None | Some(Value::Null) => Ok(Tiling::SideBySide),
        Some(word) => known
            .into_iter()
            .find(|tiling| word.as_str() == Some(tiling.word()))
            .ok_or_else(|| EngineError::BadParams { cmd: cmd.to_owned(), msg: "`tiling` must be side_by_side or stacked".to_owned() }),
    }
}
