//! What a save writes of a connector's route: the path it has in the model, or the file's own.

use std::sync::Arc;

use diacraft_doc::{Held, Shape, Sheet, route_row};

use super::super::{FrameChange, Node, Pair};
use super::into_connector;
use super::outline::{has_unsaid_flags, route_flags_changed};
use crate::index::FileRoute;
use crate::read::kept::no_path::{has_no_path, says_no_path};
use crate::write::WriteWork;
use crate::write::elements::own;
use crate::write::splice::shapes::route::{self, Route, draws_no_line, path_reads_back};

/// The route the save writes, the route the file holds, when it differs, and whether a connector's rows only spell the file's route another way.
type RouteChange = (Option<Route>, Option<FileRoute>, bool);

/// What a save does to the route of `pair`'s shape, which is a `connector` or not. `redrawn`: its frame is another between the same ends, or rows of it that are not compared here changed.
pub(in crate::write::changes::compare) fn route_change(
    pair: &Pair<'_>,
    (connector, redrawn): (bool, bool),
    frame: &FrameChange,
    work: &mut WriteWork,
) -> RouteChange {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // The file holds no route of a line.
    if pair.becomes_connector() {
        return (into_connector::route(&d.sheet, &pair.doc.outer, &mut work.cells_compared), None, false);
    }
    // The route is written in the page's coordinates (`svg:d`), so a connector whose ends moved (it was moved itself, or its glue was) has it written again
    // even when its own route, in its frame, is as it was (else a connector moved after a save would be drawn where it stood before).
    // **Rows that spell the route another way are no new route**: a connector no edit touched has its rows rebuilt in the
    // engine's form by a later rebuild of line jumps (a hop taken away, a point on a leg dropped), and writing that would draw it elsewhere (its `draw:line-skew` goes
    // with a route written anew). The ends being as they were, its rows are compared by the corners of the route on the page ([`route::corners`]).
    // **A change of the page's height is no edit of a connector**: it keeps `PinY`, so every shape and every connector end moves down the
    // page together and the route cells, which are measured from the page's bottom, stay as they are. The connector keeps its own path through it, shifted by what the page
    // grew (`plan.rs`, `apply_shape`: the file's path is a fixed distance from the page's top), so a route whose corners are the file's is no route to write. **And it is not
    // named again**: a connector whose rows and ends are as they were is routed by nothing, whatever the page's height did; a route the save kept for a hop
    // was said in the save that kept it, and a path with two subpaths, which reads as a route with a second `MoveTo`, is no hop and was never to be said.
    // **Rows in a frame of the connector's own draw another line in another frame**, though the rows and the ends are as they were (a width that was typed over): it is asked as rows that changed are.
    let rows_same = own::route_same_to_save(&b.sheet, &d.sheet, &mut work.cells_compared);
    let ends_moved = ends_moved(pair, frame);
    // **The route the file holds is what the model's is compared with, and that is not always the baseline's**: a save that kept the file's path (a hop, said) left the
    // model as the baseline and the file as it was, so a route that lost its hop is the baseline's by its corners and not the file's.
    let mut file_route = None;
    let flagged = connector && route_flags_changed(pair);
    let redrawn = redrawn || flagged;
    // **A connector that the file holds no path of opens with the route that its ends and their glue give it.** One whose glue is another now has the route it shows written, or the file would open
    // with the route of a free end.
    let reglued = connector && pair.glue.iter().any(Option::is_some) && has_no_path(b);
    let route = if !connector || (rows_same && !ends_moved && !redrawn && !reglued) {
        None
    } else if draws_no_line(&b.sheet) && draws_no_line(&d.sheet) {
        // It draws nothing and drew nothing: the file has no path of it to write or to keep.
        None
    } else if ends_moved || reglued {
        let route = moved_route(pair, &mut work.cells_compared);
        if matches!(route, Route::Unreadable) {
            file_route = file_route_of(pair, &mut work.cells_compared);
        }
        Some(route)
    } else {
        let held = file_route_of(pair, &mut work.cells_compared);
        let route = spelled_route(pair, held.as_ref(), (redrawn, flagged), &mut work.cells_compared);
        if matches!(route, Some(Route::Unreadable)) {
            file_route = held;
        }
        route
    };
    // A route the file cannot say (a hop) is not written either: the file's own path is kept.
    let respelled = connector && !rows_same && !ends_moved && matches!(route, None | Some(Route::Unreadable));
    (route, file_route, respelled)
}

