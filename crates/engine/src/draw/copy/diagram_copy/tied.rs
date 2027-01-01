//! A label tied to a connector's route, written back as one of that connector's label cells (backwards).
//!
//! The draw.io reader makes each label cell beside a connector's text a text shape whose pin is `PNTX(PAR(POINTALONGPATH(Sheet.<c>!Geometry1.Path,<t>,<d>)))` (and `PNTY(...)`), plus its
//! offset. A shape that still holds that pin and stands beside a connector that is written as an edge is written as a child of the edge, so that it follows the connector in the program
//! that opens the file. A shape a person moved holds a value there and is an ordinary shape again; so is one the page past its tied labels placed by value (`drawio_label_not_tied`).
//!
//! **A label with a fill or a line of its own keeps them as an approximate box**: its fill is the cell's `labelBackgroundColor` and its line the
//! cell's `labelBorderColor`, which the reader reads back as the box. What of them a label has no place for (a pattern, a weight, a transparency, a shadow) is counted.
//!
//! **A figure on a connector goes back to one**: a shape that the reader kept as one (`User.drawio_edge_figure`) and that is still tied is written as the vertex it is, made a child of the
//! edge ([`on_connector`]), with or without a text.
//!
//! **Work.** A shape's two pin formulas are read once; its connector's box is found once for all its labels (`Mapper::boxes`).

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_mxfile::write::{Cell, Shape as Kind, number};
use diacraft_mxfile::write_file::FileCell;

use super::shape::{Drawn, Mapper, Node, Place, paint, user_text};
use super::{PX, edge, text};
use crate::draw::connect::path_label;
use crate::draw::{shown_parts_with, shows_something};

/// The most `Geometry` sections of a label that are looked at.
const MAX_SECTIONS: usize = 1_024;

/// The width of the line round a box that the reader gives a `labelBorderColor`, px of the file, and how far a line may be from it and not be counted.
const BORDER_PX: (f64, f64) = (1.0, 0.25);

/// The `Width` and `Height` formulas of a box that is as big as its text, as the reader writes them: such a box is written with no size, which draws it round the words again.
const SIZE_OF_TEXT: [(&str, &str); 2] = [("Width", "TEXTWIDTH(TheText)"), ("Height", "TEXTHEIGHT(TheText,Width)")];

/// Where the label cell of a tied label goes.
pub(super) struct Tied {
    /// The cell id of its connector.
    parent: String,
    shape: Kind,
    /// The `rotation` it needs, if any.
    rotation: Option<f64>,
    /// Whether the box has a width, which wraps its text.
    wraps: bool,
    paint: Paint,
}

/// Where the cell of a figure on a connector goes.
pub(super) struct OnConnector {
    /// The cell id of its connector.
    parent: String,
    /// The `x` and `y` of its relative geometry.
    at: (f64, f64),
    /// What the formula of its pin adds to the place on the route, px with y down.
    added: (f64, f64),
    /// From its pin to the middle of its box on the page, px with y down: nothing for a pin in the middle.
    from_pin: (f64, f64),
}

/// A shape whose pin a connector's route holds, and where that is on it.
struct OnEdge {
    place: OnConnector,
    connector: ShapeRef,
}

/// The colours of the fill and the line a label draws, `#RRGGBB`, and whether the box loses something of them.
#[derive(Default)]
struct Paint {
    fill: Option<String>,
    line: Option<String>,
    approximated: bool,
}

/// The cells of a page, or of a copy, in the order they are written: each tied label right after its connector's cell and that connector's own label cell, wherever its shape stood, so that a
/// reader takes the connector's text before the others.
#[derive(Default)]
pub(super) struct Cells {
    cells: Vec<FileCell>,
    /// The tied labels, by their connector's cell id.
    tied: BTreeMap<String, Vec<FileCell>>,
}

impl Cells {
    /// A shape's cell, and the label cell that follows it for a connector whose text is turned.
    pub(super) fn push(&mut self, cell: FileCell, text_cell: Option<FileCell>) {
        if matches!(cell.cell.shape, Kind::Label { .. } | Kind::Figure { .. }) {
            self.tied.entry(cell.cell.parent.clone()).or_default().push(cell);
            return;
        }
        self.cells.push(cell);
        if let Some(text_cell) = text_cell {
            self.cells.push(text_cell);
        }
    }

