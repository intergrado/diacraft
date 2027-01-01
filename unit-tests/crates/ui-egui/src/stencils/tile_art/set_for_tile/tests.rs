use diacraft_engine::stencil::tile_cells;

use super::*;
use crate::answer::id_of;
use crate::stencils::{drawn, placed};

/// The handles that the tile of a set of dimensions pulls out are where they were once its picture is read, and so they are where one of the cells cannot be set.
#[test]
fn the_cells_set_for_a_tile_are_taken_back() {
    let master = "dimensioning-engineering.horizontal-baseline";
    let mut session = Session::new();
    session.execute("file.new", &json!({"units": "metric"})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let id = id_of(&session.execute("shape.drop", &json!({"master": master, "page": page, "x": 5.0, "y": 4.0})).unwrap(), "id").unwrap();
    let paths = |shown: &Scene| drawn(shown, &placed(shown, shown.get(id).unwrap(), false)).1;
    let as_dropped = |session: &Session| {
        let shown = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
        (paths(&shown), session.history().map(|history| history.undo_len()))
    };
    let was = as_dropped(&session);
    let shown = scene(&mut session, page, id, tile_cells(master)).unwrap();
    assert_eq!((was.0.len(), paths(&shown).len()), (5, 13));
    assert_eq!(as_dropped(&session), was);
    assert!(scene(&mut session, page, id, &[("Controls.Row_1", "Width*1.25"), ("Controls.Row_2", "Width*(")]).is_none());
    assert_eq!(as_dropped(&session), was, "after a formula that cannot be read");
    assert!(
        scene(&mut session, page, id, tile_cells("dimensioning-engineering.horizontal")).is_none(),
        "a single dimension has no picture of its own"
    );
}
