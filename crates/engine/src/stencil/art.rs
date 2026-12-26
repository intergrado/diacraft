//! **DiaCraft's own drawings on the built-in masters**: [`put`] sets a drawing of `assets/stencil-art/` in the place of the picture a family has
//! built, and leaves everything else of the master as it is (its size, points, data, menu, handles, locks and words).
//!
//! A shape has one fill and one line for all its paths, so a drawing comes in layers of one look
//! (`icon_data::drawings`). A drawing of one layer that the shape's own cells paint is the shape's geometry. **Any other goes on members, the whole of
//! it**, one over the box for each layer: a group paints its figure and its words at one place, behind its members or in front of them, and the words of
//! a shape lie over its picture. A member that the drawing names is a **host**: it takes the paths from the back that its own cells paint, and the layers
//! after that stand beside it. A member's paints read the host's or the shape's, so a fill, a line or a theme put on the shape reaches the drawing
//! (`docs/commands/format.md`). A part in the line's colour says `FillForegnd` `LineColor`, and
//! a colour of the drawing's own is kept (`LockFromGroupFormat`). The rows are shares of the box, curves as curves, so a drawing follows any size.

mod own;

use std::sync::Arc;

use diacraft_doc::{Cell, Links, Section, Shape, ShapeList, ShapeType, Sheet};

use super::icon_data::drawings::DRAWINGS;
use super::{MASTER_SHAPE_ID, MasterSpec, flagged_section, length, number_text, plain, put as set, row, work};
use crate::iconset::{IconPath, IconSeg};
use own::Own;

/// On the whole box.
const ON_THE_BOX: Stand = Stand { width: "Width", height: "Height", at: (0.5, 0.5) };

/// A drawing of one master, as its layers from back to front.
#[derive(Debug)]
pub(in crate::stencil) struct Drawing {
    /// The master's id.
    pub id: &'static str,
    pub goes: Goes,
    /// The weight in inches that the drawing gives the host's line; `None` leaves the host the line it has.
    pub weight: Option<f64>,
    pub layers: &'static [Layer],
}

/// Where a drawing goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) enum Goes {
    /// On the master's own shape, in the place of its geometry.
    Shape,
    /// On the member of this name, in the place of its geometry.
    Member(&'static str),
    /// On members that are squares as long as the side `side` of the master's box (`Width` or `Height`), with the place `at` of the drawing, in shares of it, on
    /// the middle of the box. The box is a narrow strip of the picture, which reaches past it and keeps its form when the strip is made thicker.
    Square { side: &'static str, at: (f64, f64) },
    /// Where its family puts it, by its own formulas or with [`over`]: the figure follows handles, data or a menu. [`put`] leaves such a master alone.
    Family,
}

/// Paths that one fill and one line paint. No two of its fills overlap, and none hides a line of the layer.
#[derive(Debug)]
pub(in crate::stencil) struct Layer {
    /// What fills the paths that are filled, and what draws those that are drawn.
    pub fill: Option<Ink>,
    pub line: Option<Stroke>,
    pub paths: &'static [DrawnPath],
}

/// One path of a drawing: a `Geometry` section.
#[derive(Debug)]
pub(in crate::stencil) struct DrawnPath {
    /// Its place in the file, from the back.
    pub at: usize,
    pub fill: bool,
    pub line: bool,
    pub runs: &'static [IconPath],
}

/// What paints a fill or a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::stencil) enum Ink {
    /// The shape's fill.
    Fill,
    /// The colour of the shape's line.
    Line,
    /// A colour of the drawing's own, `0xRRGGBB`.
    Colour(u32),
}

/// What draws a line: its width is a share of the host's own line, or inches for a colour of the drawing's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) struct Stroke {
    pub ink: Ink,
    pub width: f64,
    pub dashed: bool,
}

/// A part of a master's box: its left and lower edges, its width and its height, in shares of the box.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// How the members of a drawing stand on the master's box: the sides of it that their width and height read, and their place, in shares, on the middle of the box.
#[derive(Clone, Copy)]
struct Stand {
    width: &'static str,
    height: &'static str,
    at: (f64, f64),
}

/// The drawing of the master `id`, if it has one.
pub(in crate::stencil) fn of(id: &str) -> Option<&'static Drawing> {
    DRAWINGS.binary_search_by_key(&id, |drawing| drawing.id).ok().and_then(|at| DRAWINGS.get(at))
}

