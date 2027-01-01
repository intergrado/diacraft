//! What shapes share, in both parts: sections that are the same for many shapes, and each picture part's bytes.
//!
//! What is kept here outlives the shape it was made for, so each keeper says what it holds ([`Reader::holds_for_later`]), by what the reader charges for such a thing.

pub(super) mod metafiles;
mod own_sizes;
pub(super) mod picture_kinds;

use crate::error::OdgError;
use crate::read::elements::connectors;
use crate::read::elements::shapes::MOST_SHARED;
use crate::read::kept::master_geometry::MasterGeometry;
use crate::read::kept::stamps::TextStamps;
use crate::read::values::cells::FORMULA_NODE_BYTES;
use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, Reader, cost};

use diacraft_container::xml::El;
use diacraft_doc::{Cells, FormulaSlot, Media, Passthrough, RawAttrs, RawNode, Section};

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher as _, RandomState};

use std::sync::Arc;

use metafiles::Metafiles;
use own_sizes::OwnSizes;
use picture_kinds::PictureKinds;

/// The most bytes a list of attributes or a name has to be shared by the pointer behind it.
pub(in crate::read) const MOST_INTERNED_BYTES: usize = 256;

/// The items the place of a thing kept here takes in its table, with the counts in front of it and the key's own allocation.
const PLACE: usize = 2;

/// The items of a picture's record: its name, its content type and the pointer to its bytes, behind a pointer of its own.
const PICTURE: usize = 4;

/// The items that a connector pays for a mark of its route that another connector made: its place in the list of the sections, and what the prices of the connector's other parts, whole items of their bytes,
/// are under the law of the memory tests. Counted on 2026-12-25: a connector with no path needs 182.3 items, and its other parts pay 180.1.
const MARK_AGAIN: usize = 3;

/// What shapes share, in both parts: sections that are the same for many shapes, and each picture part's bytes.
#[derive(Default)]
pub(crate) struct Shared {
    pub(super) rectangle: Option<Arc<Section>>,
    pub(super) connections: HashMap<SizeKey, Arc<Section>>,
    /// The marks of a connector's route ([`connectors::route_marker`]): the one of a connector whose words stand in the middle of its box, and the other.
    route_markers: [Option<Arc<Section>>; 2],
    /// Each picture part a frame has named, by its name: its media, made once and shared by every frame that names it, or `None` when it
    /// did not fit the media budget (the budget only shrinks, so a later frame would not fit it either).
    pub(super) pictures: HashMap<String, Option<Arc<Media>>>,
    /// The picture parts that the elements of skipped shapes name.
    named: HashSet<String>,
    /// What the first bytes of each picture part say it is.
    pub(super) kinds: PictureKinds,
    /// The own size of each picture part that a crop was measured on.
    pub(super) own_sizes: OwnSizes,
    /// How much of each metafile a frame was chosen by is drawn.
    pub(super) metafiles: Metafiles,
    /// The stamps of the text rows made so far.
    pub(in crate::read) text_stamps: TextStamps,
    /// The geometry of the masters' shapes that a shape's data can name, and what the shapes read made of it.
    pub(in crate::read) master_geometry: MasterGeometry,
    /// The PNG that stands for each SVG or WebP picture a frame shows: the picture and its replacement.
    stand_ins: Vec<(Arc<Media>, Arc<Media>)>,
    /// Short lists of attributes that a held value repeats (a layer's name on every shape), by their text: one list behind a pointer for every shape that holds it.
    attr_lists: HashMap<String, RawAttrs>,
    /// The names of the automatic styles shapes named, shared.
    style_names: HashMap<String, Arc<str>>,
    /// Short kept elements of a plain shape's outline, by their text, shared.
    kept_lists: HashMap<String, Passthrough>,
    /// The elements of custom shapes' outlines, each alone in its list, by the hash of what it says (`frame_shows::kept_children`).
    outlines: HashMap<u64, Passthrough>,
    /// What the outlines are hashed with: a file cannot choose two that have one hash.
    hashes: RandomState,
    /// Whether a shape of a graphic style, a line (`true`) or not, is given the flat cap (`style_read::flat_ends`).
    pub(super) flat_ends: HashMap<(Option<usize>, bool), bool>,
}

