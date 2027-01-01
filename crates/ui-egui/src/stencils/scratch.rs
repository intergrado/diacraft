//! A session that is only for drawing the tiles of one stencil: it has the stencil open and a drawing of its own that each master is dropped on.

use diacraft_engine::Session;
use diacraft_engine::draw;
use diacraft_engine::stencil::Units;
use diacraft_engine::template::system_units;
use egui::ColorImage;
use serde_json::json;

use super::picture_tile::picture_in;
use super::{Figure, MasterInfo, figure_in, runs_report};
use crate::answer::id_of;

/// A session that is only for drawing the tiles of one stencil: it has the stencil open and a drawing of its own that each master is dropped on. **A stencil is taken as the window's session
/// holds it** (a stencil file or a bundled one), and a file is read once, when it is opened. A bundled stencil the window's session does not hold is read into such a session beside the window's
/// thread (`tile_reads.rs`), and the window's session then keeps the model aside. The person's drawing is never used for this.
pub struct Scratch {
    session: Session,
    /// What the scratch session calls the stencil.
    stencil: String,
    /// What the window keeps this session under ([`bundled_held_as`] for a bundled stencil, the stencil's id for a file).
    held: String,
}

impl Scratch {
    /// A session with the stencil file `id` open, as `from`, the window's session, has it open: **its model is taken and the file is not read again** (it was read and
    /// parsed when it was opened, under the roots of the request that opened it, and nothing of the path is looked at now), or `None` when `from` has no stencil file of that id (it was
    /// closed) or no more fit.
    pub fn open_file(id: &str, from: &Session) -> Option<Scratch> {
        let mut session = Session::new();
        session.adopt_file(from, id).then(|| Scratch { session, stencil: id.to_owned(), held: id.to_owned() })
    }

    /// A session with the bundled stencil `id` open (it has no file, and is named by its id), or `None` when `id` is none of them or it cannot be opened. **Where `from`, the
    /// window's session, has it open, its model is taken and nothing is read again**, so that a large stencil is not held twice; else the bytes the program holds are read,
    /// as `stencil.open` reads them.
    pub fn open_bundled(id: &str, from: &Session) -> Option<Scratch> {
        Scratch::open_bundled_in(id, from, system_units())
    }

    /// [`Scratch::open_bundled`] with a drawing of `units`: a bundled stencil holds a form of each master for either system, and a drop takes the one of its page.
    pub(super) fn open_bundled_in(id: &str, from: &Session, units: Units) -> Option<Scratch> {
        let row = diacraft_engine::stencil::bundled_rows::find(id)?;
        let mut session = Session::new();
        // The drawing comes first: a new one closes a bundled stencil, as it closes a built-in one.
        session.execute("file.new", &json!({"units": units.word()})).ok()?;
        if !session.adopt_bundled(from, row.id) {
            session.execute("stencil.open", &json!({"id": row.id})).ok()?;
        }
        Some(Scratch { session, stencil: row.id.to_owned(), held: bundled_held_as(row.id, units) })
    }

    /// The session, which holds the stencil's model: what the window keeps aside of a stencil that was read for its tiles.
    pub(super) fn holds(&self) -> &Session {
        &self.session
    }

    /// What the window keeps this session under.
    pub(super) fn held_as(&self) -> &str {
        &self.held
    }

    /// The figure of `master` of the stencil.
    pub fn figure(&mut self, master: &MasterInfo) -> Option<Figure> {
        figure_in(&mut self.session, Some(&self.stencil), master, &json!({}))
    }

    /// The picture of `master` of the stencil, which is a file's, as a page draws it.
    pub(super) fn picture(&mut self, master: &MasterInfo) -> Option<ColorImage> {
        picture_in(&mut self.session, &self.stencil, master)
    }
}

/// Drops `master` for its tile on the blank drawing of `session`, centred 5 inches from the left and 4 from the bottom of page `page`; `stencil` is the stencil file's id in that session,
/// for a master of one. → the shape's `ID`, or `None` where nothing can be made of it. A connector's master whose own path is level or upright shows that path and not the route a drop on a
/// page gives it, which would step where the line is long; a slanted one shows that route ([`draw::drop_for_picture`]).
pub(super) fn dropped_for_tile(session: &mut Session, stencil: Option<&str>, master: &MasterInfo, page: u32) -> Option<u32> {
    // A connector's master alone is looked up here, to learn whether its drop routes it: the command of any other drop looks its master up itself, and a tile costs one lookup.
    let connector = (stencil.is_none() && master.one_d).then(|| diacraft_engine::stencil::find_master(&master.id)).flatten();
    if let Some(spec) = connector.filter(|spec| draw::routes_on_drop(spec)) {
        let dropped = session.edit("Tile", |doc| draw::drop_for_picture(doc, page, spec, None, (5.0, 4.0)).map_err(|e| e.into_engine("shape.drop")));
        return dropped.ok().map(|info| info.id);
    }
    let mut params = json!({"master": master.id, "page": page, "x": 5.0, "y": 4.0});
    if let (Some(stencil), Some(map)) = (stencil, params.as_object_mut()) {
        map.insert("stencil".to_owned(), json!(stencil));
    }
    // A report master places no shape of its own: its tile is its own figure, placed as a master is, and its report is never run for it.
    let report_master = stencil.is_none() && runs_report(master);
    let dropped = if report_master { Err(None) } else { session.execute("shape.drop", &params).map_err(Some) };
    match dropped {
        Ok(dropped) => id_of(&dropped, "id"),
        // A built-in master whose drop on a bare page is refused (a Separator, which only splits a phase), and a report master, are drawn as
        // their own shape, placed as a master is.
        Err(_) if stencil.is_none() => {
            let spec = diacraft_engine::stencil::find_master(&master.id)?;
            session.edit("Tile", |doc| draw::drop_shape(doc, page, spec, 5.0, 4.0).map_err(|e| e.into_engine("shape.drop"))).ok().map(|info| info.id)
        }
        Err(_) => None,
    }
}

/// What the window keeps the scratch session of the bundled stencil `id` under: it has one for each system of units that was asked for, as its drawing takes the form of
/// a master for one system.
pub(super) fn bundled_held_as(id: &str, units: Units) -> String {
    format!("{id}\u{2}{}", units.word())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/scratch/tests.rs"]
mod tests;
