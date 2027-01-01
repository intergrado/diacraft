//! The picture of a master whose tile shows more than its drop does: a set of dimensions, which has one line until its handles are pulled out (`tile_cells`).

use diacraft_engine::Session;
use serde_json::json;

use super::super::{Accents, Figure, accents};
use crate::edit::scene::Scene;

/// What `page` shows with the `cells` of the shape `id` set, for the picture of its tile alone; the session is as it was after it. `None` where there are none, or one cannot be set.
pub(in crate::stencils) fn scene(session: &mut Session, page: u32, id: u32, cells: &[(&str, &str)]) -> Option<Scene> {
    let mut done = 0_usize;
    for (cell, formula) in cells {
        if session.execute("sheet.set_cell", &json!({"page": page, "id": id, "cell": cell, "formula": formula})).is_err() {
            break;
        }
        done = done.saturating_add(1);
    }
    let is_whole = done > 0 && done == cells.len();
    let scene = session.document().filter(|_| is_whole).and_then(|doc| Scene::build_all(doc, page, session.revision()));
    for _ in 0..done {
        session.execute("edit.undo", &json!({})).ok()?;
    }
    scene
}

/// `figure`, which is what a drop gives and what is dragged, with `picture` as what its tile shows: its lines, in the box round them. The frame of a set that runs up the page is the one from before its
/// turn, and would put them beside the middle of the tile.
pub(in crate::stencils) fn shown_as(mut figure: Figure, picture: Option<Figure>) -> Figure {
    if let Some(picture) = picture {
        let pen = picture.accents.pen;
        figure.accents.simpler =
            accents::of_lines(picture.lines).map(|lines| Box::new(Figure { accents: Accents { pen, ..Accents::default() }, ..lines }));
    }
    figure
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/tile_art/set_for_tile/tests.rs"]
mod tests;