/// **The rows of a route that the reader does not make of its path ride in DiaCraft's data**, as a new connector's do: a curve the router made, an arc, rows in a frame of the connector's own, a section
/// that fills, rows with a flag that was typed, now or before an earlier save. The path that is written is the line they draw.
///
/// **So do the rows of a route that the save does not write**, beside the path that the file has: a line jump, for which a path has no place. They are stamped with that path (`plan/shape.rs`), and
/// once the jump is gone the rows without it take their place, whose route is another spelling of the file's (`respelled`). Without them a read of the file would show no jump, or one over a line that
/// is gone.
///
/// **The place of the words rides beside the first path that a connector gets** ([`with_place_of_words`]).
pub(in crate::write::changes::compare) fn route_rows(
    pair: &Pair<'_>,
    (route, respelled): (Option<&Route>, bool),
    delta: Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<own::Tier2Delta> {
    if pair.becomes_connector() {
        return Some(into_connector::beside_the_element(pair.base.shape, &pair.doc.shape.sheet, delta));
    }
    let sheet = &pair.doc.shape.sheet;
    if !matches!(route, Some(Route::Path(_))) {
        let rides = (matches!(route, Some(Route::Unreadable)) || (respelled && other_jumps(pair, work))) && has_a_place_for_rows(pair);
        return if rides { Some(with_route(sheet, delta)) } else { delta };
    }
    let delta = if has_no_path(pair.base.shape) { with_place_of_words(sheet, delta) } else { delta };
    // A read of the path gives the route's section `NoFill` 1.
    let first = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0));
    let unfilled = first.is_none_or(|s| s.cells.get("NoFill").and_then(|c| c.value.as_ref()?.number()) == Some(1.0));
    if unfilled && path_reads_back(sheet, &pair.doc.outer) && !has_unsaid_flags(sheet) && !route_flags_changed(pair) {
        return delta;
    }
    Some(with_route(sheet, delta))
}

/// `delta` with the outlines of `sheet` among what DiaCraft's data gets.
fn with_route(sheet: &Sheet, delta: Option<own::Tier2Delta>) -> own::Tier2Delta {
    let mut carried = delta.unwrap_or_default();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        if !carried.sections.iter().any(|s| s.name == section.name && s.ix == section.ix) {
            carried.sections.push(Arc::clone(section));
        }
    }
    carried
}

/// `delta` with the pins of the label of `sheet` among what DiaCraft's data gets, changed since the open or not. A connector that its file holds no path of got them with its route when the file was opened,
/// and the read of one that has a path gives it none: its words would stand in the middle between its ends.
fn with_place_of_words(sheet: &Sheet, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    let height = route_row::words_in_box(sheet).then_some("TxtHeight");
    let pins: Vec<_> = ["TxtPinX", "TxtPinY"].into_iter().chain(height).filter_map(|name| sheet.cells.get_key_value(name)).collect();
    if pins.is_empty() {
        return delta;
    }
    let mut carried = delta.unwrap_or_default();
    for (name, cell) in pins {
        carried.cells.insert(name.clone(), cell.clone());
    }
    Some(carried)
}

/// Whether the rows of the connector draw other line jumps than those that the last save, or the file as it was read, had of it. The rows looked at are counted in `work`.
fn other_jumps(pair: &Pair<'_>, work: &mut WriteWork) -> bool {
    let mut of = |node: &Node<'_>| route::jumps(&node.shape.sheet, &node.outer, &mut work.cells_compared);
    of(pair.base).zip(of(pair.doc)).is_some_and(|(was, now)| !route::same_corners(&was, &now))
}

/// Whether DiaCraft's data may hold the rows of the connector: the file has a path that they stand beside. **A connector that the file gives no path has no place for them**: it is routed when the file is
/// opened, with its line jumps, and nothing of it is written for a jump that comes or goes.
fn has_a_place_for_rows(pair: &Pair<'_>) -> bool {
    let was = pair.base.shape;
    if has_no_path(was) {
        return false;
    }
    if pair.in_file || path_read(was).is_some() {
        return true;
    }
    // A save gave it the path: one of this session, or one with a record of no path that is true no more. The line between its ends that the reader gives a connector with no path is no route,
    // and a route that a save kept for a jump, with nothing in DiaCraft's data, says that there was no path to stamp it with.
    pair.held.kept_route(pair.base.id).is_none() && (held_of(was).iter().any(says_no_path) || route::is_routed(&was.sheet))
}

/// What the shape keeps of the element that it was read from.
fn held_of(shape: &Shape) -> &[Held] {
    shape.ext.get().map(|ext| ext.odf.held.as_slice()).unwrap_or_default()
}

/// The path of the element that the connector was read from.
fn path_read(shape: &Shape) -> Option<&str> {
    held_of(shape).iter().find_map(|held| held.attrs.get("svg:d"))
}

