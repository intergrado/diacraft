//! The routing of the connectors of a drawing just read: those an import or an open makes a route for, and those that follow the ends another route moved.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::{GivenRoutes, Routing, route_after_within};
use crate::draw::label;
use crate::draw::{Problem, require_page};

/// What the routing of an import did on a page: the connectors tried, and how many of them were given a route.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Imported {
    pub attempted: usize,
    pub routed: usize,
}

/// **The routing of an import**: the connectors `forced` on page `page` are routed as `connector.reset` routes them (their ends placed where the engine's rule
/// puts them, the route makes, the cells that read the routes worked out again), within the `steps` left, which it takes its own off. The own label of a connector in `anchors`
/// is put where the file puts it along the new route, and not on the middle leg. The page is as it was where this refuses. The caller says how many connectors it may route: `forced` is
/// all of them, and none is left to a limit here.
pub(crate) fn route_imported(
    doc: &mut Document,
    page: u32,
    forced: &[u32],
    anchors: &HashMap<u32, label::Anchored>,
    steps: &mut u64,
) -> Result<Imported, Problem> {
    route_read(doc, page, forced, (anchors, &GivenRoutes::default()), steps)
}

/// [`route_imported`] for the connectors of a file that says the way some of them take (`given`).
pub(crate) fn route_given(doc: &mut Document, page: u32, forced: &[u32], given: &GivenRoutes, steps: &mut u64) -> Result<Imported, Problem> {
    route_read(doc, page, forced, (&HashMap::new(), given), steps)
}

/// Routes the connectors `forced` of a drawing just read, by what the file says of the places of their labels and of their corners.
fn route_read(
    doc: &mut Document,
    page: u32,
    forced: &[u32],
    (anchors, given): (&HashMap<u32, label::Anchored>, &GivenRoutes),
    steps: &mut u64,
) -> Result<Imported, Problem> {
    require_page(doc, page)?;
    // The drawing as the import found it: a clone shares what it holds, and it is what the ends that move are compared with.
    let before = doc.clone();
    let _snapshot = crate::drawiofile::room::snapshot(&before);
    let routing = Routing { steps, limit: forced.len(), strict: false, anchors: Some(anchors), follow: &[], given: Some(given) };
    match route_after_within(doc, &before, page, &[], &[], forced, routing) {
        Ok(done) => Ok(Imported { attempted: done.attempted, routed: done.routed }),
        Err(problem) => {
            *doc = before;
            Err(problem)
        }
    }
}

/// **The legs of a connector on a connector, after an import**: the connectors `ids` of page `page`, whose ends a route of the connector they are on may have moved, are
/// followed square from where they were in `read`, the drawing the reader made, to where their ends are now, their own labels put where the file puts them
/// (`anchors`), and the cells that read their routes worked out again, within the `steps` left, which it takes its own off. One whose ends did not move keeps its route, and so does one
/// on a locked layer. The page is as it was where this refuses.
pub(crate) fn follow_imported(
    doc: &mut Document,
    read: &Document,
    page: u32,
    ids: &[u32],
    anchors: &HashMap<u32, label::Anchored>,
    steps: &mut u64,
) -> Result<(), Problem> {
    require_page(doc, page)?;
    let was = doc.clone();
    let _snapshot = crate::drawiofile::room::snapshot(&was);
    let routing = Routing { steps, limit: ids.len(), strict: false, anchors: Some(anchors), follow: ids, given: None };
    match route_after_within(doc, read, page, &[], &[], &[], routing) {
        Ok(_) => Ok(()),
        Err(problem) => {
            *doc = was;
            Err(problem)
        }
    }
}