    pub(super) fn finish(mut self) -> Vec<FileCell> {
        if self.tied.is_empty() {
            return self.cells;
        }
        let mut out = Vec::with_capacity(self.cells.len());
        let mut cells = std::mem::take(&mut self.cells).into_iter().peekable();
        while let Some(cell) = cells.next() {
            let edge = matches!(cell.cell.shape, Kind::Edge { .. }).then(|| cell.cell.id.clone());
            out.push(cell);
            let Some(edge) = edge else { continue };
            if let Some(own) = cells.next_if(|next| matches!(next.cell.shape, Kind::Label { .. }) && next.cell.parent == edge) {
                out.push(own);
            }
            out.extend(self.tied.remove(&edge).unwrap_or_default());
        }
        // Every tied label names an edge that is written. Nothing is lost if one did not.
        out.extend(self.tied.into_values().flatten());
        out
    }
}

impl<'d> Mapper<'_, 'd> {
    /// The label cell of a tied label.
    pub(super) fn tied_label(&self, place: Place<'_, 'd>, label: text::Label, tied: Tied) -> Drawn {
        let Place { node, id, sheet, .. } = place;
        let mut style: Vec<(&'static str, String)> = vec![("edgeLabel", String::new())];
        style.extend(label.style);
        // The fill is behind the words; a background of the words' own stands only where there is no fill.
        if let Some(fill) = tied.paint.fill {
            style.retain(|(key, _)| *key != "labelBackgroundColor");
            style.push(("labelBackgroundColor", fill));
        }
        if let Some(line) = tied.paint.line {
            style.push(("labelBorderColor", line));
        }
        if tied.wraps {
            style.push(("whiteSpace", "wrap".to_owned()));
        }
        if let Some(rotation) = tied.rotation {
            style.push(("rotation", number(rotation)));
        }
        self.locks(&sheet, &mut style);
        let visible = !self.is_hidden(&sheet) || self.has_hidden_ancestor(node);
        (Cell { id, parent: tied.parent, label: label.value, style, settings: Vec::new(), link: None, shape: tied.shape }, None, visible)
    }
}

/// What the shape of `node` is beside a connector, when it is still tied to its route: a label cell of the edge, or a figure on it. Neither when it is not `eligible`, being no shape.
/// `wrapped` says whether its cell has a wrapper: a reader drops a label cell that has neither text nor wrapper.
pub(super) fn of(mapper: &mut Mapper<'_, '_>, node: &Node, shape: &Shape, wrapped: bool, eligible: bool) -> (Option<Tied>, Option<OnConnector>) {
    let Some(held) = eligible.then(|| on_edge(mapper, node, shape)).flatten() else { return (None, None) };
    if user_text(mapper.reader, &node.sheet(), "drawio_edge_figure").is_some() {
        let mut place = held.place;
        place.from_pin = from_pin(mapper, node);
        return (None, Some(place));
    }
    (label_of(mapper, node, shape, wrapped, held), None)
}