/// The size of a shape's frame and the units of its `Width` and `Height`: the key its connection rows are shared by.
type SizeKey = (u64, u64, Option<&'static str>, Option<&'static str>);

impl Shared {
    pub(in crate::read) fn attr_lists(&self) -> &HashMap<String, RawAttrs> {
        &self.attr_lists
    }

    /// Keeps an interned list, while there is room for it (the most [`MOST_SHARED`]).
    pub(in crate::read) fn keep_attr_list(&mut self, r: &mut Reader, key: String, list: &RawAttrs) {
        if self.attr_lists.len() < MOST_SHARED {
            r.holds_for_later(PLACE.saturating_add(list.len().saturating_mul(2)).saturating_add(twice(key.len())));
            self.attr_lists.insert(key, list.clone());
        }
    }

    pub(in crate::read) fn kept_list(&self, key: &str) -> Option<Passthrough> {
        self.kept_lists.get(key).cloned()
    }

    pub(in crate::read) fn keep_kept_list(&mut self, r: &mut Reader, key: String, list: &Passthrough) {
        if self.kept_lists.len() < MOST_SHARED {
            // Each name and each value of an attribute follows a zero in the key; the element and the one child it may hold are the seven items beside them.
            let pieces = key.matches('\u{0}').count();
            r.holds_for_later(PLACE.saturating_add(7).saturating_add(pieces).saturating_add(twice(key.len())));
            self.kept_lists.insert(key, list.clone());
        }
    }

    /// The key of the outline that the element `el` says.
    pub(super) fn outline_key(&self, el: &El) -> u64 {
        self.hashes.hash_one((&el.name, &el.attrs))
    }

    /// The list that holds the outline of `key` alone, where it is what `el` says and an earlier shape kept it.
    pub(super) fn outline(&self, key: u64, el: &El) -> Option<Passthrough> {
        let kept = self.outlines.get(&key)?;
        let same = |node: &RawNode| matches!(node, RawNode::Element(e) if *e.name == *el.name && e.attrs.iter().eq(el.attrs.iter().map(|(name, value)| (name.as_str(), value.as_str()))));
        kept.iter().all(|placed| same(&placed.node)).then(|| kept.clone())
    }

    /// Keeps the outline of `key`, which was charged `items`, while there is room for it (the most [`MOST_SHARED`]).
    pub(super) fn keep_outline(&mut self, r: &mut Reader, key: u64, (kept, items): (&Passthrough, usize)) {
        if self.outlines.len() < MOST_SHARED {
            r.holds_for_later(PLACE.saturating_add(items));
            self.outlines.insert(key, kept.clone());
        }
    }

    pub(in crate::read) fn style_name(&self, name: &str) -> Option<Arc<str>> {
        self.style_names.get(name).cloned()
    }

    pub(in crate::read) fn keep_style_name(&mut self, r: &mut Reader, name: &Arc<str>) {
        if self.style_names.len() < MOST_SHARED && name.len() <= MOST_INTERNED_BYTES {
            r.holds_for_later(PLACE.saturating_add(twice(name.len())));
            self.style_names.insert(name.to_string(), Arc::clone(name));
        }
    }

    /// Keeps the geometry of a rectangle, the same for all of them.
    pub(super) fn keep_rectangle(&mut self, r: &mut Reader, section: &Arc<Section>) {
        r.holds_for_later(section_items(section));
        self.rectangle = Some(Arc::clone(section));
    }

    /// The mark of a connector's route, one for all the connectors whose words stand the same way (`in_box`: [`connectors::route_marker`]). The first pays for it, and each after it for its place
    /// ([`MARK_AGAIN`]).
    pub(super) fn route_marker(&mut self, r: &mut Reader, in_box: bool) -> Result<Arc<Section>, OdgError> {
        let [other, boxed] = &mut self.route_markers;
        let kept = if in_box { boxed } else { other };
        if let Some(marker) = kept {
            r.take_items(MARK_AGAIN)?;
            return Ok(Arc::clone(marker));
        }
        r.take_items(cost::ROUTE_MARKER)?;
        r.take_cells(1)?;
        r.holds_for_later(cost::ROUTE_MARKER.saturating_add(ITEMS_PER_CELL));
        Ok(Arc::clone(kept.insert(Arc::new(connectors::route_marker(in_box)))))
    }