/// Sets the drawing of `spec` on its built `shape`, where it has one and its family does not place it. Whether it did.
pub(in crate::stencil) fn put(spec: &MasterSpec, shape: &mut Shape) -> bool {
    let Some(drawing) = of(spec.id) else { return false };
    match drawing.goes {
        Goes::Family => return false,
        Goes::Shape if is_whole_on(drawing, shape) => {
            drawn_on(drawing, shape);
        }
        Goes::Shape => on_members(drawing, ON_THE_BOX, shape),
        Goes::Square { side, at } => on_members(drawing, Stand { width: side, height: side, at }, shape),
        Goes::Member(name) => {
            let mut held: Vec<Arc<Shape>> = shape.children.iter().map(Arc::clone).collect();
            let Some(at) = held.iter().position(|member| member.name.as_deref() == Some(name)) else {
                log::warn!("the master {} has no member {name} for its drawing", spec.id);
                return false;
            };
            let members = held.get_mut(at).map(|member| drawn_on(drawing, Arc::make_mut(member))).unwrap_or_default();
            let after = held.split_off(at.saturating_add(1).min(held.len()));
            held.extend(numbered(members, &shape.children));
            held.extend(after);
            shape.children = ShapeList::from_vec(held);
        }
    }
    true
}

/// Sets the paths of `drawing` from the place `from` in its file on members over what `shape` draws itself: for a family whose master keeps a frame, or whose menu
/// changes the picture. The paths before `from` are the frame's, and the family draws them.
pub(in crate::stencil) fn over(drawing: &Drawing, from: usize, shape: &mut Shape) {
    all_over(drawing, from, ON_THE_BOX, shape);
}

/// [`over`], with the members where `stand` says.
fn all_over(drawing: &Drawing, from: usize, stand: Stand, shape: &mut Shape) {
    let own = Own::of(shape);
    let mut members = Vec::new();
    for layer in drawing.layers {
        let paths: Vec<&DrawnPath> = layer.paths.iter().filter(|path| path.at >= from).collect();
        if !paths.is_empty() {
            members.push(member((shape.id, stand), &own, layer, &paths, members.len()));
        }
    }
    group_with(shape, members);
}

/// The sections, from `Geometry` `first`, that draw the lines of `drawing` in the part `area` of a box: a picture on a frame that the shape itself fills.
pub(in crate::stencil) fn lines_in(drawing: &Drawing, area: Area, first: u32) -> Vec<Section> {
    let paths: Vec<&DrawnPath> = drawing.layers.iter().flat_map(|layer| layer.paths).collect();
    let mut sections = sections_in(&paths, false, area);
    for (section, ix) in sections.iter_mut().zip(first..) {
        section.ix = Some(ix);
    }
    sections
}

/// Whether the cells of `shape`, with the line that `drawing` gives it, paint the whole drawing.
fn is_whole_on(drawing: &Drawing, shape: &Shape) -> bool {
    let mut lined = shape.clone();
    line_of(drawing, &mut lined);
    let own = Own::of(&lined);
    matches!(drawing.layers, [layer] if layer.paths.iter().all(|path| own.paints(layer, path)))
}

/// Gives `host` the weight of the line that `drawing` has for it, where it has one.
fn line_of(drawing: &Drawing, host: &mut Shape) {
    if let Some(weight) = drawing.weight {
        set(&mut Arc::make_mut(&mut host.sheet).cells, "LineWeight", length(weight));
    }
}

/// Puts `drawing` on members of `shape`, all of it, in the place of the geometry of the shape, whose words then lie over it.
fn on_members(drawing: &Drawing, stand: Stand, shape: &mut Shape) {
    line_of(drawing, shape);
    Arc::make_mut(&mut shape.sheet).remove_sections(|section| section.name.as_str() == "Geometry");
    all_over(drawing, 0, stand, shape);
}

/// Makes `shape` a group of `members`, which draw over a figure of its own, and of the members it held.
fn group_with(shape: &mut Shape, members: Vec<Shape>) {
    if members.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let has_figure = sheet.sections.iter().any(|section| section.name.as_str() == "Geometry");
    let cells = &mut sheet.cells;
    if has_figure {
        // A group draws its own figure over its members otherwise, and its words with it. Where the figure stays (the plate of a sign), the words stand beside it.
        set(cells, "DisplayMode", plain(1.0));
    }
    if shape.kind != ShapeType::Group {
        // The shape was one piece, and is one for the pointer still: no click picks a part of its picture and pulls it out.
        set(cells, "SelectMode", plain(0.0));
    }
    shape.kind = ShapeType::Group;
    let held = std::mem::take(&mut shape.children);
    shape.children = ShapeList::from_vec(numbered(members, &held).into_iter().chain(held.iter().map(Arc::clone)).collect());
}

