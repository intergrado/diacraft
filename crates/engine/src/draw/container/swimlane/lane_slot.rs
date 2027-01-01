//! Where a lane dropped from a stencil goes in: one answer ([`lane_slot`]) for the drop and for the bar of a tile that is
//! still dragged ([`LaneTargets`]), so that the bar and the drop cannot differ.

use diacraft_doc::Document;

use super::{PartInfo, StructureInfo, describe};
use crate::draw::container::items::ListPlace;
use crate::draw::container::lists::Dir;
use crate::draw::page_index;
use crate::snap::DropMaster;
use crate::stencil::{PartKind, xfunc};

/// Where a lane or a phase is put next to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Before,
    After,
}

/// Where a lane dropped at a point of a structure goes in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneSlot {
    /// The lane it goes before or after, else the list of lanes, at whose end it goes.
    pub target: u32,
    pub place: Place,
    /// The place it takes among the lanes, 0-based.
    pub at: usize,
    /// The bar there, paper inches, y up. None for a list with no lanes.
    pub bar: Option<((f64, f64), (f64, f64))>,
}

/// The structures of a page that take a dragged tile as a lane: what a drag reads once.
#[derive(Clone, Debug)]
pub struct LaneTargets {
    structures: Vec<StructureInfo>,
    /// Whether a pool alone takes the lane: BPMN's Lane.
    pool_only: bool,
}

impl LaneTargets {
    /// The bar of a tile whose middle is at `point` (paper inches): where its drop there would put the lane. None where the drop puts it in no structure.
    /// It reads no page.
    pub fn place_at(&self, point: (f64, f64)) -> Option<ListPlace> {
        let st = structure_of_drop(&self.structures, point, self.pool_only)?;
        let slot = lane_slot(st, point);
        Some(ListPlace { list: st.lane_list, at: slot.at, bar: slot.bar? })
    }
}

/// Where a lane dropped with its middle at `point` (paper inches) goes into `st`: before the lane under it when the point is in that lane's first half, after it
/// when it is in the second, and at the end where no lane is under it.
pub fn lane_slot(st: &StructureInfo, (x, y): (f64, f64)) -> LaneSlot {
    let under = st.lanes.iter().enumerate().find(|(_, lane)| within(&lane.rect, x, y));
    let (target, place, at) = match under {
        Some((n, lane)) if second_half(st, (x, y), lane.rect.unwrap_or([0.0; 4])) => (lane.id, Place::After, n.saturating_add(1)),
        Some((n, lane)) => (lane.id, Place::Before, n),
        None => (st.lane_list, Place::After, st.lanes.len()),
    };
    LaneSlot { target, place, at, bar: bar_at(st, at) }
}

/// The structure that takes a lane dropped at `point`: the one the point is over, else the page's first. With `pool_only` (BPMN's Lane) a pool under the point
/// and nothing else.
pub(crate) fn structure_of_drop(found: &[StructureInfo], (x, y): (f64, f64), pool_only: bool) -> Option<&StructureInfo> {
    let under = |st: &&StructureInfo| within(&st.rect, x, y);
    if pool_only { found.iter().find(|st| st.pool && under(st)) } else { found.iter().find(under).or_else(|| found.first()) }
}

/// Whether the paper-inch point (`x`, `y`) is in the box `r` (left, bottom, right, top).
pub(crate) fn within(r: &Option<[f64; 4]>, x: f64, y: f64) -> bool {
    r.is_some_and(|[x0, y0, x1, y1]| x >= x0 && x <= x1 && y >= y0 && y <= y1)
}

/// Whether the point is in the second half of the lane whose box is `[x0, y0, x1, y1]`, in the order the lanes of `st` lie: the lower half of lanes across the
/// page, the right half of standing lanes, and the left half where those run from right to left.
fn second_half(st: &StructureInfo, (x, y): (f64, f64), [x0, y0, x1, y1]: [f64; 4]) -> bool {
    match st.dir {
        Dir::Down => y < f64::midpoint(y0, y1),
        Dir::Across if st.right_to_left => x < f64::midpoint(x0, x1),
        Dir::Across => x > f64::midpoint(x0, x1),
    }
}

/// The bar at the place `at` among the lanes of `st`: on the far edge of the lane before it, else on the near edge of the first, over the whole width of the box
/// the lanes make, level for lanes across the page and upright for standing ones.
fn bar_at(st: &StructureInfo, at: usize) -> Option<((f64, f64), (f64, f64))> {
    let (lane, far): (&PartInfo, bool) = match at.checked_sub(1) {
        Some(before) => (st.lanes.get(before)?, true),
        None => (st.lanes.first()?, false),
    };
    let [left, bottom, right, top] = lane.rect?;
    let [x0, y0, x1, y1] = st.lanes.iter().filter_map(|l| l.rect).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])?;
    Some(match st.dir {
        Dir::Down => {
            let y = if far { bottom } else { top };
            ((x0, y), (x1, y))
        }
        Dir::Across => {
            // Lanes that run from the right have their near edge on the right.
            let x = if far == st.right_to_left { left } else { right };
            ((x, y0), (x, y1))
        }
    })
}

/// What a drag of the tile of `master` over page `page` asks of the page's structures. None for a master whose drop inserts no lane, for a page with no lanes,
/// and for a page that cannot be read in the work of one command: the drop answers for itself.
pub fn lane_targets(doc: &Document, page: u32, master: DropMaster<'_>) -> Option<LaneTargets> {
    let DropMaster::Stock(spec) = master else { return None };
    let pool_only = match spec.id {
        xfunc::SWIMLANE | xfunc::SWIMLANE_VERTICAL => false,
        _ if spec.part_kind() == Some(PartKind::Lane) => true,
        _ => return None,
    };
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return None;
    }
    let structures = describe(doc, page).ok()?;
    (!structures.is_empty()).then_some(LaneTargets { structures, pool_only })
}
