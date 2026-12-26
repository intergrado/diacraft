//! Where a shape newly linked to a row takes its data graphic from.

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::Document;
use diacraft_doc::data_sets::DataSet;

use crate::draw::Problem;
use crate::draw::data_graphic;

use super::{Give, SeenRow};

/// The graphics that the shapes linked to some rows of a data set show, on any page: what a shape newly linked to one of those rows takes its graphic from.
pub(super) struct Donors {
    /// The graphic of each shape that shows one, by `(page, shape)`, on the pages that link the rows.
    shows: HashMap<(u32, u32), Give>,
    /// The shapes linked to each of the rows, as `(page, shape)`, the first linked first: the lowest `ID`, and of equal ones the lowest page.
    by_row: HashMap<u32, Vec<(u32, u32)>>,
}

impl Donors {
    /// What the shapes that `set` links to the rows `rows` show. `graphics` are the design graphics of page `page`; those of the other pages are listed here.
    pub(super) fn read(doc: &Document, page: u32, set: &DataSet, rows: &HashSet<u32>, graphics: &[data_graphic::Info]) -> Result<Donors, Problem> {
        let mut by_row = set.shapes_by_row();
        by_row.retain(|row, _| rows.contains(row));
        let mut pages = BTreeSet::new();
        for linked in by_row.values_mut() {
            linked.sort_unstable_by_key(|&(on, shape)| (shape, on));
            pages.extend(linked.iter().map(|&(on, _)| on));
        }
        let mut donors = Donors { shows: HashMap::new(), by_row };
        for on in pages {
            if on == page {
                donors.look(doc, on, graphics)?;
            } else {
                // Another page whose graphics cannot be listed gives none: a link never fails for its graphic.
                let _ = data_graphic::list(doc, on, None).and_then(|there| donors.look(doc, on, &there));
            }
        }
        Ok(donors)
    }

    /// Takes in what the shapes of page `page` show: of `graphics`, its design graphics, and of the drawing's data graphics.
    fn look(&mut self, doc: &Document, page: u32, graphics: &[data_graphic::Info]) -> Result<(), Problem> {
        for g in graphics {
            let (Some(host), Some(design)) = (g.shape, data_graphic::design(&g.design)) else { continue };
            // The range a design that draws a number draws, in the field's unit, as `data_graphic.list` gives it.
            let range = g.min.zip(g.max).filter(|_| design.follows == Some(data_graphic::Follows::Number));
            self.shows.entry((page, host)).or_insert(Give::Design { design, field: g.field.clone(), range });
        }
        for host in data_graphic::definition::hosts_on(doc, page, None)? {
            if !host.definition.is_empty() {
                self.shows.entry((page, host.shape)).or_insert(Give::Definition(host.definition));
            }
        }
        Ok(())
    }

    /// The graphic of the first shape linked to the row `shape` of page `page` is linked to that shows a graphic a shape with the rows `rows` can be given, on any page and
    /// wherever it stands in the stacking order. `None` where no such shape shows one.
    pub(super) fn graphic_for(&self, set: &DataSet, page: u32, shape: u32, rows: &[SeenRow]) -> Option<Give> {
        let linked = self.by_row.get(&set.row_of_shape(page, shape)?)?;
        linked.iter().filter(|&&at| at != (page, shape)).filter_map(|at| self.shows.get(at)).find(|give| give.fits(rows)).cloned()
    }
}
