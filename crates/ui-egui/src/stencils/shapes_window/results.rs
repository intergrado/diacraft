//! What the pane shows of the results of a search: each heading's first four shapes, or every one once More results was pressed.

use diacraft_engine::EngineError;
use diacraft_engine::stencil::store::{LoadState, rows};
use diacraft_i18n::{reason, tl};
use egui::Ui;
use serde_json::json;

use super::{Section, gallery_message, sections};
use crate::app::DiacraftApp;
use crate::stencils::{self, Found, Kind, Presses, StencilInfo};
use crate::window::theme::Tokens;

/// The results a heading of the search results shows at first; one press of More results shows every match.
const SHOWN_AT_FIRST: usize = 4;

impl DiacraftApp {
    /// The runs of masters shown of `stencil`: of the results of a search, what each heading shows; of any other stencil, the masters whose names hold `query` (lower case).
    pub(super) fn gallery_sections<'a>(&self, stencil: &'a StencilInfo, query: &str) -> Vec<Section<'a>> {
        match &self.ui.stencils.search {
            Some(found) if stencil.kind == Kind::Search => shown_results(stencil, &found.more),
            _ => sections(stencil, query),
        }
    }

    /// What `stencil.search` finds for `words`, as Shape search says to take them.
    pub(super) fn found_shapes(&mut self, words: &str) -> diacraft_engine::Result<Found> {
        let mode = if self.ui.stencils.search_any { "any" } else { "all" };
        let answer = self.execute("stencil.search", &json!({"text": words, "mode": mode}))?;
        stencils::parse_search(&answer)
            .ok_or_else(|| EngineError::Internal { cmd: "shapes.search".to_owned(), msg: "the search answered no results".to_owned() })
    }

    /// A search that was made before the list of every stencil's shapes had come is made again once it is here. The words in the box, the place of the gallery and what More
    /// results showed stay as they are.
    pub(crate) fn finish_shape_search(&mut self) {
        if !rows::are_here() {
            return;
        }
        let Some(text) = self.ui.stencils.search.as_ref().filter(|found| found.lacks_rows).map(|found| found.text.clone()) else { return };
        let found = self.found_shapes(&text);
        let Some(held) = self.ui.stencils.search.as_mut() else { return };
        match found {
            Ok(found) => *held = Found { more: std::mem::take(&mut held.more), ..found },
            // Refused: what was found stays, and is not asked for in every frame.
            Err(_) => held.lacks_rows = false,
        }
        self.ui.stencils.forget_list();
    }

    /// Under the results of a search that lacks the other stencils: that they are being searched, or why they were not, with **Try Again**. → whether it lacks them.
    pub(super) fn rest_of_search(&mut self, ui: &mut Ui, t: &Tokens, width: f32) -> bool {
        if !self.ui.stencils.search.as_ref().is_some_and(|found| found.lacks_rows) {
            return false;
        }
        if let LoadState::Failed(failure) = rows::state() {
            gallery_message(ui, width, &reason(&failure.to_string()), t);
            self.note("shapes.failed", ui.min_rect(), true);
            ui.add_space(8.0);
            self.try_again(ui, rows::ID);
        } else {
            gallery_message(ui, width, tl!("Searching the other stencils…"), t);
            self.note("shapes.searching", ui.min_rect(), true);
        }
        ui.add_space(6.0);
        true
    }
}

/// The runs of the results `stencil` after the presses of More results in `presses`: a run for each heading, holding the shapes it shows.
pub(crate) fn shown_results<'a>(stencil: &'a StencilInfo, presses: &Presses) -> Vec<Section<'a>> {
    let mut parts = sections(stencil, "");
    fold_results(&mut parts, presses);
    parts
}

/// Cuts each run of the search results to the results its heading shows after the presses of More results in `presses` (by stencil id), and notes on a run that holds more that
/// More results stands under it.
pub(super) fn fold_results(parts: &mut [Section<'_>], presses: &Presses) {
    for part in parts {
        let Some(home) = part.masters.first().copied().and_then(|m| m.home.as_ref()) else { continue };
        let shown = shown_of(part.masters.len(), presses.get(&home.id).copied().unwrap_or(0));
        if shown < part.masters.len() {
            part.masters.truncate(shown);
            part.more = Some(home.id.as_str());
        }
    }
}

/// How many of the `held` results of a heading show after `presses` presses of More results: four, then all of them.
pub(super) fn shown_of(held: usize, presses: u8) -> usize {
    match presses {
        0 => held.min(SHOWN_AT_FIRST),
        _ => held,
    }
}
