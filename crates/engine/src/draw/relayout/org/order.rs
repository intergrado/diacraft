//! The order the positions of a page are listed in: a position nobody manages, then each of its reports with everything under it, the reports of one manager
//! in the order a layout takes them; positions in a loop of reporting lines last, in the page's order.

use diacraft_doc::{Document, ShapeRef};
use diacraft_layout::{Direction, Error, Graph, Node, OrgSettings, Spread, Work};

use super::{Chart, code_of, current, flow_of, page_style, spread_of_code};
use crate::draw::Problem;
use crate::draw::read::Reader;

/// The places in `chart.positions` (the positions of the page `page`) in the order they are listed.
pub(crate) fn listed_order(doc: &Document, page: u32, chart: &Chart) -> Result<Vec<usize>, Problem> {
    let (flow, spread) = flow_of(page_style(&current(doc, page)?)).unwrap_or((Direction::TopToBottom, Spread::Across));
    let reader = Reader::new(doc);
    let nodes = chart.positions.iter().map(|p| node_of(&reader, &p.at)).collect();
    let spreads: Vec<Spread> = chart.positions.iter().map(|p| spread_of_code(code_of(&reader, &p.at), flow, spread)).collect();
    // A manager is the one of the first connector, so each position has at most one.
    let edges = chart
        .positions
        .iter()
        .enumerate()
        .filter_map(|(report, position)| {
            let manager = chart.manager_and_reports(position.id).0?;
            Some((u32::try_from(*chart.place.get(&manager)?).ok()?, u32::try_from(report).ok()?))
        })
        .collect();
    let settings = OrgSettings { direction: flow, spreads: &spreads, gap_x: 0.0, gap_y: 0.0 };
    diacraft_layout::org_order(&Graph { nodes, edges }, &settings, &mut Work::new()).map_err(|e| match e {
        Error::Invalid(words) => Problem::bad(words),
        Error::TooLarge(words) => Problem::failed(words),
    })
}

/// The box of the shape at `at` as the layout reads it: the middle and the size of the box that holds its corners; a point for a shape whose corners are not numbers.
fn node_of(reader: &Reader<'_>, at: &ShapeRef) -> Node {
    let corners = reader.corners(at);
    let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for (x, y) in corners {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    if !(lo.0.is_finite() && lo.1.is_finite() && hi.0.is_finite() && hi.1.is_finite()) {
        return Node { width: 0.0, height: 0.0, x: 0.0, y: 0.0 };
    }
    Node { width: hi.0 - lo.0, height: hi.1 - lo.1, x: (lo.0 + hi.0) / 2.0, y: (lo.1 + hi.1) / 2.0 }
}