/// The connector that the pin of the shape of `node` holds it beside, when the shape can be a child of that connector's edge.
fn on_edge(mapper: &mut Mapper<'_, '_>, node: &Node, shape: &Shape) -> Option<OnEdge> {
    let reader = mapper.reader;
    let sheet = node.sheet();
    if !node.left_out.is_empty() || !shape.children.is_empty() || reader.is_one_d(&sheet) {
        return None;
    }
    let (x, y) = path_label::pins_of(shape)?;
    // A label and its connector stand in one list: the page's, or one group's.
    let connector = mapper.refs.get(&x.connector)?.clone();
    if connector.owner != node.base.owner || outer(&connector) != outer(&node.base) || connector == node.base {
        return None;
    }
    if mapper.glued_to.contains(&shape.id) || layers_of(mapper, &sheet) != layers_of(mapper, &SheetRef::Shape(connector.clone())) {
        return None;
    }
    let parent = mapper.ids.get(&x.connector)?.clone();
    if !mapper.is_edge(x.connector) {
        return None;
    }
    // The distance is to the left of the way in the connector's own frame: a mirrored connector has that side on its right on the page.
    let left = if reader.is_mirrored(&connector) { -x.left } else { x.left };
    let added = reader.parent_vector_to_page(node.at(), (x.added, y.added));
    // The step along an arrow of an Excalidraw text is a way of the page, turned as the leg it runs on is.
    let step = if x.along == 0.0 { (0.0, 0.0) } else { step_along(mapper, &connector, x.share, x.along)? };
    let added = (added.0 * PX + step.0, -added.1 * PX + step.1);
    let place = OnConnector { parent, at: (2.0 * x.share - 1.0, left * PX), added, from_pin: (0.0, 0.0) };
    Some(OnEdge { place, connector })
}

/// The way from the pin of the shape of `node` to the middle of its box on the page, px with y down: a moved `LocPin` turns and flips with the shape.
fn from_pin(mapper: &Mapper<'_, '_>, node: &Node) -> (f64, f64) {
    let (reader, sheet) = (mapper.reader, node.sheet());
    let n = |name: &str| mapper.n(&sheet, name);
    let pin = node.parent_to_page(reader, (n("PinX"), n("PinY")));
    let middle = node.to_page(reader, (n("Width") / 2.0, n("Height") / 2.0));
    ((middle.0 - pin.0) * PX, (pin.1 - middle.1) * PX)
}

/// What `along` drawing units of travel at the share `share` of the connector's route are on the page, px with y down. `None` for a route with no length.
fn step_along(mapper: &Mapper<'_, '_>, connector: &ShapeRef, share: f64, along: f64) -> Option<(f64, f64)> {
    let (x, y) = heading_at(&edge::points_of(mapper, connector), share)?;
    Some((along * PX * x, along * PX * y))
}

/// The direction, a unit vector, of the leg of `points` that the share `share` of their length is on; at a corner the leg that begins there, as `POINTALONGPATH` takes it.
fn heading_at(points: &[(f64, f64)], share: f64) -> Option<(f64, f64)> {
    let legs: Vec<((f64, f64), f64)> = points
        .windows(2)
        .filter_map(|pair| {
            let (a, b) = (pair.first()?, pair.get(1)?);
            let (x, y) = (b.0 - a.0, b.1 - a.1);
            let length = x.hypot(y);
            (length > 1e-9).then_some(((x / length, y / length), length))
        })
        .collect();
    let total: f64 = legs.iter().map(|(_, length)| length).sum();
    let (far, near) = (share * total, 1e-9 * total);
    let mut end = 0.0;
    let mut heading = None;
    for (way, length) in legs {
        end += length;
        heading = Some(way);
        if end > far + near {
            break;
        }
    }
    heading
}

/// The label cell of the shape of `node`, which is beside the connector of `held`, when it is a tied label.
fn label_of(mapper: &mut Mapper<'_, '_>, node: &Node, shape: &Shape, wrapped: bool, held: OnEdge) -> Option<Tied> {
    let reader = mapper.reader;
    let sheet = node.sheet();
    if shape.kind != ShapeType::Shape || shape.foreign.is_some() || !wrapped && !has_text(mapper, node) {
        return None;
    }
    let paint = paint_of(mapper, &sheet)?;
    if paint.approximated {
        mapper.count("drawio_write_effect_dropped", shape);
    }
    let of_its_text = SIZE_OF_TEXT.iter().all(|&(name, formula)| shape.sheet.cells.get(name).and_then(|cell| cell.formula.text()) == Some(formula));
    let (width, height) = if of_its_text { (0.0, 0.0) } else { (mapper.n(&sheet, "Width").abs(), mapper.n(&sheet, "Height").abs()) };
    let turn = edge::clockwise(node.turn(reader).to_degrees());
    // A label with no `rotation` takes the turn of the group its connector is in, so a level one in a turned group says 0.
    let group_turned = outer(&held.connector).is_some_and(|at| edge::clockwise(Node::of(at).turn(reader).to_degrees()) != 0.0);
    let OnConnector { parent, at: (x, y), added, .. } = held.place;
    Some(Tied {
        parent,
        shape: Kind::Label { x, y, offset: added, size: (width * PX, height * PX) },
        rotation: (turn != 0.0 || group_turned).then_some(turn),
        wraps: width > 0.0,
        paint,
    })
}

