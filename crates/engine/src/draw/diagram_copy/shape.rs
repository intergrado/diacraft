//! A shape of a page as a draw.io cell (M-OUT-SHAPE, M-OUT-GEO, M-OUT-FILL and M-OUT-GROUP), the one mapping Copy as draw.io Diagram and Save As share.
//!
//! **The box** is the shape's unturned box, `Width` by `Height` about the middle of its frame on the page, measured from its parent's top left; the **turn** and the **flips** are the
//! shape's on the page, its groups' with its own, folded as a mirror within the box and then a turn (as draw.io draws them). The **outline** is a named one where one fits, else an inline
//! stencil of the path DiaCraft draws (`outline.rs`).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Connect, Member, RowKey, SectionKey, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::kurbo::{Rect, Size};
use diacraft_mxfile::write::{Cell, Shape as Kind, number, share};
use diacraft_mxfile::write_file::FileCell;

use super::outline::{self, Section, Step};
use super::{PX, colour, data, edge, picture, text};
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::drawiofile::Written;
use crate::shown;

/// The longest a case of the summary is, in characters.
const CASE_CHARS: usize = 120;

/// A shape of the page as the walk reaches it: a shape of the page, or a master's member that an instance leaves out (which has no sheet of the instance's, and is read from the master's).
#[derive(Clone, Debug)]
pub(super) struct Node {
    /// The nearest shape that is the page's own.
    pub base: ShapeRef,
    /// The master's members under it, the outermost first; empty for a shape of the page's own.
    pub left_out: Vec<ShapeRef>,
}

impl Node {
    pub(super) fn of(at: ShapeRef) -> Node {
        Node { base: at, left_out: Vec::new() }
    }

    /// The node of a member of this one.
    pub(super) fn child(&self, member: Member) -> Node {
        let (at, local) = match member {
            Member::Local(at) => (at, true),
            Member::Omitted(at) => (at, false),
        };
        if local && self.left_out.is_empty() {
            return Node::of(at);
        }
        let mut left_out = self.left_out.clone();
        left_out.push(at);
        Node { base: self.base.clone(), left_out }
    }

    /// The shape itself.
    pub(super) fn at(&self) -> &ShapeRef {
        self.left_out.last().unwrap_or(&self.base)
    }

    pub(super) fn sheet(&self) -> SheetRef {
        SheetRef::Shape(self.at().clone())
    }

    /// A point of the shape's frame on the page.
    pub(super) fn to_page(&self, reader: &Reader<'_>, p: P) -> P {
        let p = self.left_out.iter().rev().fold(p, |p, at| reader.pose(&SheetRef::Shape(at.clone())).up(p));
        reader.to_page(&self.base, p)
    }

    /// A point of the frame of the shape's parent (where its pin and ends are) on the page.
    pub(super) fn parent_to_page(&self, reader: &Reader<'_>, p: P) -> P {
        if self.left_out.is_empty() {
            return reader.parent_to_page(&self.base, p);
        }
        let p = self.left_out.iter().rev().skip(1).fold(p, |p, at| reader.pose(&SheetRef::Shape(at.clone())).up(p));
        reader.to_page(&self.base, p)
    }

    /// The flips of the shape on the page: an odd number of `FlipX` (or `FlipY`) among it and its groups is a flip.
    pub(super) fn flips(&self, reader: &Reader<'_>) -> (bool, bool) {
        let chain = (1..=self.base.path.len())
            .filter_map(|k| Some(ShapeRef { owner: self.base.owner, path: self.base.path.get(..k)?.to_vec() }))
            .chain(self.left_out.iter().cloned());
        chain.fold((false, false), |(x, y), at| {
            let sheet = SheetRef::Shape(at);
            (x != (reader.number(&sheet, "FlipX") != 0.0), y != (reader.number(&sheet, "FlipY") != 0.0))
        })
    }

