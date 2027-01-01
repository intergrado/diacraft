//! What a save keeps of a shape of the file it goes into, on a page that the save before made or changed: such a page is compared as that save had it, and the file is asked for no more than which
//! element each shape is, which glue points the element holds, and what a row of glue needs: the kind of the shape, where it stands and which connection points it has.
//!
//! **Where a shape stands is kept only on a page that asks for it** ([`asks_for_places`]): a page of plain shapes has no row of glue and no group, and its places would be most of what is held.
//!
//! **What the entry of a group is made of beside the group's own sheet stays too**: the formulas that name a shape, since a group that one names says its `ID`, and the units that the element's sides
//! were written in, since a group is measured in those of its first member.
//!
//! **A group keeps all that is its own**, since DiaCraft's document file is planned by what the markup gives a group. So does a deleted-member marker, which is put back as it is.

use std::sync::Arc;

use diacraft_doc::{
    Cell, Cells, Ext, ForeignData, Held, HeldGroup, MAX_SHAPE_DEPTH, Media, OdfShape, Page, Passthrough, RawAttrs, RawNode, Row, Section, Shape,
    ShapeList, Sheet, local_name,
};

use crate::figures::{self, Figures};
use crate::index::ITEM_BYTES;
use crate::read::cost::SECTION_CELLS;
use crate::write::elements::layers::DEFAULT_LAYER;
use crate::write::elements::own::is_group;
use crate::write::elements::shapes::{AsRead, is_new_picture};
use crate::write::growth;
use crate::write::model::shapes_as_read::NotRead;

/// The cells that say where a shape stands, and where the two ends of a line are.
const PLACE: [&str; 13] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// The attributes of an element that say its sides, or where a line starts: the units of a group round it are theirs.
const SIDES: [&str; 4] = ["svg:width", "svg:height", "svg:x1", "svg:y1"];

/// `shape` with what a save asks of it and no more, and its members so: with its place only where `places` says that the page asks for it. The levels past the model's own cap are left as they are.
pub(crate) fn bare(shape: &Shape, places: bool) -> Shape {
    bare_at(shape, places, 1)
}

/// Whether a save asks where the shapes of `page` stand: it has a connection or a group, or a formula of it names a shape. A row of glue is read from the places of the two shapes that it ties, and a
/// group is measured by those of its members.
pub(in crate::write) fn asks_for_places(page: &Page) -> bool {
    let names = |sheet: &Sheet| {
        let rows = |section: &Arc<Section>| any_names_a_shape(&section.cells) || section.rows.iter().any(|row| any_names_a_shape(&row.cells));
        any_names_a_shape(&sheet.cells) || sheet.sections.iter().any(rows)
    };
    !page.connects.is_empty() || names(&page.sheet) || page.shapes.walk().any(|(shape, _)| is_group(shape) || names(&shape.sheet))
}

/// The bytes of memory that the shapes of `page` take when each is [`bare`], made one at a time.
pub(in crate::write) fn weight(page: &Page, places: bool) -> u64 {
    page.shapes.iter().map(|shape| price([&Arc::new(bare(shape, places))])).fold(0, u64::saturating_add)
}

/// The bytes of memory that `shapes`, which are bare, take: as a drawing's shapes are priced ([`growth`]), without the first node of cells for a shape that has no cell, which makes none.
pub(in crate::write) fn price<'a>(shapes: impl IntoIterator<Item = &'a Arc<Shape>>) -> u64 {
    let mut without_cells = 0u64;
    let looked_at = shapes.into_iter().inspect(|shape| {
        let members = shape.children.walk().filter(|(member, _)| member.sheet.cells.is_empty()).count() as u64;
        without_cells = without_cells.saturating_add(members).saturating_add(u64::from(shape.sheet.cells.is_empty()));
    });
    let priced = growth(&figures::of_shapes(looked_at), &Figures::default());
    priced.saturating_sub(without_cells.saturating_mul(SECTION_CELLS as u64 * ITEM_BYTES))
}

fn bare_at(shape: &Shape, places: bool, depth: usize) -> Shape {
    if shape.del {
        return shape.clone();
    }
    if is_group(shape) {
        let mut group = shape.clone();
        if depth < MAX_SHAPE_DEPTH {
            let members = shape.children.iter().map(|member| Arc::new(bare_at(member, places, depth.saturating_add(1))));
            group.children = ShapeList::from_vec(members.collect());
        }
        return group;
    }
    // A shape that holds a name or a value no writer writes is told by all that it holds.
    if matches!(AsRead::of(shape), Err(NotRead::Refused(_))) {
        return shape.clone();
    }
    Shape {
        id: shape.id,
        name: shape.name.clone(),
        name_u: shape.name_u.clone(),
        kind: shape.kind.clone(),
        master: shape.master,
        master_shape: shape.master_shape,
        sheet: Arc::new(Sheet {
            links: shape.sheet.links,
            cells: kept_cells(&shape.sheet, places),
            sections: sections(&shape.sheet),
            ..Sheet::default()
        }),
        foreign: is_new_picture(shape).then(|| Arc::new(no_picture())),
        ext: element(shape, places),
        ..Shape::default()
    }
}

