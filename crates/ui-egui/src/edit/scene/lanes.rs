//! The lanes of a cross-functional flowchart are taken inside where the list behind them paints the inside: a style with a fill fills the lists, and the lanes show that fill. **Asked of a shape
//! when a click comes to it**, and then of the shapes near the middle of a lane and no others.

use diacraft_engine::doc::{CellAddr, Owner, RowKey, ShapeRef, SheetRef};

use super::fill::closed;
use super::words::text_at;
use super::{Fill, Item, Place, Reading, Scene};
use crate::edit::geom::P;

/// The categories of the frame, the lists, the lanes and the phases of a flowchart with lanes.
const PARTS: [&str; 4] = ["CFF Container", "CFF List", "Swimlane", "Phase"];

/// What a shape is to the fill of a cross-functional flowchart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Backing {
    /// Nothing of it.
    #[default]
    None,
    /// A lane whose box the page leaves empty, and whether a list behind it paints its inside: then it is met inside.
    Lane { filled: bool },
    /// A list that paints its inside: it is met on its lines only, and the lanes are met where it paints.
    List,
}

impl Scene {
    /// What the shape `item` is to the fill of a cross-functional flowchart, asked once for a scene.
    pub(super) fn backing(&self, item: &Item) -> Backing {
        let known = self.backings.borrow().get(&item.id).copied();
        if let Some(found) = known {
            return found;
        }
        let found = if self.is_list(item) {
            Backing::List
        } else if self.is_lane(item) {
            Backing::Lane { filled: self.painted_behind(item) }
        } else {
            Backing::None
        };
        self.backings.borrow_mut().insert(item.id, found);
        found
    }

    /// Whether `item` is a list of a cross-functional flowchart that paints its inside.
    fn is_list(&self, item: &Item) -> bool {
        item.filled.iter().any(|fill| matches!(fill, Fill::Inside | Fill::Joined(_))) && self.says(item, "CFF List")
    }

    /// Whether `item` is a lane whose box the page does not fill.
    fn is_lane(&self, item: &Item) -> bool {
        item.outline.iter().zip(&item.filled).any(|(path, fill)| *fill == Fill::Open && path.len() >= 3 && closed(path))
            && self.says(item, "Swimlane")
    }

    /// Whether a list behind the lane paints its inside: the shapes near the lane's middle are read, and no other.
    fn painted_behind(&self, lane: &Item) -> bool {
        let middle = lane.centre();
        self.items_near(middle, 0.0).any(|other| other.id != lane.id && holds(other.bounds, middle) && self.is_list(other))
    }

    /// Whether the shape of the page `item` names `category` among its categories.
    fn says(&self, item: &Item, category: &str) -> bool {
        if item.parent.is_some() {
            return false;
        }
        let Some(Ok(place)) = self.index.get(&item.id).map(|at| u32::try_from(*at)) else { return false };
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(self.page), path: self.among.path_to(place) });
        self.reading(|reading| has_category(reading, &sheet, category))
    }
}

/// Whether the shape at `sheet` is a part of a flowchart with lanes, which stands on the page itself and in no group: its handles are shown whatever its `NoObjHandles` holds,
/// for files of another program hold 1 on a lane, a phase and a list, and a lane is sized and the line between two phases is moved by them.
/// **It is told from the shape's own cells and its master's alone**: what is read of a shape is kept for as long as these are what they were.
pub(super) fn shows_handles(reading: &Reading<'_>, place: &Place<'_>, sheet: &SheetRef) -> bool {
    place.groups.is_empty() && PARTS.iter().any(|part| has_category(reading, sheet, part))
}

/// Whether the shape names `category` among its categories (`User.msvShapeCategories`).
pub(super) fn has_category(reading: &Reading<'_>, sheet: &SheetRef, category: &str) -> bool {
    let addr = CellAddr::in_row("User", None, RowKey::name("msvShapeCategories"), "Value");
    text_at(reading, sheet, &addr).is_some_and(|categories| categories.split(';').any(|found| found.trim() == category))
}

/// Whether the box `(lo, hi)` holds the point.
fn holds((lo, hi): (P, P), p: P) -> bool {
    p.0 >= lo.0 && p.0 <= hi.0 && p.1 >= lo.1 && p.1 <= hi.1
}