/// The route of a connector whose ends moved, or whose glue is another. **One that the file holds no path of has the line that it draws written without its line jumps**, as a new connector has, and its
/// rows ride beside it: there is no path of the file's to keep, and the route that it got when the file was opened was one between other ends.
fn moved_route(pair: &Pair<'_>, steps: &mut u64) -> Route {
    let route = doc_route(pair, steps);
    if matches!(route, Route::Unreadable) && has_no_path(pair.base.shape) {
        return route::without_hops(&pair.doc.shape.sheet, &pair.doc.outer, steps).map_or(Route::Unreadable, Route::Path);
    }
    route
}

/// The route a connector has in the model, on the page, or [`Route::Unreadable`] ([`route::in_model`]). The rows looked at are counted in `steps`.
fn doc_route(pair: &Pair<'_>, steps: &mut u64) -> Route {
    route::in_model(&pair.doc.shape.sheet, &pair.doc.outer, steps).map_or(Route::Unreadable, Route::Path)
}

/// Whether the ends of a connector are elsewhere on the page than the baseline had them: its own cells, or those of a group around it, moved them. **A change of the
/// page's height moves none** (the ends are in the model's measure, up from the page's bottom, and a height edit keeps `PinY`): the frame is `Ends` for it all the same, to
/// have the ends written against the new height, and this is what tells the two apart.
fn ends_moved(pair: &Pair<'_>, frame: &FrameChange) -> bool {
    let FrameChange::Ends(now) = frame else { return false };
    own::ends(&pair.base.shape.sheet, &pair.base.outer).is_none_or(|was| !own::same_ends(&was, now))
}

/// The route the **file** holds of the connector, **in the page as this save leaves it**: the one the index kept when a save kept the file's path
/// ([`PageShapes::kept_route`]) or the read found beside other rows, else the baseline's (the file as it was read, or the model as a save wrote its route). `None` for a route that has no corners (a curve, a route
/// that is no path). The rows looked at are counted in `steps`.
///
/// **Its line jumps are those that the path draws.** The rows of DiaCraft's data beside a path may have others: when those go, they go from the data, and the path stays.
///
/// **The corners are the same whatever the page's height does**, and so are the line jumps: the file's path is a fixed distance from the page's top, and a save that changes the
/// height shifts every path it keeps by the change (`plan.rs`, `apply_shape`), so the corners, which are measured from the page's bottom, are where
/// they were. The page's width needs no care either: `svg:x` is from the left edge.
fn file_route_of(pair: &Pair<'_>, steps: &mut u64) -> Option<FileRoute> {
    pair.held.kept_route(pair.base.id).or_else(|| {
        let (sheet, outer) = (&pair.base.shape.sheet, &pair.base.outer);
        Some(FileRoute { corners: route::corners(sheet, outer, steps)?, jumps: route::jumps(sheet, outer, steps)? })
    })
}

/// What a connector whose ends are as they were makes of its route, when its rows or its frame differ between the models (a connector whose rows are the baseline's in the same frame is no concern of
/// this: its path is the file's, whatever the page's height did, [`classify`]): **nothing** when the corners of its route on the page are the same as those of the route the file
/// holds, `file` (the rows are the engine's spelling of the file's route, or the route without a hop it had), unless the model's route has a hop now, which the `.odg` has no
/// place for: that is said, and the file's own path is kept ([`Route::Unreadable`]). A route whose corners differ, or of which either side has none (a curve, a route
/// that is no path), is the model's route as it stands, and so is one whose line jumps are not the file's: a hop that went with the line it jumped. **So is a `redrawn` one whose rows the reader does not make of the path**, and one of a flag that changed (`flagged`): they are carried beside
/// it, and are stamped with the path that is written. The rows looked at are counted in `steps`.
fn spelled_route(pair: &Pair<'_>, file: Option<&FileRoute>, (redrawn, flagged): (bool, bool), steps: &mut u64) -> Option<Route> {
    let route = doc_route(pair, steps);
    let (sheet, outer) = (&pair.doc.shape.sheet, &pair.doc.outer);
    let rows_beside = redrawn && matches!(route, Route::Path(_)) && (flagged || !path_reads_back(sheet, outer));
    match (file, route::corners(sheet, outer, steps)) {
        // **A route whose line jumps changed is a new route**: the file's path and rows still draw the hop over a line that is gone, or none where one is now. It is written anew, path and rows,
        // when it can be; a hop it cannot write keeps the file's path, said. A file that draws no jump of the connector is as it was once the hop is gone.
        (Some(was), Some(now)) if !rows_beside && route::same_corners(&was.corners, &now) => {
            let other_jumps = route::jumps(sheet, outer, steps).is_none_or(|now| !route::same_corners(&was.jumps, &now));
            (other_jumps || matches!(route, Route::Unreadable)).then_some(route)
        }
        _ => Some(route),
    }
}
