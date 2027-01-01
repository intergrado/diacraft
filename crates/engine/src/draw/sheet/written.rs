//! A page after a call that wrote cells: what the cells changed is worked out, and a line that takes another routing style by a cell is laid as one that takes it by a command.

use diacraft_doc::Document;

use super::settle::settle;
use super::{Planned, too_large};
use crate::draw::Problem;
use crate::draw::style::{lay_restyled, says_a_route_style};

/// Works out what the writes `touched`, made already, changed on page `page` since `before`, `shapes` being those of the page that they wrote, and routes again the connectors of it.
pub(super) fn settle_written(doc: &mut Document, before: &Document, page: u32, shapes: &[u32], touched: &[&Planned]) -> Result<(), Problem> {
    let mut shapes = shapes.to_vec();
    shapes.sort_unstable();
    shapes.dedup();
    let mut settled = settle(doc, before, page, &shapes, &[]);
    if settled.is_ok() && touched.iter().any(|write| says_a_route_style(&write.addr)) {
        settled = lay_restyled(doc, before, page);
    }
    settled.map_err(|problem| too_large(problem, page))
}