/// The cell `held` of a shape, made a figure on its connector when `figure` says so: the vertex written for it, as a child of the edge, with no border round its label.
pub(super) fn on_connector(figure: Option<OnConnector>, mut held: FileCell) -> FileCell {
    let Some(figure) = figure else { return held };
    let Kind::Vertex { width, height, .. } = held.cell.shape else { return held };
    held.cell.style.retain(|(key, _)| *key != "labelBorderColor");
    held.cell.parent = figure.parent;
    // draw.io places the top left corner of the box at the place on the route plus the offset; the shape's pin is at that place plus what its formula adds.
    let offset = (figure.added.0 + figure.from_pin.0 - width / 2.0, figure.added.1 + figure.from_pin.1 - height / 2.0);
    held.cell.shape = Kind::Figure { x: figure.at.0, y: figure.at.1, offset, size: (width, height) };
    held
}

/// The shape that holds `at`, `None` for a shape of the page itself.
fn outer(at: &ShapeRef) -> Option<ShapeRef> {
    let (_, outer) = at.path.split_last()?;
    (!outer.is_empty()).then(|| ShapeRef { owner: at.owner, path: outer.to_vec() })
}

/// Whether the shape shows any text: a character, or a field.
fn has_text(mapper: &Mapper<'_, '_>, node: &Node) -> bool {
    shows_something(&shown_parts_with(mapper.reader.worked(), node.at()))
}

/// Whether the shape draws a fill or a line. One with more `Geometry` sections than are looked at is taken to.
pub(super) fn draws_a_figure(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> bool {
    paint_of(mapper, sheet).is_none_or(|paint| paint.fill.is_some() || paint.line.is_some())
}

/// The fill and the line the shape draws. `None` for a shape with more `Geometry` sections than are looked at, which stays a shape.
fn paint_of(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> Option<Paint> {
    let reader = mapper.reader;
    let Some(Ok(keys)) = reader.resolver().effective_sections_within(sheet, "Geometry", MAX_SECTIONS) else { return None };
    let hidden = mapper.is_hidden(sheet);
    // Whether some shown section is not told to leave the fill or the line out.
    let draws = |left_out: &str| {
        keys.iter().any(|key| {
            let flag = |name: &str| reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
            (hidden || !flag("NoShow")) && !flag(left_out)
        })
    };
    let n = |name: &str| mapper.n(sheet, name);
    let (fill_pattern, line_pattern) = (n("FillPattern"), n("LinePattern"));
    let filled = fill_pattern != 0.0 && draws("NoFill");
    let lined = line_pattern != 0.0 && draws("NoLine");
    let fill_lost = filled && (fill_pattern != 1.0 || n("FillForegndTrans") > 0.0 || n("FillGradientEnabled") != 0.0);
    let (border, near) = (mapper.page.paper.inches(BORDER_PX.0), mapper.page.paper.inches(BORDER_PX.1));
    let line_lost = lined && (line_pattern != 1.0 || n("LineColorTrans") > 0.0 || (n("LineWeight") - border).abs() > near);
    Some(Paint {
        fill: filled.then(|| paint(reader, sheet, "FillForegnd").unwrap_or_else(|| "#FFFFFF".to_owned())),
        line: lined.then(|| paint(reader, sheet, "LineColor").unwrap_or_else(|| "#000000".to_owned())),
        approximated: fill_lost || line_lost || (filled || lined) && n("ShdwPattern") != 0.0,
    })
}

/// The layers a shape is on, as its `LayerMember` says them.
fn layers_of(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> String {
    let found = mapper.reader.resolver().resolve(sheet, &CellAddr::direct("LayerMember"));
    found.and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
}
