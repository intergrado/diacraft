//! What the Select by Type dialog offers for a page: the types, the roles and the layers, each with how many shapes of the page it holds.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, SheetRef};

use super::role::roles_of;
use super::{Kind, MAX_SELECT_TYPE_SHAPES, Role, kind_of, shapes_among};
use crate::draw::inside;
use crate::draw::layers::{Layer, MemberBudget, read_layers, shape_layers_worked};
use crate::draw::{Problem, Reader, require_page};

/// A layer of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LayerInfo {
    pub ix: u32,
    pub name: String,
    pub locked: bool,
    /// How many shapes of the page are on it.
    pub count: usize,
}

/// What the Select by Type dialog offers for a page, and how many shapes each choice holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choices {
    pub page: u32,
    pub kinds: Vec<(Kind, usize)>,
    pub roles: Vec<(Role, usize)>,
    pub layers: Vec<LayerInfo>,
    /// How many shapes of the page are on none of its layers.
    pub no_layer: usize,
    pub looked_at: usize,
    pub unread: usize,
    /// The bytes of `LayerMember` text that were read, and the layers compared while the shapes were put on their layers.
    pub read: usize,
    pub lookups: usize,
    /// How many shapes had a `LayerMember` too long to read, which is read as empty.
    pub overlong: usize,
}

/// What the dialog offers for `page`: the types, the roles and the layers, each with how many shapes of the page it holds (a shape on a locked layer counted as any other).
pub(crate) fn choices(doc: &Document, page: u32) -> Result<Choices, Problem> {
    require_page(doc, page)?;
    let (base, shapes) = shapes_among(doc, page)?;
    let reader = Reader::new(doc);
    let layers = read_layers(doc, page)?;
    let mut kinds = Kind::ALL.map(|k| (k, 0usize));
    let mut roles = Role::ALL.map(|r| (r, 0usize));
    let mut on_layer: Vec<usize> = vec![0; layers.len()];
    let mut no_layer = 0;
    let mut looked_at = 0;
    let mut tally = MemberBudget::default();
    let mut lookups = 0usize;
    // The place of each layer in the table, found once: the first row of a number a hostile file repeats.
    let mut place: HashMap<u32, usize> = HashMap::with_capacity(layers.len());
    for (at, layer) in layers.iter().enumerate() {
        place.entry(layer.ix).or_insert(at);
    }
    for (index, shape) in shapes.iter().enumerate().take(MAX_SELECT_TYPE_SHAPES) {
        looked_at += 1;
        if shape.del {
            continue;
        }
        let Some(at) = inside::place(page, &base, index) else { continue };
        if let Some(kind) = kind_of(&reader, &at, shape)
            && let Some(slot) = kinds.iter_mut().find(|(k, _)| *k == kind)
        {
            slot.1 += 1;
        }
        let sheet = SheetRef::Shape(at);
        for ((_, count), held) in roles.iter_mut().zip(roles_of(&reader, &sheet, shape)) {
            *count += usize::from(held);
        }
        let on = if layers.is_empty() { Vec::new() } else { shape_layers_worked(reader.worked(), || sheet.clone(), shape, &mut tally)? };
        let mut seen = HashSet::new();
        let mut known = false;
        for ix in on {
            if seen.insert(ix) {
                lookups += 1;
                if let Some(count) = place.get(&ix).and_then(|at| on_layer.get_mut(*at)) {
                    *count += 1;
                    known = true;
                }
            }
        }
        no_layer += usize::from(!known);
    }
    let layers = layers.into_iter().zip(on_layer).map(|(l, count)| LayerInfo { name: layer_label(&l), ix: l.ix, locked: l.lock, count }).collect();
    Ok(Choices {
        page,
        kinds: kinds.to_vec(),
        roles: roles.to_vec(),
        layers,
        no_layer,
        looked_at,
        unread: shapes.len().saturating_sub(MAX_SELECT_TYPE_SHAPES),
        read: tally.read,
        lookups,
        overlong: tally.overlong,
    })
}

/// What a layer is called: its name, else its universal name, else its number.
fn layer_label(layer: &Layer) -> String {
    if !layer.name.is_empty() {
        layer.name.clone()
    } else if !layer.name_univ.is_empty() {
        layer.name_univ.clone()
    } else {
        format!("Layer {}", layer.ix)
    }
}