/// Puts `drawing` in the place of the geometry of `host` and gives the members that stand over it.
fn drawn_on(drawing: &Drawing, host: &mut Shape) -> Vec<Shape> {
    line_of(drawing, host);
    let own = Own::of(host);
    let mut sections = Vec::new();
    let mut members = Vec::new();
    for (at, layer) in drawing.layers.iter().enumerate() {
        // Only the hindmost layer can be the host's: a group draws its own figure under every member.
        let mut over: Vec<&DrawnPath> = layer.paths.iter().collect();
        if at == 0 {
            let on_host = over.iter().take_while(|path| own.paints(layer, path)).count();
            let rest = over.split_off(on_host);
            sections = sections_of(&over, own.fill_of(layer).is_some());
            over = rest;
        }
        if !over.is_empty() {
            members.push(member((host.id, ON_THE_BOX), &own, layer, &over, members.len()));
        }
    }
    let sheet = Arc::make_mut(&mut host.sheet);
    let place = sheet.sections.iter().position(|section| section.name.as_str() == "Geometry").unwrap_or(sheet.sections.len());
    sheet.remove_sections(|section| section.name.as_str() == "Geometry");
    for (after, section) in sections.into_iter().enumerate() {
        sheet.insert_section(place.saturating_add(after), Arc::new(section));
    }
    members
}

/// `members` with the ids after the highest one of the master and of the members it `held`.
fn numbered(members: Vec<Shape>, held: &ShapeList) -> Vec<Arc<Shape>> {
    let highest = held.iter().map(|member| member.id).fold(MASTER_SHAPE_ID, u32::max);
    let ids = highest.saturating_add(1)..;
    members.into_iter().zip(ids).map(|(member, id)| Arc::new(Shape { id, ..member })).collect()
}

/// The member that draws `paths` of `layer` for the shape `host`, standing on the master's box as `stand` says, `place` members after the first of the drawing.
fn member((host, stand): (u32, Stand), own: &Own, layer: &Layer, paths: &[&DrawnPath], place: usize) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    for (name, text) in [("PinX", "Width*0.5"), ("PinY", "Height*0.5"), ("Width", stand.width), ("Height", stand.height)] {
        // On the group's box, and so on the host's: a member that is a host has the whole box of its group.
        set(cells, name, Cell::with_formula(&format!("GUARD(Sheet.{MASTER_SHAPE_ID}!{text})"), None).with_unit("IN"));
    }
    for (name, side, share) in [("LocPinX", "Width", stand.at.0), ("LocPinY", "Height", stand.at.1)] {
        set(cells, name, Cell::with_formula(&format!("{side}*{}", number_text(share)), None).with_unit("IN"));
    }
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        set(cells, flat, plain(0.0));
    }
    // A theme with rounded corners would round each part of the picture on its own.
    set(cells, "Rounding", length(0.0));
    let (fill, line) = (own.fill_of(layer), layer.line.map(|stroke| own.named(stroke.ink)));
    for (cell, value) in fill_cells(host, fill, line).into_iter().chain(line_cells(host, own, layer)) {
        set(cells, cell, value);
    }
    if [fill, line].into_iter().flatten().any(|ink| matches!(ink, Ink::Colour(_))) {
        set(cells, "LockFromGroupFormat", plain(1.0));
    }
    for section in sections_of(paths, fill.is_some()) {
        sheet.push_section(Arc::new(section));
    }
    let name: Arc<str> = Arc::from(format!("Drawing {}", place.saturating_add(1)));
    Shape { name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(MASTER_SHAPE_ID) }
}

/// The cells that fill a member with `ink`, whose own line, if it draws one, is in the ink `line`.
fn fill_cells(host: u32, ink: Option<Ink>, line: Option<Ink>) -> Vec<(&'static str, Cell)> {
    match ink {
        Some(Ink::Fill) => ["FillForegnd", "FillBkgnd", "FillPattern"].map(|cell| (cell, of_host(host, cell))).into(),
        // A solid part has the colour of the shape's line, which is not the member's own where that one keeps a colour of the drawing.
        Some(Ink::Line) if matches!(line, Some(Ink::Colour(_))) => vec![("FillForegnd", of_host(host, "LineColor")), ("FillPattern", plain(1.0))],
        Some(Ink::Line) => vec![("FillForegnd", Cell::with_formula("LineColor", None)), ("FillPattern", plain(1.0))],
        Some(Ink::Colour(colour)) => vec![("FillForegnd", rgb(colour)), ("FillPattern", plain(1.0))],
        None => vec![("FillPattern", plain(0.0))],
    }
}

