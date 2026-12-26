//! The places the programs that saved a file gave its elements, as the file writes them.

use super::front::Front;
use super::given::{FlowEntry, NodeEntry, Number};
use super::ids::Named;
use super::part::Part;
use crate::error::Error;
use crate::limits::{MAX_COORDINATE, MAX_WAYPOINTS, MAX_WAYPOINTS_EACH};
use crate::model::Point;

impl<'a> Front<'a> {
    /// The places of the pool, the lane or the shape `part`, called `id`. `in_lane` is whether it may stand in a lane. A page or a lane that is not there is counted once.
    pub(super) fn node_entries(&mut self, part: &Part<'a>, id: &str, in_lane: bool) -> Vec<NodeEntry<'a>> {
        let (mut lost_page, mut lost_lane) = (false, false);
        let mut entries = Vec::new();
        for info in part.listed("NodeGraphicsInfos", "NodeGraphicsInfo") {
            let page = self.named(info, "PageId", Named::Page, &mut lost_page);
            let lane = if in_lane { self.named(info, "LaneId", Named::Lane, &mut lost_lane) } else { None };
            entries.push(NodeEntry {
                tool: info.word("ToolId"),
                point: info.part("Coordinates").and_then(point),
                width: number(info, "Width"),
                height: number(info, "Height"),
                page,
                page_name: info.word("Page"),
                lane: lane.and_then(|lane| self.leaves.get(lane)).copied(),
                is_visible: info.flag("IsVisible", true),
            });
        }
        self.lost(id, lost_page, lost_lane);
        entries
    }

    /// The paths of the connector `part`, called `id`.
    pub(super) fn flow_entries(&mut self, part: &Part<'a>, id: &str) -> Result<Vec<FlowEntry<'a>>, Error> {
        let mut lost_page = false;
        let mut entries = Vec::new();
        for info in part.listed("ConnectorGraphicsInfos", "ConnectorGraphicsInfo") {
            let page = self.named(info, "PageId", Named::Page, &mut lost_page);
            let mut entry = FlowEntry {
                tool: info.word("ToolId"),
                points: Vec::new(),
                is_whole: true,
                page,
                page_name: info.word("Page"),
                is_visible: info.flag("IsVisible", true),
            };
            for coordinates in info.all("Coordinates") {
                self.points = self.points.saturating_add(1);
                if self.points > MAX_WAYPOINTS {
                    return Err(Error::too_large(format!("the connectors have more than {MAX_WAYPOINTS} points")));
                }
                match point(coordinates).filter(|_| entry.points.len() < MAX_WAYPOINTS_EACH) {
                    Some(point) => entry.points.push(point),
                    None => entry.is_whole = false,
                }
            }
            entries.push(entry);
        }
        self.lost(id, lost_page, false);
        Ok(entries)
    }

    /// The element the attribute `attribute` of `info` names. `lost` is set when there is none.
    fn named(&self, info: &Part<'a>, attribute: &str, kind: Named, lost: &mut bool) -> Option<usize> {
        let id = info.word(attribute)?;
        let found = self.ids.anywhere(kind, id);
        *lost |= found.is_none();
        found
    }

    fn lost(&mut self, id: &str, page: bool, lane: bool) {
        for (is_lost, attribute) in [(page, "PageId"), (lane, "LaneId")] {
            if is_lost {
                self.unresolved(id, attribute);
            }
        }
    }
}

/// The point `coordinates` give, when both numbers are usable.
fn point(coordinates: &Part<'_>) -> Option<Point> {
    let along = |name| match number(coordinates, name) {
        Number::Is(value) if value.abs() <= MAX_COORDINATE => Some(value),
        _ => None,
    };
    along("XCoordinate").zip(along("YCoordinate"))
}

/// The number the attribute `name` holds.
pub(super) fn number(part: &Part<'_>, name: &str) -> Number {
    match part.word(name).map(str::parse::<f64>) {
        None => Number::Missing,
        Some(Ok(value)) if value.is_finite() => Number::Is(value),
        Some(_) => Number::Unusable,
    }
}
