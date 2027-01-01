//! The rows of a page's Layers folder: each layer, which opens when shapes are on it, and under an open one its shapes, by name.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_engine::doc::{Document, Owner, ShapeRef};
use diacraft_engine::draw::layers::Layer;
use diacraft_sort::SharedSort as _;

use super::super::layer_reading::{Member, PART};
use super::{Level, Node, Tree, by_name, name_of};
use crate::work;

impl Tree {
    /// The layers of page `page`. A layer whose shapes are not all read yet opens as if it had some.
    pub(super) fn layer_rows(&mut self, doc: &Document, page: u32, layers: &[Layer], open: &dyn Fn(Node) -> bool) {
        for layer in layers {
            let node = Node::Layer { page, ix: layer.ix };
            let folder = self.facts.readings.get(&page).is_none_or(|r| !r.done() || !r.members(layer.ix).is_empty());
            let unfolded = folder && open(node);
            self.push(node, 3, folder, unfolded, None);
            if unfolded {
                self.shape_rows_of_layer(doc, page, layer.ix);
            }
        }
    }

    /// The shapes on layer `ix`, as far as they are read, sorted by the name each row shows.
    fn shape_rows_of_layer(&mut self, doc: &Document, page: u32, ix: u32) {
        let order = self.member_order(doc, page, ix);
        for (node, level, place) in self.listed_members(page, ix, &order) {
            self.push(node, 4, false, false, Some((level, place)));
        }
    }

    /// The row, the list and the place of each shape on layer `ix`, in `order`: one list of the tree's levels for each group (and the page) that holds one.
    fn listed_members(&mut self, page: u32, ix: u32, order: &[usize]) -> Vec<(Node, usize, u32)> {
        let Some(reading) = self.facts.readings.get(&page) else { return Vec::new() };
        let members = reading.members(ix);
        let mut levels: HashMap<&[u32], usize> = HashMap::new();
        let mut rows = Vec::with_capacity(order.len());
        for member in order.iter().filter_map(|at| members.get(*at)) {
            let Some((place, path)) = member.path.split_last() else { continue };
            let level = *levels.entry(path).or_insert_with(|| {
                self.levels.push(Level { page, path: path.to_vec() });
                self.levels.len() - 1
            });
            rows.push((Node::LayerShape { page, ix, id: member.id }, level, *place));
        }
        rows
    }

    /// The places, among the shapes read on layer `ix`, in the order they are listed: by name, and kept once the whole page is read.
    fn member_order(&mut self, doc: &Document, page: u32, ix: u32) -> Arc<Vec<usize>> {
        if let Some(order) = self.facts.layer_orders.get(&(page, ix)) {
            return Arc::clone(order);
        }
        let Some(reading) = self.facts.readings.get(&page) else { return Arc::default() };
        let name = |member: &Member| {
            let shape = doc.shape(&ShapeRef { owner: Owner::Page(page), path: member.path.to_vec() });
            shape.and_then(|s| name_of(s))
        };
        let mut found: Vec<(usize, u32, Option<&str>)> = reading.members(ix).iter().enumerate().map(|(at, m)| (at, m.id, name(m))).collect();
        work::count(|w| w.explorer_sorted += found.len());
        found.shared_sort_by(|a, b| by_name((a.2, "sheet.", a.1), (b.2, "sheet.", b.1)));
        let order = Arc::new(found.into_iter().map(|(at, _, _)| at).collect::<Vec<_>>());
        if reading.done() {
            self.facts.layer_orders.insert((page, ix), Arc::clone(&order));
        }
        order
    }

    /// Reads one part further what the layers of each open Layers folder hold. → whether anything was read, so that the rows are laid out again, and whether there is more to read.
    pub fn read_layers_on(&mut self, doc: &Document) -> (bool, bool) {
        let pages: Vec<u32> = self
            .lines
            .iter()
            .filter(|line| line.open)
            .filter_map(|line| if let Node::Layers(page) = line.node { Some(page) } else { None })
            .collect();
        let (mut read, mut more) = (false, false);
        for page in pages {
            let reading = self.facts.readings.entry(page).or_default();
            if !reading.done() {
                reading.advance(doc, page, PART);
                read = true;
                more |= !reading.done();
            }
        }
        if read {
            self.version = u64::MAX;
        }
        (read, more)
    }
}