/// The cells that draw the lines of `layer` in a member. A member that draws none still has the host's colour, which its solid parts take.
fn line_cells(host: u32, own: &Own, layer: &Layer) -> Vec<(&'static str, Cell)> {
    let Some(stroke) = layer.line else { return vec![("LineColor", of_host(host, "LineColor")), ("LinePattern", plain(0.0))] };
    let pattern = plain(if stroke.dashed { 2.0 } else { 1.0 });
    let (colour, pattern) = match own.named(stroke.ink) {
        Ink::Colour(colour) => (rgb(colour), pattern),
        _ => (of_host(host, "LineColor"), if own.draws_as(stroke) { of_host(host, "LinePattern") } else { pattern }),
    };
    let mut cells = vec![("LineColor", colour), ("LinePattern", pattern), ("LineWeight", weight(host, own, stroke))];
    // The ends of a line are round by default, as they are in the drawings.
    if own.capped {
        cells.push(("LineCap", of_host(host, "LineCap")));
    }
    cells
}

/// The cell that reads the cell of the same name of the host.
fn of_host(host: u32, cell: &str) -> Cell {
    Cell::with_formula(&format!("Sheet.{host}!{cell}"), None)
}

/// The weight of the line of `stroke`: a share of the host's line, so that it follows it, or inches for a colour that is not the host's.
fn weight(host: u32, own: &Own, stroke: Stroke) -> Cell {
    let Some(share) = own.share_of_line(stroke) else { return length(stroke.width) };
    let times = if (share - 1.0).abs() < f64::EPSILON { String::new() } else { format!("*{}", number_text(share)) };
    Cell::with_formula(&format!("Sheet.{host}!LineWeight{times}"), None).with_unit("PT")
}

/// A colour of the drawing's own, as the families write one.
fn rgb(colour: u32) -> Cell {
    let [_, r, g, b] = colour.to_be_bytes();
    Cell::with_formula(&format!("RGB({r},{g},{b})"), None)
}

/// [`sections_in`] the whole box.
fn sections_of(paths: &[&DrawnPath], filled: bool) -> Vec<Section> {
    sections_in(paths, filled, Area { x: 0.0, y: 0.0, w: 1.0, h: 1.0 })
}

/// A `Geometry` section for each of `paths` in the part `area` of the box, in relative rows; none is filled where nothing fills the layer (`filled`).
fn sections_in(paths: &[&DrawnPath], filled: bool, area: Area) -> Vec<Section> {
    work::geometry();
    paths
        .iter()
        .zip(0_u32..)
        .map(|(path, ix)| {
            let mut section = flagged_section(ix, path.fill && filled);
            set(&mut section.cells, "NoLine", plain(if path.line { 0.0 } else { 1.0 }));
            for run in path.runs {
                for made in rows_of(run, path.fill, area) {
                    let next = u32::try_from(section.rows.len()).unwrap_or(u32::MAX).saturating_add(1);
                    section.rows.push(row(next, Some(made.0), made.1));
                }
            }
            section
        })
        .collect()
}

/// The rows of a run in the part `area` of the box. A filled path ends with a line on its start, exactly (the catalogue's rule).
fn rows_of(run: &IconPath, fill: bool, area: Area) -> Vec<(&'static str, Vec<(&'static str, Cell)>)> {
    let at = |(x, y): (f64, f64)| [area.x + x * area.w, area.y + y * area.h];
    let start = at(run.start);
    let mut rows = vec![("RelMoveTo", cells_of(&start))];
    rows.extend(run.segs.iter().map(|seg| match *seg {
        IconSeg::Line(x, y) => ("RelLineTo", cells_of(&at((x, y)))),
        IconSeg::Quad(a, b, x, y) => ("RelQuadBezTo", cells_of(&[at((x, y)), at((a, b))].concat())),
        IconSeg::Cubic(a, b, c, d, x, y) => ("RelCubBezTo", cells_of(&[at((x, y)), at((a, b)), at((c, d))].concat())),
    }));
    if fill && !matches!(run.segs.last(), Some(IconSeg::Line(..))) {
        rows.push(("RelLineTo", cells_of(&start)));
    }
    rows
}

/// The cells of a row in relative places: its end, then its control points.
fn cells_of(values: &[f64]) -> Vec<(&'static str, Cell)> {
    ["X", "Y", "A", "B", "C", "D"].into_iter().zip(values).map(|(name, value)| (name, plain(*value))).collect()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/art/tests.rs"]
mod tests;