    /// Keeps the connection rows of a size, while there is room for them (the most [`MOST_SHARED`] sizes).
    pub(super) fn keep_connections(&mut self, r: &mut Reader, key: SizeKey, section: &Arc<Section>) {
        if self.connections.len() < MOST_SHARED {
            r.holds_for_later(PLACE.saturating_add(section_items(section)));
            self.connections.insert(key, Arc::clone(section));
        }
    }

    /// Keeps the media of a picture part, or that it did not fit the budget. The bytes are the package's own, so what is held here is the name and the record.
    pub(super) fn keep_picture(&mut self, r: &mut Reader, name: String, made: Option<Arc<Media>>) {
        r.holds_for_later(PLACE.saturating_add(PICTURE).saturating_add(twice(name.len())));
        self.pictures.insert(name, made);
    }

    /// Keeps the name of a picture part that a shape names which is not built: the file is that shape's picture, and no part of the package that nothing reads.
    pub(super) fn name_picture(&mut self, r: &mut Reader, name: String) -> Result<(), OdgError> {
        if !self.named.contains(&name) {
            r.take_bytes(name.len())?;
            r.holds_for_later(PLACE.saturating_add(cost::text(name.len()).div_ceil(ITEM_BYTES)));
            self.named.insert(name);
        }
        Ok(())
    }

    /// Keeps the PNG that stands for a picture, for the document to show it by: the picture of a shape that does not stay in the drawing is not shown.
    pub(super) fn keep_stand_in(&mut self, r: &mut Reader, original: &Arc<Media>, png: Media) {
        if r.keeps_shapes() {
            r.holds_for_later(PLACE.saturating_add(PICTURE).saturating_add(twice(png.part.len())));
            self.stand_ins.push((Arc::clone(original), Arc::new(png)));
        }
    }
}

impl Shared {
    /// The stand-ins met, taken out.
    pub(in crate::read) fn take_stand_ins(&mut self) -> Vec<(Arc<Media>, Arc<Media>)> {
        std::mem::take(&mut self.stand_ins)
    }

    /// The names of the package entries a frame's picture was made of, or would be of a shape that is not built: the entries the model holds as pictures, and so not as parts of the package.
    pub(in crate::read) fn picture_entries(&self) -> impl Iterator<Item = &str> {
        let made = self.pictures.iter().filter(|(_, made)| made.is_some()).map(|(name, _)| name);
        made.chain(&self.named).map(String::as_str)
    }
}

/// The items of a text of `n` bytes held twice: by the thing itself and by the key it is found by.
fn twice(n: usize) -> usize {
    cost::text(n.saturating_mul(2)).div_ceil(ITEM_BYTES)
}

/// The items a section costs, by the prices of the reader: itself, its rows and their cells, and the trees of the formulas in them.
pub(in crate::read) fn section_items(section: &Section) -> usize {
    let own = cost::SECTION.saturating_add(cost::SECTION_CELLS).saturating_add(cells_items(&section.cells));
    section.rows.iter().fold(own, |sum, row| sum.saturating_add(cost::ROW).saturating_add(cells_items(&row.cells)))
}

/// The items a map of cells costs beside the row or section that holds it.
fn cells_items(cells: &Cells) -> usize {
    let trees = cells.values().filter_map(|cell| match &cell.formula {
        FormulaSlot::Local(formula) => {
            let nodes = formula.node_count().saturating_mul(FORMULA_NODE_BYTES);
            Some(nodes.saturating_add(cost::text(formula.source.len())).div_ceil(ITEM_BYTES))
        }
        _ => None,
    });
    trees.fold(cells.len().saturating_mul(ITEMS_PER_CELL), usize::saturating_add)
}
