//! The shapes of a flowchart's nodes, in the order the text mentions them.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Shape, ShapeType, Text, TextPart, Value};
use diacraft_mermaid::{Flowchart, Node, Outline};

use super::GAP;
use super::figures::{self, Base, Figure};
use super::look::{Look, Looks};
use crate::draw::names::{numbered, set_name};
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::{Letters, Ruler, paragraphs};
use crate::graphpage::node::{self, Place, set_size, shape_name};
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::{MasterSpec, plain};

/// What the model holds for a node beside its texts, and how often it holds them: as its name, its text and what is worked out from it.
const NODE_BYTES: usize = 65_536;
const TEXT_COPIES: usize = 4;

/// The `User` row of the short name of a node's shape, where the drawing stands in for the shape or has no master of it, so that the name can be written again.
pub(super) const KEPT_SHAPE: &str = "mermaid_shape";

/// The flowchart's nodes as shapes, each in its place of the grid the layout starts from.
pub(super) struct Nodes {
    pub(super) shapes: Vec<Arc<Shape>>,
    pub(super) places: Vec<Place>,
    /// Measures the labels of the links too: what it measures has one most for the whole drawing.
    pub(super) ruler: Ruler,
}

/// `label` as the text of a shape, `None` for an empty one.
pub(super) fn text(label: &str) -> Option<Arc<Text>> {
    (!label.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(label))], ..Text::default() }))
}

/// Makes the shapes of `chart`, on the page `page`, which holds nothing.
pub(super) fn make(
    doc: &mut Document,
    page: u32,
    chart: &Flowchart,
    looks: &Looks,
    given: &mut Instances,
    meter: &mut Meter,
) -> Result<Nodes, Unmade> {
    let count = chart.nodes.len();
    let mut made = Nodes { shapes: Vec::with_capacity(count), places: Vec::with_capacity(count), ruler: Ruler::new() };
    let ids: HashSet<&str> = chart.nodes.iter().map(|node| node.id.as_str()).collect();
    let mut bases: HashMap<&str, Base> = HashMap::new();
    let mut sizes = Vec::with_capacity(count);
    for node in &chart.nodes {
        meter.charge(node.id.len().saturating_add(node.label.len()).saturating_mul(TEXT_COPIES).saturating_add(NODE_BYTES))?;
        let mut shape = Shape { kind: ShapeType::Shape, ..Shape::new(given.next_id()?) };
        let (base, master) = match figures::figure(node.outline) {
            Figure::Own => (Base::OWN, None),
            Figure::Master(id, size) => {
                let master = given.become_one(doc, meter, &mut shape, id)?;
                let theirs = shape.master.and_then(|master| doc.master(master)).and_then(|master| master.shapes.get(0)).ok_or(NoMemory)?;
                let base = *bases.entry(id).or_insert_with(|| Base::of(theirs));
                (Base { size: size.unwrap_or(base.size), ..base }, Some(master))
            }
        };
        let look = looks.together(&node.styles);
        let size = base.round(node.outline, shown_size(node, &look, &mut made.ruler));
        dress(&mut shape, node, &look, &base, size);
        keep_shape_name(&mut shape, node);
        name(&mut shape, node, &ids);
        made.shapes.push(match master {
            Some(master) => with_members(doc, page, given, (shape, master), &look)?,
            None => Arc::new(shape),
        });
        sizes.push(size);
    }
    for ((shape, size), centre) in made.shapes.iter_mut().zip(&sizes).zip(node::grid(&sizes, (GAP, GAP))) {
        node::pin(Arc::make_mut(shape), centre);
        made.places.push(Place { centre, size: *size });
    }
    Ok(made)
}

/// `shape`, an instance of `master`, with the members its master gives it, which of a cylinder that stands is its face on top; they take the `look` of the node.
fn with_members(
    doc: &mut Document,
    page: u32,
    given: &mut Instances,
    (shape, master): (Shape, &MasterSpec),
    look: &Look,
) -> Result<Arc<Shape>, Unmade> {
    let mut made = given.with_members(doc, page, shape, master)?;
    let group = Arc::make_mut(&mut made);
    for at in 0..group.children.len() {
        if let Some(face) = group.children.get_mut(at) {
            look.write_face(Arc::make_mut(&mut Arc::make_mut(face).sheet));
        }
    }
    Ok(made)
}

/// The size of the label that `node` shows, nothing for one that shows none.
fn shown_size(node: &Node, look: &Look, ruler: &mut Ruler) -> (f64, f64) {
    if node.label.is_empty() || node.outline == Outline::FilledCircle {
        return (0.0, 0.0);
    }
    let letters = Letters { size: look.letters(), style: look.letter_style(), ..Letters::USUAL };
    ruler.size(&paragraphs(&node.label), &letters)
}

/// Gives `shape` the size, the outline and the text of `node`, and its `look`.
fn dress(shape: &mut Shape, node: &Node, look: &Look, base: &Base, size: (f64, f64)) {
    if shape.master.is_none() {
        shape.sheet = Arc::new(node::sheet(size));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    if shape.master.is_none() {
        for section in figures::geometry(node.outline, size).into_iter().chain([node::sides(size)]) {
            sheet.push_section(Arc::new(section));
        }
    } else {
        set_size(sheet, size);
    }
    if !base.is_placeable {
        put(sheet, "ObjType", plain(1.0));
    }
    match node.outline {
        Outline::Text => ["LinePattern", "FillPattern"].into_iter().for_each(|cell| put(sheet, cell, plain(0.0))),
        Outline::FilledCircle => {
            // Filled in the colour of its line, whatever that becomes. The value is worked out with the page.
            put(sheet, "FillForegnd", Cell::with_formula("LineColor", None));
            put(sheet, "FillPattern", plain(1.0));
            put(sheet, "HideText", plain(1.0));
        }
        _ => {}
    }
    look.write_fill(sheet);
    look.write_line(sheet);
    look.write_letters(sheet, base.letters);
    shape.text = text(&node.label);
}

/// Writes the short name of the node's shape in its `User` row, when it keeps one.
fn keep_shape_name(shape: &mut Shape, node: &Node) {
    let Some(kept) = &node.kept else { return };
    let row = CellAddr::in_row("User", None, RowKey::name(KEPT_SHAPE), "Value");
    // A sheet with no room for the row goes without it: the shape is then written by its figure.
    Arc::make_mut(&mut shape.sheet).set_cell(&row, Cell::constant(Value::from_text(kept))).ok();
}

/// Calls `shape` by the id of `node`. An id that no shape can have leaves the name of its master, with the shape's number after it where another node has that for its id.
fn name(shape: &mut Shape, node: &Node, ids: &HashSet<&str>) {
    if let Some(name) = shape_name(&node.id) {
        set_name(shape, name);
    } else if let Some(theirs) = shape.name.clone().filter(|name| ids.contains(&**name)) {
        set_name(shape, numbered(&theirs, shape.id));
    }
}
