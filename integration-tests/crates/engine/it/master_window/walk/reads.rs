//! What a walk reads of a drawing: the look of a shape, worked out through inheritance, the masters and the shapes that use them.

use diacraft_color::{FIXED_PALETTE, Rgba};
use diacraft_doc::{CellAddr, Document, Master, Owner, Resolver, Shape, ShapeList, ShapeRef, ShapeType, SheetRef, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::draw::worked::Worked;

#[derive(Clone, Debug)]
pub(super) struct Look {
    pub(super) width: Option<f64>,
    pub(super) height: Option<f64>,
    pub(super) x: Option<f64>,
    pub(super) y: Option<f64>,
    pub(super) fill: Option<f64>,
    pub(super) line: Option<f64>,
    pub(super) weight: Option<f64>,
    pub(super) words: String,
    pub(super) group: bool,
}

/// A shape of a page: its page, its `ID`, the master it is or stands in, and its look.
pub(super) type ShapeState = (u32, u32, Option<u32>, Look);

pub(super) fn look_of(doc: &Document, at: &ShapeRef) -> Look {
    Look {
        width: cell_num(doc, at, "Width"),
        height: cell_num(doc, at, "Height"),
        x: cell_num(doc, at, "PinX"),
        y: cell_num(doc, at, "PinY"),
        fill: cell_num(doc, at, "FillForegnd"),
        line: cell_num(doc, at, "LineColor"),
        weight: cell_num(doc, at, "LineWeight"),
        words: shape_words(doc, at),
        group: doc.shape(at).is_some_and(|shape| shape.kind == ShapeType::Group),
    }
}

/// The look of the one shape of the master `master_id`; `None` for a master of no shape or of several.
pub(super) fn master_look(doc: &Document, master_id: u32) -> Option<Look> {
    let top = single_top_shape_id(doc, master_id)?;
    let at = doc.find_shape(Owner::Master(master_id), top)?;
    Some(look_of(doc, &at))
}

pub(super) fn single_top_shape_id(doc: &Document, master_id: u32) -> Option<u32> {
    let master = doc.masters.iter().find(|m| m.id == master_id)?;
    let mut live = master.shapes.iter().filter(|shape| !shape.del);
    let first = live.next()?;
    live.next().is_none().then_some(first.id)
}

pub(super) fn is_group_master(doc: &Document, master_id: u32) -> bool {
    let Some(master) = doc.masters.iter().find(|m| m.id == master_id) else {
        return false;
    };
    master.shapes.iter().find(|shape| !shape.del).is_some_and(|shape| shape.kind == ShapeType::Group)
}

pub(super) fn is_loose_master(doc: &Document, master_id: u32) -> bool {
    let master = doc.masters.iter().find(|m| m.id == master_id);
    master.is_some_and(|master| master.shapes.iter().filter(|shape| !shape.del).count() > 1)
}

pub(super) fn own_flag(shape: &Shape, name: &str) -> bool {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()) == Some(1.0)
}

pub(super) fn same_full_look(a: &Look, b: &Look) -> bool {
    same_num(a.width, b.width)
        && same_num(a.height, b.height)
        && same_num(a.x, b.x)
        && same_num(a.y, b.y)
        && same_num(a.fill, b.fill)
        && same_num(a.line, b.line)
        && same_num(a.weight, b.weight)
        && a.words == b.words
}

pub(super) fn same_num(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() <= 1.0e-6 * a.abs().max(b.abs()).max(1.0),
        (None, None) => true,
        _ => false,
    }
}

/// Every live shape of every page, the members of groups too.
pub(super) fn shape_states(doc: &Document) -> Vec<ShapeState> {
    let mut states = Vec::new();
    for page in doc.pages.iter() {
        collect_shape_states(doc, page.id, &page.shapes, &[], None, &mut states);
    }
    states
}

/// The words and the fill of every live shape of every page, sorted: what a saved file has to give back. A group of a walk draws nothing
/// of its own, so its fill is not looked at.
pub(super) fn words_and_fills(doc: &Document) -> Vec<(String, String)> {
    let shapes = shape_states(doc).into_iter().map(|(_, _, _, look)| {
        let fill = if look.group { "group".to_owned() } else { look.fill.map_or_else(String::new, |fill| format!("{fill:.0}")) };
        (look.words, fill)
    });
    let mut out: Vec<(String, String)> = shapes.collect();
    out.sort();
    out
}

pub(super) fn master_name(master: &Master) -> String {
    master.name.as_deref().or(master.name_u.as_deref()).map_or_else(|| format!("master {}", master.id), str::to_owned)
}

pub(super) fn master_name_by_id(doc: &Document, id: u32) -> String {
    doc.masters.iter().find(|m| m.id == id).map_or_else(|| format!("missing master {id}"), |m| master_name(m))
}

pub(super) fn master_names(doc: &Document) -> Vec<String> {
    let mut names: Vec<String> = doc.masters.iter().map(|m| master_name(m)).collect();
    names.sort();
    names
}

pub(super) fn master_ids(doc: &Document) -> Vec<u32> {
    doc.masters.iter().map(|m| m.id).collect()
}

pub(super) fn has_instance(doc: &Document, master_id: u32) -> bool {
    fn any(shapes: &ShapeList, master_id: u32) -> bool {
        shapes.iter().any(|shape| !shape.del && (shape.master == Some(master_id) || any(&shape.children, master_id)))
    }
    doc.pages.iter().any(|page| any(&page.shapes, master_id))
}

pub(super) fn shape_count(doc: &Document) -> usize {
    doc.pages.iter().map(|page| count_shapes(&page.shapes)).fold(0_usize, usize::saturating_add)
}

fn count_shapes(shapes: &ShapeList) -> usize {
    shapes.iter().filter(|shape| !shape.del).map(|shape| 1_usize.saturating_add(count_shapes(&shape.children))).fold(0_usize, usize::saturating_add)
}

fn collect_shape_states(doc: &Document, page: u32, shapes: &ShapeList, path: &[u32], scope: Option<u32>, out: &mut Vec<ShapeState>) {
    for (index, shape) in shapes.iter().enumerate() {
        if shape.del {
            continue;
        }
        let Ok(step) = u32::try_from(index) else {
            continue;
        };
        let mut next = path.to_vec();
        next.push(step);
        let at = ShapeRef { owner: Owner::Page(page), path: next.clone() };
        let own_scope = shape.master.or(scope);
        out.push((page, shape.id, own_scope, look_of(doc, &at)));
        collect_shape_states(doc, page, &shape.children, &next, own_scope, out);
    }
}

/// The number a cell reads. A color reads as its number in the fixed palette: a format may give back the color where the number stood.
fn cell_num(doc: &Document, at: &ShapeRef, name: &str) -> Option<f64> {
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))?;
    let value = found.value.cell?.value.as_ref()?;
    value.number().or_else(|| palette_number(value.text()))
}

fn palette_number(text: &str) -> Option<f64> {
    let color = Rgba::from_hex(text)?;
    let place = FIXED_PALETTE.iter().position(|held| *held == color)?;
    u32::try_from(place).ok().map(f64::from)
}

fn shape_words(doc: &Document, at: &ShapeRef) -> String {
    let worked = Worked::new(doc);
    let mut words = String::new();
    for part in shown_parts_with(&worked, at).iter() {
        match part {
            TextPart::Chars(text) => words.push_str(text),
            TextPart::Fld { text, .. } => words.push_str(text),
            _ => {}
        }
    }
    words
}
