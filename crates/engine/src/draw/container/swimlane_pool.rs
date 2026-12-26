//! A pool made whole, with every lane it has: the frame, the list of lanes and the lanes, tied to each other, as shapes that are not on a page yet. The drop of a pool makes one with one lane,
//! and an importer one with the lanes its file gives, whose places are known before anything is drawn.
//!
//! The frame is the box of its list and a strip for the pool's name at the first side of it: the left for lanes that lie across the page, the top for lanes that stand side by side. A lane has no
//! line between its label and its contents.

use diacraft_doc::{CellAddr, Document, RowKey, Shape, SheetRef};

use super::lists::{Dir, Role, Screen, role};
use super::page::Page;
use super::settings::{BAND_INCHES, POOL_STRIP_INCHES};
use super::swimlane::{Created, LANE_MARGIN_INCHES, POOL_LANE_LABEL, PoolCreate, create_pool, lane_side, part, set_ties};
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, MEMBERS, Ties};
use crate::draw::{Problem, Reader, require_shape};
use crate::stencil::container::Side;
use crate::stencil::swimlane::{MAIN_POOL, MULTI_INSTANCE, pool_frame_shape, pool_lane_shape, pool_list_shape};

/// The text of a pool that is new, the Pool master's.
pub(crate) const POOL_LABEL: &str = "Pool";

/// The shapes a pool has beside its lanes: the frame and the list.
const PARTS: u32 = 2;

/// A pool to make. Every length is in drawing units, y up.
#[derive(Clone, Debug)]
pub(crate) struct Pool<'a> {
    /// How the lanes lie: one under the next, or side by side.
    pub(crate) dir: Dir,
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    /// How thick the strip of the pool's name is.
    pub(crate) strip: f64,
    pub(crate) name: &'a str,
    /// The label of each lane and how thick it is, the first one first.
    pub(crate) lanes: Vec<(&'a str, f64)>,
    /// The drawing units to a paper inch.
    pub(crate) inch: f64,
}

/// A part of a pool that has a menu of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PoolPart {
    Frame,
    Lane,
}

/// What the shape `id` of `page` is of a BPMN pool: by the role it has in a structure, and by the Shape Data that a pool's lane and a pool's frame hold and no part of a cross-functional flowchart
/// does. `None` for any other shape. The page is read only for a shape that holds such a row.
pub(crate) fn part_of(doc: &Document, page: u32, id: u32) -> Option<PoolPart> {
    let at = require_shape(doc, page, id).ok()?;
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at.clone()));
    let holds = |row: &str| reader.is_set(&sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"));
    let (lane, frame) = (holds(MULTI_INSTANCE), holds(MAIN_POOL));
    if !lane && !frame {
        return None;
    }
    let (_, group) = at.path.split_last()?;
    let p = Page::read_in(doc, page, group).ok()?;
    match role(&p, id).ok()? {
        Role::Lane if lane => Some(PoolPart::Lane),
        Role::Frame if frame => Some(PoolPart::Frame),
        _ => None,
    }
}

/// Makes on `page` the pool a drop of the Pool master makes, with the master's texts and one lane, at the back of the page. Its top left corner is `corner` and its width and
/// height are `size`, in drawing units; `inch` and `above` are [`PoolCreate`]'s. The drop and the BPMN Diagram template both make their pool here.
pub(crate) fn create_as_dropped(
    doc: &mut Document,
    page: u32,
    (left, top): (f64, f64),
    (width, height): (f64, f64),
    inch: f64,
    above: u32,
) -> Result<Created, Problem> {
    create_pool(doc, page, PoolCreate { left, top, width, height, inch, name: POOL_LABEL, lane_label: POOL_LANE_LABEL, above })
}

/// The shapes of `pool` with the `ID`s from `first` on, the hindmost first. `None` when there are not so many `ID`s.
pub(crate) fn shapes(pool: &Pool<'_>, first: u32) -> Option<(Vec<Shape>, Created)> {
    let lane_list = first.checked_add(1)?;
    let lane_ids: Vec<u32> = (0..pool.lanes.len()).map(|at| first.checked_add(PARTS)?.checked_add(u32::try_from(at).ok()?)).collect::<Option<_>>()?;
    let whole = Screen { l: pool.left, t: -pool.top, r: pool.left + pool.width, b: pool.height - pool.top };
    let lanes_box = match pool.dir {
        Dir::Down => Screen { l: whole.l + pool.strip, ..whole },
        Dir::Across => Screen { t: whole.t + pool.strip, ..whole },
    };
    let (side, k) = (lane_side(pool.dir), pool.inch);
    let mut ties = Ties::default();
    ties.add(MEMBERS, lane_list);
    let mut frame = pool_frame_shape(&part(first, whole, side, (pool.strip, 0.0, k), pool.name));
    set_ties(&mut frame, &ties);
    let mut ties = Ties::default();
    ties.add(IN_CONTAINER, first);
    for id in &lane_ids {
        ties.add(LIST_MEMBERS, *id);
    }
    let mut list = pool_list_shape(&part(lane_list, lanes_box, Side::Top, (BAND_INCHES * k, 0.0, k), ""), pool.dir.number());
    set_ties(&mut list, &ties);
    let mut shapes = vec![frame, list];
    let mut at = 0.0;
    for (id, (label, thickness)) in lane_ids.iter().zip(&pool.lanes) {
        let to = at + thickness;
        let lane_box = match pool.dir {
            Dir::Down => Screen { t: lanes_box.t + at, b: lanes_box.t + to, ..lanes_box },
            Dir::Across => Screen { l: lanes_box.l + at, r: lanes_box.l + to, ..lanes_box },
        };
        at = to;
        let mut ties = Ties::default();
        ties.add(IN_LIST, lane_list);
        let mut lane = pool_lane_shape(&part(*id, lane_box, side, (POOL_STRIP_INCHES * k, LANE_MARGIN_INCHES * k, k), label), lane_list);
        set_ties(&mut lane, &ties);
        shapes.push(lane);
    }
    Some((shapes, Created { frame: first, lane_list, lanes: lane_ids, phase_list: None, phases: Vec::new() }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/container/swimlane_pool/tests.rs"]
mod tests;