/// The cells that name a shape and, where `places` are asked for, those of [`PLACE`] that `sheet` holds.
fn kept_cells(sheet: &Sheet, places: bool) -> Cells {
    let kept = sheet.cells.iter().filter(|(name, cell)| (places && PLACE.contains(&name.as_str())) || names_a_shape(cell));
    kept.map(|(name, cell)| (name.clone(), cell.clone())).collect()
}

/// The keys of the connection points that `sheet` holds: a formula that glues to a point makes a connection where the point is there. And, of every section, the cells that name a shape, with the keys of
/// their rows.
fn sections(sheet: &Sheet) -> Vec<Arc<Section>> {
    let kept = sheet.sections.iter().filter_map(|section| {
        let points = section.name.as_str() == "Connection";
        let bare_row = |row: &Arc<Row>| Row { name: row.name.clone(), ix: row.ix, del: row.del, cells: naming(&row.cells), ..Row::default() };
        let rows = section.rows.iter().map(bare_row);
        let left = Section {
            cells: naming(&section.cells),
            rows: rows.filter(|row| points || !row.cells.is_empty()).map(Arc::new).collect(),
            del: section.del,
            ..Section::new(section.name.as_str(), section.ix)
        };
        (points || !left.cells.is_empty() || !left.rows.is_empty()).then(|| Arc::new(left))
    });
    kept.collect()
}

/// The cells of `cells` that name a shape.
fn naming(cells: &Cells) -> Cells {
    cells.iter().filter(|(_, cell)| names_a_shape(cell)).map(|(name, cell)| (name.clone(), cell.clone())).collect()
}

fn any_names_a_shape(cells: &Cells) -> bool {
    cells.values().any(names_a_shape)
}

/// Whether the formula of `cell` names a shape by its number (`Sheet.5`), in any case.
fn names_a_shape(cell: &Cell) -> bool {
    cell.formula.text().is_some_and(|text| text.as_bytes().windows(6).any(|word| word.eq_ignore_ascii_case(b"sheet.")))
}

/// What says that a shape shows a picture, with no byte of one.
fn no_picture() -> ForeignData {
    let picture = Media { part: Arc::from(""), content_type: Arc::from(""), bytes: Arc::from([]) };
    ForeignData { picture: Some(Arc::new(picture)), ..ForeignData::default() }
}

/// Whether `held` is the layer that the element of `shape` names, where the shape is on no layer of the session and that one is not the layer of every shape: a shape that is written as another element keeps it.
fn names_a_layer_of_its_own(shape: &Shape, held: &Held) -> bool {
    let named = held.attrs.get("draw:layer").filter(|_| held.group == HeldGroup::Frame);
    named.is_some_and(|name| name != DEFAULT_LAYER) && shape.sheet.cell("LayerMember").is_none()
}

/// The element that `shape` was read from without its children, as the reader holds it, the units of its sides where `places` are asked for, the layer it names that the session knows nothing of
/// ([`names_a_layer_of_its_own`]), and the `draw:glue-point` elements in it.
fn element(shape: &Shape, places: bool) -> Ext<OdfShape> {
    let mut out: Ext<OdfShape> = Ext::default();
    let Some(data) = shape.ext.get() else { return out };
    let glue = data.odf.kept.kept.iter().filter(|placed| matches!(&placed.node, RawNode::Element(e) if local_name(&e.name) == "glue-point"));
    let slot = &mut out.make_mut().odf;
    let kept = |held: &&Held| (held.group == HeldGroup::Geometry && held.attrs.is_empty()) || names_a_layer_of_its_own(shape, held);
    slot.held = data.odf.held.iter().filter(kept).cloned().collect();
    // An element that is held by no outline (a form control) still says that the shape was read, whose cells then say the units of its sides.
    if slot.held.is_empty() {
        let read = data.odf.held.iter().find(|held| held.group != HeldGroup::Geometry);
        slot.held = read.map(|held| Held { group: held.group, stamp: None, attrs: RawAttrs::new(), kept: Passthrough::new() }).into_iter().collect();
    }
    slot.units = RawAttrs::from_pairs(data.odf.units.iter().filter(|(name, _)| places && SIDES.contains(name)));
    slot.kept.kept = Passthrough::from_nodes(glue.cloned().collect());
    out.tidy();
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/bare_shape/tests.rs"]
mod tests;