    /// The turn of the shape on the page, in radians counterclockwise from `0` to a whole turn, with its flips taken away (a mirror within the box, then the turn).
    pub(super) fn turn(&self, reader: &Reader<'_>) -> f64 {
        let a = self.to_page(reader, (0.0, 0.0));
        let b = self.to_page(reader, (1.0, 0.0));
        let (flip_x, _) = self.flips(reader);
        let (dx, dy) = if flip_x { (a.0 - b.0, a.1 - b.1) } else { (b.0 - a.0, b.1 - a.1) };
        let turn = dy.atan2(dx).rem_euclid(std::f64::consts::TAU);
        if turn.is_finite() && (turn - std::f64::consts::TAU).abs() >= 1e-9 { turn } else { 0.0 }
    }
}

/// What the walk of a page keeps while it maps the shapes.
pub(super) struct Mapper<'a, 'd> {
    pub reader: &'a Reader<'d>,
    pub look: &'a crate::formatting::LookReader<'d, 'static>,
    /// The page's height in its drawing units.
    pub height: f64,
    /// The cell id of each shape written, by its `ID`.
    pub ids: HashMap<u32, String>,
    /// Where each shape of the page is, by its `ID`: found in one walk of the page, and not once for each shape a command names.
    pub refs: HashMap<u32, ShapeRef>,
    /// The `Connect` rows of the page whose connector is written, by the connector's `ID`: one pass over the page's rows.
    pub glue: HashMap<u32, Vec<Connect>>,
    /// For each shape glued to, the box its cell is when that is not its own frame, and whether it is an edge ([`edge::written_box`]), found once.
    pub boxes: HashMap<u32, Option<(Rect, bool)>>,
    /// The cell id of each page written, by its `ID`.
    pub page_ids: data::PageIds,
    pub pictures: picture::Pictures<'d>,
    pub written: Written,
    /// The `Geometry` rows the write may still read.
    pub rows: &'a outline::RowBudget,
    /// The `Connection` rows the write may still read.
    pub point_rows: &'a outline::RowBudget,
    /// The `Prop` rows the write may still read.
    pub data_rows: &'a outline::RowBudget,
}

impl<'a, 'd> Mapper<'a, 'd> {
    pub(super) fn n(&self, sheet: &SheetRef, name: &str) -> f64 {
        let n = self.reader.number(sheet, name);
        if n.is_finite() { n } else { 0.0 }
    }

    /// A paint setting as it is drawn, including a cell whose saved value is a theme marker.
    pub(super) fn paint_number(&self, sheet: &SheetRef, name: &str) -> f64 {
        self.look.num(sheet, &CellAddr::direct(name), 0.0)
    }

    fn paint_colour(&self, sheet: &SheetRef, name: &str) -> Option<String> {
        self.look.colour(sheet, &CellAddr::direct(name)).map(|colour| colour.hex().to_ascii_uppercase())
    }

    /// A point of the page in px, y down from the page's top, less `origin`.
    pub(super) fn px(&self, p: P, origin: P) -> P {
        (p.0 * PX - origin.0, (self.height - p.1) * PX - origin.1)
    }

    /// What names a shape in the summary: its name, or `Sheet.<ID>`.
    pub(super) fn case(&self, shape: &Shape) -> String {
        let name = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
        name.map_or_else(|| format!("Sheet.{}", shape.id), |n| shown(n, CASE_CHARS))
    }

    /// Counts one case of `class` for `shape`.
    pub(super) fn count(&mut self, class: &'static str, shape: &Shape) {
        let case = self.case(shape);
        self.written.note(class, || case);
    }

    /// The cell of the shape of `node`, with the id `id` and the parent `parent`, its place measured from `origin` (px).
    pub(super) fn cell(&mut self, node: &Node, id: String, parent: String, origin: P) -> Result<FileCell, Problem> {
        let reader = self.reader;
        let sheet = node.sheet();
        let shape: &'d Arc<Shape> = reader.resolver().shape(node.at()).ok_or_else(|| Problem::failed("a shape of the page is not in the drawing"))?;
        let (wrapper, link, props) = data::wrapper(reader, node.at(), &self.page_ids, &mut self.written, self.data_rows)?;
        let label = text::label(reader, node, &props, &mut self.written);
        self.count_losses(&sheet, shape);
        let place = Place { node, id, parent, origin, shape, sheet };
        let (mut cell, label_place, visible) = if reader.is_one_d(&place.sheet) { self.one_d(place, label)? } else { self.two_d(place, label)? };
        cell.link = link;
        Ok(FileCell { cell, wrapper, label_place, visible })
    }

    /// The losses a shape is counted for, whatever it is: behaviour, protection the file has no place for, and a container or list.
    fn count_losses(&mut self, sheet: &SheetRef, shape: &Shape) {
        if self.has_behaviour(sheet) {
            self.count("drawio_write_behaviour_dropped", shape);
        }
        if other_locks(self, sheet) {
            self.count("drawio_write_lock_dropped", shape);
        }
        let structure = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
        let kind = self.reader.resolver().resolve(sheet, &structure).and_then(|found| self.reader.worked().text_of(sheet, &structure, &found));
        if kind.is_some_and(|t| matches!(t.trim(), "Container" | "List")) {
            self.count("drawio_write_container_flattened", shape);
        }
    }

    fn has_behaviour(&self, sheet: &SheetRef) -> bool {
        let rows = |name: &str| match self.reader.resolver().effective_rows_within(sheet, &SectionKey::new(name, None), 1) {
            Some(Ok(rows)) => !rows.is_empty(),
            Some(Err(_)) => true,
            None => false,
        };
        rows("Actions") || rows("Control") || rows("ActionTag") || double_click_is_its_own(self.reader, sheet)
    }

    /// The keys of a shape's fill.
    pub(super) fn fill(&mut self, sheet: &SheetRef, shape: &Shape, sections: &[Section], style: &mut Vec<(&'static str, String)>) {
        let no_fill = !sections.is_empty() && sections.iter().all(|s| s.no_fill);
        let pattern = self.paint_number(sheet, "FillPattern").round();
        if no_fill || pattern == 0.0 {
            style.push(("fillColor", "none".to_owned()));
            return;
        }
        if self.paint_number(sheet, "FillGradientEnabled") != 0.0 {
            self.gradient(sheet, shape, style);
        } else {
            if pattern != 1.0 {
                self.count("drawio_write_fill_pattern", shape);
            }
            if let Some(colour) = self.paint_colour(sheet, "FillForegnd") {
                style.push(("fillColor", colour));
            }
        }
        opacity(self, sheet, "FillForegndTrans", "fillOpacity", style);
    }

    /// A gradient as the two colours and the nearest of the four directions the file holds, counted where that is not what the shape draws.
    fn gradient(&mut self, sheet: &SheetRef, shape: &Shape, style: &mut Vec<(&'static str, String)>) {
        let stops = gradient_stops(self.reader, self.look, sheet);
        let degrees = self.paint_number(sheet, "FillGradientAngle").to_degrees().rem_euclid(360.0);
        let quarter = ((degrees / 90.0).round() as i64).rem_euclid(4);
        let exact = self.paint_number(sheet, "FillGradientDir") == 0.0 && stops.len() == 2 && (degrees - (degrees / 90.0).round() * 90.0).abs() < 0.5;
        if !exact {
            self.count("drawio_write_gradient_approximated", shape);
        }
        let first = stops.first().cloned().or_else(|| self.paint_colour(sheet, "FillForegnd"));
        let Some(first) = first else { return };
        let last = stops.last().cloned().unwrap_or_else(|| first.clone());
        style.push(("fillColor", first));
        style.push(("gradientColor", last));
        style.push(("gradientDirection", ["east", "south", "west", "north"][quarter as usize % 4].to_owned()));
    }

    /// The keys of a shape's line. `effect` is set when the line pattern is one the file does not have.
    pub(super) fn line(&self, sheet: &SheetRef, none: bool, style: &mut Vec<(&'static str, String)>, effect: &mut bool) {
        let pattern = self.paint_number(sheet, "LinePattern").round();
        if none || pattern == 0.0 {
            style.push(("strokeColor", "none".to_owned()));
            return;
        }
        if let Some(colour) = self.paint_colour(sheet, "LineColor") {
            style.push(("strokeColor", colour));
        }
        style.push(("strokeWidth", number(self.paint_number(sheet, "LineWeight") * PX)));
        if pattern > 1.0 {
            style.push(("dashed", "1".to_owned()));
            match diacraft_render::line_pattern_lengths(pattern as i64) {
                Some(lengths) => style.push(("dashPattern", lengths.iter().map(|n| number(*n)).collect::<Vec<_>>().join(" "))),
                None => *effect = true,
            }
        }
        opacity(self, sheet, "LineColorTrans", "strokeOpacity", style);
    }

    /// The shadow key and the count of effects the file has no place for, a shape once.
    pub(super) fn shadow_and_effects(&mut self, sheet: &SheetRef, shape: &Shape, style: &mut Vec<(&'static str, String)>, mut effect: bool) {
        if self.n(sheet, "ShdwPattern") != 0.0 {
            style.push(("shadow", "1".to_owned()));
            self.count("drawio_write_shadow_approximated", shape);
        }
        let set = |name: &str| self.n(sheet, name) != 0.0;
        effect = effect
            || self.n(sheet, "GlowSize") > 0.0
            || self.n(sheet, "SoftEdgesSize") > 0.0
            || self.n(sheet, "ReflectionSize") > 0.0
            || set("BevelTopType")
            || set("BevelBottomType")
            || set("RotationXAngle")
            || set("RotationYAngle")
            || set("RotationZAngle")
            || set("SketchEnabled");
        if effect {
            self.count("drawio_write_effect_dropped", shape);
        }
    }

    /// The connection points: each `Connection` row as shares of the box from its top left, in order; `[]` for none. `None` when the shape is past its own
    /// [`MAX_ROWS`](super::MAX_ROWS) or past what is left of the drawing's budget: it is written with no `points` key, so the editor offers its own points, and counted once for
    /// the shape.
    pub(super) fn points(&mut self, sheet: &SheetRef, shape: &Shape, w: f64, h: f64) -> Option<String> {
        let key = SectionKey::new("Connection", None);
        let Some(held) = self.reader.resolver().rows_held(sheet, &key) else { return Some("[]".to_owned()) };
        if held > super::MAX_ROWS || held > self.point_rows.left() {
            self.count("drawio_write_points_dropped", shape);
            return None;
        }
        let rows = match self.reader.resolver().effective_rows_within(sheet, &key, super::MAX_ROWS) {
            Some(Ok(rows)) => rows,
            Some(Err(_)) => {
                self.count("drawio_write_points_dropped", shape);
                return None;
            }
            None => return Some("[]".to_owned()),
        };
        self.point_rows.take(held);
        let mut out = Vec::new();
        for row in &rows {
            let value = |name: &str| self.reader.addr_number(sheet, &CellAddr::in_row("Connection", None, row.key.clone(), name));
            let x = if w.abs() > 1e-12 { value("X") / w } else { 0.0 };
            let y = if h.abs() > 1e-12 { 1.0 - value("Y") / h } else { 0.0 };
            out.push(format!("[{},{}]", share(x), share(y)));
        }
        Some(format!("[{}]", out.join(",")))
    }

    /// The connection points of a shape whose cell is the box `rect` (page px) and not its own frame: each `Connection` row's place on the page as shares of that box. `None` as
    /// [`Mapper::points`] gives it.
    pub(super) fn points_in(&mut self, node: &Node, sheet: &SheetRef, shape: &Shape, rect: diacraft_geom::kurbo::Rect) -> Option<String> {
        let key = SectionKey::new("Connection", None);
        let Some(held) = self.reader.resolver().rows_held(sheet, &key) else { return Some("[]".to_owned()) };
        if held > super::MAX_ROWS || held > self.point_rows.left() {
            self.count("drawio_write_points_dropped", shape);
            return None;
        }
        let rows = match self.reader.resolver().effective_rows_within(sheet, &key, super::MAX_ROWS) {
            Some(Ok(rows)) => rows,
            Some(Err(_)) => {
                self.count("drawio_write_points_dropped", shape);
                return None;
            }
            None => return Some("[]".to_owned()),
        };
        self.point_rows.take(held);
        let mut out = Vec::new();
        for row in &rows {
            let value = |name: &str| self.reader.addr_number(sheet, &CellAddr::in_row("Connection", None, row.key.clone(), name));
            let at = self.px(node.to_page(self.reader, (value("X"), value("Y"))), (0.0, 0.0));
            let x = if rect.width() > 1e-12 { (at.0 - rect.x0) / rect.width() } else { 0.0 };
            let y = if rect.height() > 1e-12 { (at.1 - rect.y0) / rect.height() } else { 0.0 };
            out.push(format!("[{},{}]", share(x), share(y)));
        }
        Some(format!("[{}]", out.join(",")))
    }

    /// The box the cell of the shape `id` is when that is not its own frame, and whether it is an edge, found once for the shape.
    fn written_box(&mut self, id: u32) -> Option<(Rect, bool)> {
        if let Some(held) = self.boxes.get(&id) {
            return *held;
        }
        let at = self.refs.get(&id)?.clone();
        let found = edge::written_box(self, &at, id);
        self.boxes.insert(id, found);
        found
    }

    /// Whether an end glued to connection point `index` of shape `id` floats on it: the point is the middle of the shape's own path and the shape is written as an edge.
    pub(super) fn floats_on(&mut self, id: u32, index: u32) -> bool {
        let Some(sheet) = self.refs.get(&id).map(|at| SheetRef::Shape(at.clone())) else { return false };
        edge::is_middle(self, &sheet, index) && self.written_box(id).is_some_and(|(_, edge)| edge)
    }

    /// The place `at` (page px) as shares of the box the cell of the shape `id` is, from the top left: `None` for a shape whose cell is its own frame.
    pub(super) fn share_in_box(&mut self, id: u32, at: P) -> Option<P> {
        self.written_box(id).map(|(rect, _)| share_of(rect, at))
    }

    /// Where connection point `index` of shape `id` is, as shares of the box its cell is, from the top left: its own frame's, or for a curve written as a vertex its path's box,
    /// as its `points` are.
    pub(super) fn point_share(&mut self, id: u32, index: u32) -> Option<P> {
        let at = self.refs.get(&id)?.clone();
        let rect = self.written_box(id).map(|(rect, _)| rect);
        // The points are on the page.
        let point = self.reader.connection_points_within(&at, super::MAX_ROWS)?.into_iter().find(|p| p.index == index)?;
        if let Some(rect) = rect {
            return Some(share_of(rect, self.px((point.x, point.y), (0.0, 0.0))));
        }
        Some(self.frame_share(&at, (point.x, point.y)))
    }

    /// Where the place `at` of the page (drawing units, y up) is in the own frame of shape `id`, as shares of its box from the top left: `None` for a shape whose cell is not its own
    /// frame (a one-dimensional one, written as an edge or as a vertex of its path). The shape's turn and flips are taken back, as draw.io puts them on a constraint point again.
    pub(super) fn share_in_frame(&mut self, id: u32, at: P) -> Option<P> {
        let shape = self.refs.get(&id)?.clone();
        if self.written_box(id).is_some() {
            return None;
        }
        Some(self.frame_share(&shape, at))
    }

    /// The place `at` of the page (drawing units) carried back into the own frame of `shape`, as shares of its box from the top left.
    fn frame_share(&self, shape: &ShapeRef, at: P) -> P {
        let sheet = SheetRef::Shape(shape.clone());
        let (w, h) = (self.n(&sheet, "Width"), self.n(&sheet, "Height"));
        let (x, y) = self.reader.pose(&sheet).down(self.reader.point_from_page(shape, at));
        let over = |v: f64, size: f64| if size.abs() > 1e-12 { v / size } else { 0.0 };
        (over(x, w), if h.abs() > 1e-12 { 1.0 - over(y, h) } else { 0.0 })
    }

    /// The `locked` and other keys of protection, and `aspect=fixed` for `LockAspect` (S-R21): a connector's cell takes the same keys, which DiaCraft's reader takes from
    /// its edges too.
    pub(super) fn locks(&self, sheet: &SheetRef, style: &mut Vec<(&'static str, String)>) {
        let locked = |name: &str| self.n(sheet, name) != 0.0;
        let all = ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"];
        if all.iter().all(|name| locked(name)) {
            style.push(("locked", "1".to_owned()));
        } else {
            for (keys, key) in [
                (&["LockMoveX", "LockMoveY"][..], "movable"),
                (&["LockWidth", "LockHeight"][..], "resizable"),
                (&["LockRotate"][..], "rotatable"),
                (&["LockDelete"][..], "deletable"),
                (&["LockTextEdit"][..], "editable"),
            ] {
                if keys.iter().all(|name| locked(name)) {
                    style.push((key, "0".to_owned()));
                }
            }
        }
        if locked("LockAspect") {
            style.push(("aspect", "fixed".to_owned()));
        }
    }

    /// Whether the shape is not to be seen: every `Geometry` section has `NoShow` and its text `HideText`.
    pub(super) fn is_hidden(&self, sheet: &SheetRef) -> bool {
        if self.n(sheet, "HideText") == 0.0 {
            return false;
        }
        let Some(Ok(keys)) = self.reader.resolver().effective_sections_within(sheet, "Geometry", 1_024) else { return false };
        keys.iter().all(|key| self.reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, "NoShow")) != 0.0)
    }
}

/// The place `at` as shares of the box `rect`, from its top left. A box of no height or width (a line, or its frame) has the place at the start of it: what is left of a turn's rounding
/// is no size.
fn share_of(rect: Rect, at: P) -> P {
    let share = |v: f64, from: f64, size: f64| if size > 1e-6 { (v - from) / size } else { 0.0 };
    (share(at.0, rect.x0, rect.width()), share(at.1, rect.y0, rect.height()))
}

/// Locks that the file has no place for, any of which is set.
fn other_locks(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> bool {
    let locked = |name: &str| mapper.n(sheet, name) != 0.0;
    let all = ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"];
    let whole = all.iter().all(|name| locked(name));
    let half = !whole && (locked("LockMoveX") != locked("LockMoveY") || locked("LockWidth") != locked("LockHeight") || locked("LockSelect"));
    half || [
        "LockBegin",
        "LockEnd",
        "LockCrop",
        "LockFormat",
        "LockGroup",
        "LockCustProp",
        "LockVtxEdit",
        "LockCalcWH",
        "LockFromGroupFormat",
        "LockThemeColors",
        "LockThemeEffects",
        "LockThemeConnectors",
        "LockThemeFonts",
        "LockThemeIndex",
        "LockReplace",
        "LockVariation",
    ]
    .iter()
    .any(|name| locked(name))
}

/// Whether the shape's double click does something of its own: a formula that is not the default's call.
fn double_click_is_its_own(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let Some(found) = reader.resolver().resolve(sheet, &CellAddr::direct("EventDblClick")) else { return false };
    let Some(diacraft_doc::FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { return false };
    match &formula.ast {
        Ok(diacraft_formula::Expr::Call(call)) => !["OPENTEXTWIN", "_OPENTEXTWIN", "DEFAULTEVENT"].iter().any(|name| call.is(name)),
        Ok(diacraft_formula::Expr::Number(_)) => false,
        _ => true,
    }
}

/// The colour a cell holds as `#RRGGBB`, a theme's colour too (the renderer's reading, where the saved value is no colour of its own).
pub(super) fn paint(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    paint_at(reader, sheet, &CellAddr::direct(name))
}

pub(super) fn paint_at(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    if let Some(colour) = colour(reader, sheet, addr) {
        return Some(colour);
    }
    reader.resolver().resolve(sheet, addr)?.value.cell.and_then(|c| c.value.as_ref())?;
    match diacraft_render::read_cell(reader.doc(), sheet, addr) {
        diacraft_render::CellValue::Color(c) => Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)),
        diacraft_render::CellValue::Num(n) if n.is_finite() && (0.0..1.0e9).contains(&n) => {
            reader.doc().color(n.round() as i64).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
        }
        _ => None,
    }
}

/// The `…Opacity` key of the transparency a cell holds: 100 times what is left, a whole number, only when below 100 (S-W2).
fn opacity(mapper: &Mapper<'_, '_>, sheet: &SheetRef, cell: &str, key: &'static str, style: &mut Vec<(&'static str, String)>) {
    let t = mapper.paint_number(sheet, cell).clamp(0.0, 1.0);
    let left = (100.0 * (1.0 - t)).round();
    if left < 100.0 {
        style.push((key, number(left)));
    }
}

/// The colours of the gradient's stops, in the order of their positions.
fn gradient_stops(reader: &Reader<'_>, look: &crate::formatting::LookReader<'_, '_>, sheet: &SheetRef) -> Vec<String> {
    let Some(Ok(rows)) = reader.resolver().effective_rows_within(sheet, &SectionKey::new("FillGradient", None), 100) else { return Vec::new() };
    let mut stops: Vec<(f64, String)> = rows
        .iter()
        .filter_map(|row| {
            let addr = |name: &str| CellAddr::in_row("FillGradient", None, row.key.clone(), name);
            let position = look.num(sheet, &addr("GradientStopPosition"), 0.0);
            look.colour(sheet, &addr("GradientStopColor")).map(|c| (position, c.hex().to_ascii_uppercase()))
        })
        .collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    stops.into_iter().map(|s| s.1).collect()
}

/// Where a cell is placed and what it is.
pub(super) struct Place<'n, 'd> {
    pub node: &'n Node,
    pub id: String,
    pub parent: String,
    pub origin: P,
    pub shape: &'d Arc<Shape>,
    pub sheet: SheetRef,
}

impl<'d> Mapper<'_, 'd> {
    /// A two-dimensional shape: a vertex.
    fn two_d(&mut self, place: Place<'_, 'd>, label: text::Label) -> Result<(Cell, Option<diacraft_mxfile::write_file::LabelPlace>, bool), Problem> {
        let reader = self.reader;
        let Place { node, id, parent, origin, shape, sheet } = place;
        let (w, h) = (self.n(&sheet, "Width"), self.n(&sheet, "Height"));
        let centre = self.px(node.to_page(reader, (w / 2.0, h / 2.0)), origin);
        let (width, height) = (w.abs() * PX, h.abs() * PX);
        let kind = Kind::Vertex { x: centre.0 - width / 2.0, y: centre.1 - height / 2.0, width, height };
        let (head, tail) = label.style.split_at(usize::from(label.html));
        let mut style: Vec<(&'static str, String)> = head.to_vec();
        let (sections, cut) = outline::shown(reader, &sheet, self.rows);
        let has_members = shape.kind == ShapeType::Group && reader.resolver().effective_members(node.at()).is_some_and(|m| !m.is_empty());
        let size = Size::new(w, h);
        let mut group = false;
        let media = shape.foreign.as_ref().and_then(|f| f.picture.as_ref().map(|media| (f, media)));
        let mut picture_line_only = false;
        if let Some((foreign, media)) = media {
            if foreign.attr("ForeignType") == Some("Object") {
                self.count("drawio_write_object_as_picture", shape);
            }
            match self.pictures.address(media) {
                Some(address) => {
                    style.push(("shape", "image".to_owned()));
                    style.push(("imageAspect", "0".to_owned()));
                    style.push(("image", address.to_string()));
                }
                None => {
                    self.count("drawio_write_picture_dropped", shape);
                    style.push(("rounded", "0".to_owned()));
                    picture_line_only = true;
                }
            }
        } else if has_members && sections.is_empty() && !cut && stand_in(reader, &sheet).is_none() {
            style.push(("group", String::new()));
            group = true;
        } else {
            self.outline(&sheet, shape, &sections, cut, size, &mut style);
        }
        if let Some(points) = self.points(&sheet, shape, w, h) {
            style.push(("points", points));
        }
        let turn = node.turn(reader);
        if turn.abs() > 1e-9 {
            style.push(("rotation", number((-turn).to_degrees().rem_euclid(360.0))));
        }
        let (flip_x, flip_y) = node.flips(reader);
        for (flip, key) in [(flip_x, "flipH"), (flip_y, "flipV")] {
            if flip {
                style.push((key, "1".to_owned()));
            }
        }
        self.locks(&sheet, &mut style);
        let mut effect = false;
        if !group {
            if picture_line_only {
                style.push(("fillColor", "none".to_owned()));
            } else if media.is_none() {
                if sections.is_empty() && !cut {
                    style.push(("fillColor", "none".to_owned()));
                } else {
                    self.fill(&sheet, shape, &sections, &mut style);
                }
            }
            let no_line = sections.is_empty() && !cut && media.is_none() || !sections.is_empty() && sections.iter().all(|s| s.no_line);
            self.line(&sheet, no_line, &mut style, &mut effect);
            self.shadow_and_effects(&sheet, shape, &mut style, effect);
        }
        if !(group && label.value.is_empty()) {
            if !tail.iter().any(|(key, _)| *key == "whiteSpace") {
                style.push(("whiteSpace", "wrap".to_owned()));
            }
            style.extend_from_slice(tail);
        }
        let visible = !self.is_hidden(&sheet);
        Ok((Cell { id, parent, label: label.value, style, link: None, shape: kind }, None, visible))
    }

    /// The keys of the outline of a shape that is no picture (M-OUT-GEO).
    fn outline(&mut self, sheet: &SheetRef, shape: &Shape, sections: &[Section], cut: bool, size: Size, style: &mut Vec<(&'static str, String)>) {
        let reader = self.reader;
        let rounding = self.n(sheet, "Rounding").max(0.0);
        let walked: Vec<Option<Vec<Step>>> = outline::walk_all(sections, size);
        // An outline that was not all read is no named one, whatever is left of it: it is the box, counted.
        let named = match (sections, walked.as_slice()) {
            ([section], [Some(steps)]) if !cut => outline::named(section, steps, size, rounding),
            _ => None,
        };
        let is_box = named.as_ref().is_some_and(|keys| keys.iter().any(|(k, _)| *k == "rounded"));
        if let Some((name, icon)) = stand_in(reader, sheet)
            && (sections.is_empty() && !cut || is_box)
        {
            style.push(("shape", name));
            if let Some((key, value)) = icon {
                style.push((key, value));
            }
            style.extend(named.into_iter().flatten().filter(|(k, v)| !(*k == "rounded" && v == "0")));
            return;
        }
        if sections.is_empty() && !cut {
            style.push(("text", String::new()));
            return;
        }
        if let Some(keys) = named {
            style.extend(keys);
            return;
        }
        let has_fill = self.paint_number(sheet, "FillPattern") != 0.0;
        let has_line = self.paint_number(sheet, "LinePattern") != 0.0;
        let mut parts = Vec::new();
        let mut failed = cut;
        for (section, steps) in sections.iter().zip(walked) {
            let Some(steps) = steps else {
                failed = true;
                continue;
            };
            let steps = outline::rounded(steps, rounding);
            parts.extend(outline::part(section, &steps, size, outline::own_px(size.height), has_fill, has_line));
        }
        if !failed && parts.is_empty() {
            style.push(("text", String::new()));
            return;
        }
        let value = (!failed)
            .then(|| outline::stencil(size.width.abs() * PX, size.height.abs() * PX, parts))
            .and_then(|stencil| diacraft_mxfile::write_stencil::stencil_value(&stencil).ok());
        match value {
            Some(value) => style.push(("shape", value)),
            None => {
                self.count("drawio_write_outline_as_box", shape);
                style.push(("rounded", "0".to_owned()));
            }
        }
    }

    /// The vertex or edge of a one-dimensional shape (`edge.rs`).
    fn one_d(&mut self, place: Place<'_, '_>, label: text::Label) -> Result<(Cell, Option<diacraft_mxfile::write_file::LabelPlace>, bool), Problem> {
        let visible = !self.is_hidden(&place.sheet);
        let (cell, label_place) = edge::cell(self, place, label)?;
        Ok((cell, label_place, visible))
    }
}

/// The draw.io shape name a stand-in keeps (M-KEEP), and its icon key and value.
fn stand_in(reader: &Reader<'_>, sheet: &SheetRef) -> Option<(String, Option<(&'static str, String)>)> {
    let user = |name: &str| {
        let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
        let found = reader.resolver().resolve(sheet, &addr)?;
        reader.worked().text_of(sheet, &addr, &found).filter(|t| !t.is_empty())
    };
    let name = user("drawio_shape")?;
    let icon = user("drawio_icon").map(|value| {
        let key = match user("drawio_icon_key").as_deref() {
            Some("resIcon") => "resIcon",
            Some("prIcon") => "prIcon",
            Some("grIcon") => "grIcon",
            // A drawing read before the reader kept the key: by the shape's name.
            _ if name.ends_with("productIcon") => "prIcon",
            _ if name.contains(".group") => "grIcon",
            _ => "resIcon",
        };
        (key, value)
    });
    Some((name, icon))
}
