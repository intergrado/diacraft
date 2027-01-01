//! What the walk of a page keeps while it maps the shapes.

mod bpmn_words;
mod dark;
mod end_keys;
mod figure;
mod kept_name;
mod losses;
mod marks;
mod paint;
mod params;
mod phases;
mod shares;
mod stems;

pub(in crate::draw::copy::diagram_copy) use self::bpmn_words::said_by_style;
pub(in crate::draw::copy::diagram_copy) use self::end_keys::spacings;
use self::figure::NamedFigure;
pub(in crate::draw::copy::diagram_copy) use self::kept_name::{keeps_library_name, user_text};
use self::kept_name::{library_keys, stand_in};
pub(in crate::draw::copy::diagram_copy) use self::paint::{gradient_stops, gradient_stops_of, paint, paint_at};
pub(in crate::draw::copy::diagram_copy) use self::stems::Stems;

use super::super::PX;
use super::super::apart;
use super::super::data;
use super::super::drawn::{self, Outline};
use super::super::edge;
use super::super::front;
use super::super::lane;
use super::super::line_jumps::PageJumps;
use super::super::outline;
use super::super::outline::Section;
use super::super::outline::Step;
use super::super::picture;
use super::super::text;
use super::super::tied;
use super::{Node, case_name};
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::{shown_parts_with, shows_something};
use crate::drawiofile::Written;
use diacraft_doc::Connect;
use diacraft_doc::Shape;
use diacraft_doc::ShapeRef;
use diacraft_doc::ShapeType;
use diacraft_doc::SheetRef;
use diacraft_geom::kurbo::Affine;
use diacraft_geom::kurbo::Rect;
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::library;
use diacraft_mxfile::style::Direction;
use diacraft_mxfile::write::Cell;
use diacraft_mxfile::write::number;
use diacraft_mxfile::write_file::FileCell;
use diacraft_mxfile::write_file::Wrapper;
use diacraft_render::PatternDashes;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

/// The lock cells that together lock a shape.
const LOCK_CELLS: [&str; 8] = ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"];

/// The `LinePattern` of a line that a master draws.
const PATTERN_MASTER: f64 = 254.0;

/// What the walk of a page keeps while it maps the shapes.
pub(in crate::draw::copy::diagram_copy) struct Mapper<'a, 'd> {
    pub reader: &'a Reader<'d>,
    /// The page's size in its drawing units, and its scale.
    pub page: super::super::pages::Sheet,
    /// The cell id of each shape written, by its `ID`.
    pub ids: HashMap<u32, String>,
    /// Where each shape of the page is, by its `ID`: found in one walk of the page, and not once for each shape a command names.
    pub refs: HashMap<u32, ShapeRef>,
    /// The `Connect` rows of the page whose connector is written, by the connector's `ID`: one pass over the page's rows.
    pub glue: HashMap<u32, Vec<Connect>>,
    /// The shapes a `Connect` row of the page ends on.
    pub glued_to: HashSet<u32>,
    /// For each shape glued to, the box its cell is when that is not its own frame, and whether it is an edge ([`edge::written_box`]), found once.
    pub boxes: HashMap<u32, Option<(Rect, bool)>>,
    /// For each shape glued to, the direction by which draw.io turns the fixed points of its cell ([`shares`]), found once.
    pub turns: HashMap<u32, Direction>,
    pub stems: Stems,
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
    /// What the write may still spend on kept labels (M-KEEP).
    pub kept_budget: &'a text::KeptBudget,
    /// Whether each shape looked at is hidden, by where it stands, with the depth at which that answer holds.
    pub hidden: RefCell<HashMap<ShapeRef, (bool, usize)>>,
    /// The dashes of each line pattern master that a line names, by the master's `ID`, found once; `None` for one that is no dash.
    pub dashes: RefCell<HashMap<u32, Option<PatternDashes>>>,
    /// The shapes whose words the layers of the page hide (`layers.rs`), a layer the file cannot say it of: their labels are written hidden.
    pub unseen: HashSet<ShapeRef>,
    /// The page's line jumps, found once, at the first connector that asks.
    pub line_jumps: Option<PageJumps>,
}

/// Where a cell is placed and what it is.
pub(in crate::draw::copy::diagram_copy) struct Place<'n, 'd> {
    pub node: &'n Node,
    pub id: String,
    pub parent: String,
    pub origin: P,
    pub shape: &'d Arc<Shape>,
    pub sheet: SheetRef,
}

/// A shape's own cell, where its connector label sits and whether it shows.
pub(in crate::draw::copy::diagram_copy) type Drawn = (Cell, Option<diacraft_mxfile::write_file::LabelPlace>, bool);

impl<'a, 'd> Mapper<'a, 'd> {
    pub(in crate::draw::copy::diagram_copy) fn n(&self, sheet: &SheetRef, name: &str) -> f64 {
        let n = self.reader.number(sheet, name);
        if n.is_finite() { n } else { 0.0 }
    }

    /// A point of the page in px, y down from the page's top, less `origin`.
    pub(in crate::draw::copy::diagram_copy) fn px(&self, p: P, origin: P) -> P {
        (p.0 * PX - origin.0, (self.page.height - p.1) * PX - origin.1)
    }

    /// Counts one case of `class` for `shape`.
    pub(in crate::draw::copy::diagram_copy) fn count(&mut self, class: &'static str, shape: &Shape) {
        self.written.note(class, || case_name(shape));
    }

    /// The cell of the shape of `node`, with the id `id` and the parent `parent`, its place measured from `origin` (px), and the label cell that follows it for a connector
    /// whose text is turned on the page. A label tied to a connector's route is that connector's label cell and has its parent instead ([`tied`]).
    pub(in crate::draw::copy::diagram_copy) fn cell(
        &mut self,
        node: &Node,
        id: String,
        parent: String,
        origin: P,
        fronted: bool,
    ) -> Result<(FileCell, Option<FileCell>), Problem> {
        let reader = self.reader;
        let sheet = node.sheet();
        let shape: &'d Arc<Shape> = reader.resolver().shape(node.at()).ok_or_else(|| Problem::failed("a shape of the page is not in the drawing"))?;
        let (mut wrapper, link, props) = data::wrapper(reader, node.at(), &self.page_ids, &mut self.written, self.data_rows)?;
        // A one-dimensional group glued at neither end is a group, written and its text placed as any group's, and a draw.io arrow that is a line here is a box again; every other
        // one-dimensional shape is a line.
        let way = edge::group_way(self, node, shape);
        edge::count_control_glue(self, node, shape);
        let boxed = is_boxed_line(self, node, &sheet, shape).then(|| node.boxed());
        let one_d = boxed.is_none() && reader.is_one_d(&sheet) && way != Some(edge::GroupWay::Group);
        let node = boxed.as_ref().unwrap_or(node);
        let wrapped = link.is_some() || wrapper != Wrapper::default();
        let (tied, figure) = tied::of(self, node, shape, wrapped, !one_d && way.is_none());
        // An annotation that was opened turned by a `direction` is written by its name with it, and its box, turn and flips said against it.
        let turned = if one_d || tied.is_some() { None } else { self.turned_node(node, &sheet, shape) };
        let node = turned.as_ref().unwrap_or(node);
        // A label cell's text is placed as a connector's: its box does not hold it as a shape's does.
        let line_like = one_d || tied.is_some();
        let about = if line_like || boxed.is_some() || turned.is_some() { None } else { self.about_face_node(node, &sheet, shape) };
        let node = about.as_ref().unwrap_or(node);
        let hidden = self.is_hidden(&sheet);
        let (sections, cut) = if line_like { (Vec::new(), false) } else { outline::shown_for(reader, &sheet, self.rows, hidden) };
        let named = if line_like { None } else { NamedFigure::of(self, node, &sheet, shape, (sections.as_slice(), cut)) };
        let bounds = named.as_ref().and_then(|figure| figure.label);
        // A frame with no size whose outline reaches past it is written as the box of its path: its label is laid out in that box, not in the frame.
        let size = Size::new(self.n(&sheet, "Width"), self.n(&sheet, "Height"));
        let path_box = (!line_like && !cut).then(|| drawn::frameless_box(self, node, shape, size, &sections)).flatten();
        // A front cell is a plain one, which draw.io fills no placeholder of.
        let data = (!fronted).then_some(text::CellData { names: &props, wrapper: &wrapper, link: link.as_deref() });
        let mut label = text::label(self, node, data, line_like || path_box.is_some(), hidden, bounds);
        label.unseen_by_layers(self.unseen.contains(node.at()) && !hidden);
        self.count_losses(&sheet, shape);
        if way == Some(edge::GroupWay::Line) {
            self.count("drawio_write_group_as_line", shape);
        }
        // A phase whose title stands in a strip of its own has it in a text cell of its own, after its cell.
        let words = if tied.is_none() && !one_d && !fronted { apart::words(reader, node, &sheet, &id, &mut label) } else { None };
        let place = Place { node, id, parent, origin, shape, sheet };
        if let Some((_, rect)) = path_box {
            self.words_in_path_box(&place, rect, &mut label);
        }
        let ((mut cell, label_place, visible), text_cell) = match tied {
            Some(tied) => (self.tied_label(place, label, tied), None),
            None if one_d => self.one_d(place, label),
            None => (self.two_d(place, label, (sections, cut), named, path_box), words),
        };
        self.keep_params(&node.sheet(), shape, &mut cell);
        cell.link = link;
        let named = wrapped.then(|| data::words_of_member(reader, node.at())).flatten();
        if fronted {
            // The group's own cell has no label, so only its tooltip may hold a placeholder.
            wrapper.placeholders &= wrapper.tooltip.is_some();
            let front = FileCell { cell: front::split(&mut cell), wrapper: Wrapper::default(), label_place: None, visible: true };
            if let Some(words) = named {
                data::name_hidden(&mut cell, words);
            }
            return Ok((FileCell { cell, wrapper, label_place, visible }, Some(front)));
        }
        if let Some(words) = named {
            data::name_hidden(&mut cell, words);
        }
        let text_cell = text_cell.map(|(cell, placeholders)| FileCell {
            cell,
            wrapper: Wrapper { placeholders, ..Wrapper::default() },
            label_place: None,
            visible: true,
        });
        Ok((tied::on_connector(figure, FileCell { cell, wrapper, label_place, visible }), text_cell))
    }

    /// The keys of a shape's fill.
    pub(in crate::draw::copy::diagram_copy) fn fill(
        &mut self,
        sheet: &SheetRef,
        shape: &Shape,
        sections: &[Section],
        style: &mut Vec<(&'static str, String)>,
    ) {
        let no_fill = !sections.is_empty() && sections.iter().all(|s| s.no_fill);
        let pattern = self.n(sheet, "FillPattern").round();
        if no_fill || pattern == 0.0 {
            style.push(("fillColor", "none".to_owned()));
            return;
        }
        let gradient = self.n(sheet, "FillGradientEnabled") != 0.0;
        let of_stops = if gradient { self.gradient(sheet, shape, style) } else { None };
        if !gradient && let Some(colour) = paint(self.reader, sheet, "FillForegnd") {
            style.push(("fillColor", colour));
        }
        paint::opacity(of_stops.unwrap_or_else(|| self.n(sheet, "FillForegndTrans")), "fillOpacity", style);
        if !gradient && pattern != 1.0 {
            self.fill_marks(sheet, shape, pattern, style);
        }
    }

    /// The fill of a body whose title has none: the fill's colour, of a gradient its first, counted.
    pub(in crate::draw::copy::diagram_copy) fn body_fill(&mut self, sheet: &SheetRef, shape: &Shape, style: &mut Vec<(&'static str, String)>) {
        let gradient = self.n(sheet, "FillGradientEnabled") != 0.0;
        if gradient {
            self.count("drawio_write_gradient_approximated", shape);
        }
        let first = gradient.then(|| gradient_stops(self.reader, sheet).into_iter().next()).flatten().map(|(colour, _)| colour);
        let colour = first.or_else(|| paint(self.reader, sheet, "FillForegnd"));
        style.extend(colour.map(|colour| ("swimlaneFillColor", colour)));
        paint::opacity(self.n(sheet, "FillForegndTrans"), "fillOpacity", style);
    }

    /// A gradient as the two colours and the nearest of the four directions the file holds, counted where that is not what the shape draws. Gives the transparency that the file's one
    /// opacity of the fill stands for, where the gradient has stops of its own.
    #[expect(clippy::cast_possible_truncation, reason = "the angle is wrapped to 0 to 360, so its quarter is 0 to 4 (0 for a non-number)")]
    fn gradient(&mut self, sheet: &SheetRef, shape: &Shape, style: &mut Vec<(&'static str, String)>) -> Option<f64> {
        let stops = gradient_stops(self.reader, sheet);
        let degrees = self.n(sheet, "FillGradientAngle").to_degrees().rem_euclid(360.0);
        let quarter = ((degrees / 90.0).round() as i64).rem_euclid(4);
        let exact = self.n(sheet, "FillGradientDir") == 0.0 && stops.len() == 2 && (degrees - (degrees / 90.0).round() * 90.0).abs() < 0.5;
        let of_stops = paint::gradient_transparency(&stops);
        if !exact || of_stops.is_some_and(|(_, uneven)| uneven) {
            self.count("drawio_write_gradient_approximated", shape);
        }
        let first = stops.first().map(|(colour, _)| colour.clone()).or_else(|| paint(self.reader, sheet, "FillForegnd"))?;
        let last = stops.last().map_or_else(|| first.clone(), |(colour, _)| colour.clone());
        style.push(("fillColor", first));
        style.push(("gradientColor", last));
        style.push(("gradientDirection", super::gradient_direction::direction(quarter).to_owned()));
        of_stops.map(|(transparency, _)| transparency)
    }

    /// The keys of a shape's line. `effect` is set when the line pattern is one the file does not have.
    #[expect(clippy::cast_possible_truncation, reason = "the line pattern is rounded to a whole number, saturating at i64's range")]
    pub(in crate::draw::copy::diagram_copy) fn line(&self, sheet: &SheetRef, none: bool, style: &mut Vec<(&'static str, String)>, effect: &mut bool) {
        let pattern = self.n(sheet, "LinePattern").round();
        if none || pattern == 0.0 {
            style.push(("strokeColor", "none".to_owned()));
            self.width_of_marks(sheet, style);
            return;
        }
        if let Some(colour) = paint(self.reader, sheet, "LineColor") {
            style.push(("strokeColor", colour));
        }
        style.push(("strokeWidth", self.page.paper.number(self.page.paper.px(self.n(sheet, "LineWeight")))));
        if let Some(master) = crate::formatting::line_styles::used_master(self.reader.doc(), self.reader.resolver(), sheet, "LinePattern") {
            // A pattern of marks and gaps is written as them, and any other as the plain line under it.
            let factor = Some(self.n(sheet, "DropOnPageScale")).filter(|n| n.is_finite() && *n > 0.0).unwrap_or(1.0);
            let mut kept = self.dashes.borrow_mut();
            let dashes = kept.entry(master.id).or_insert_with(|| PatternDashes::of(self.reader.doc(), master.id));
            if let Some(list) = dashes.as_ref().and_then(|dashes| dashes.on_line(self.n(sheet, "LineWeight"), factor / self.page.scale)) {
                style.push(("dashed", "1".to_owned()));
                style.push(("dashPattern", list.into_iter().map(|n| number((n * 100.0).round() / 100.0)).collect::<Vec<_>>().join(" ")));
            }
            *effect = true;
        } else if pattern == PATTERN_MASTER {
            // The drawing does not hold the master: the page draws a plain line.
            *effect = true;
        } else if pattern > 1.0 {
            style.push(("dashed", "1".to_owned()));
            // `LineCap` 0 is a round cap, which the lengths of a pattern are for, 1 a flat one and 2 a square one.
            let cap = self.n(sheet, "LineCap").round();
            match diacraft_render::line_pattern_lengths(pattern as i64) {
                Some(lengths) => style.push(("dashPattern", dash_words(lengths, cap == 1.0))),
                None => *effect = true,
            }
            // The file has no place for the ends of the marks.
            *effect |= cap != 0.0;
        }
        paint::opacity(self.n(sheet, "LineColorTrans"), "strokeOpacity", style);
    }

    /// The shadow key and the count of effects the file has no place for, a shape once.
    pub(in crate::draw::copy::diagram_copy) fn shadow_and_effects(
        &mut self,
        sheet: &SheetRef,
        shape: &Shape,
        style: &mut Vec<(&'static str, String)>,
        mut effect: bool,
    ) {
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
            // No style draws the ground of a page design by hand (`hand-drawn.md`).
            || (set("SketchEnabled") && !diacraft_render::is_plain_ground(self.reader.resolver(), sheet));
        if effect {
            self.count("drawio_write_effect_dropped", shape);
        }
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

    /// Whether the shape `id` is written as an edge.
    pub(in crate::draw::copy::diagram_copy) fn is_edge(&mut self, id: u32) -> bool {
        self.written_box(id).is_some_and(|(_, edge)| edge)
    }

    /// Whether an end glued to connection point `index` of shape `id` floats on it: the point is the middle of the shape's own path and the shape is written as an edge.
    pub(in crate::draw::copy::diagram_copy) fn floats_on(&mut self, id: u32, index: u32) -> bool {
        let Some(sheet) = self.refs.get(&id).map(|at| SheetRef::Shape(at.clone())) else { return false };
        edge::is_middle(self, &sheet, index) && self.written_box(id).is_some_and(|(_, edge)| edge)
    }

    /// The `locked` and other keys of protection, and `aspect=fixed` for `LockAspect` (S-R21): a connector's cell takes the same keys, which DiaCraft's reader takes from
    /// its edges too.
    pub(in crate::draw::copy::diagram_copy) fn locks(&self, sheet: &SheetRef, style: &mut Vec<(&'static str, String)>) {
        let locked = |name: &str| self.n(sheet, name) != 0.0;
        if LOCK_CELLS.iter().all(|name| locked(name)) {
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
}

impl<'d> Mapper<'_, 'd> {
    /// A two-dimensional shape: a vertex. `shown` is its outline as [`outline::shown_for`] reads it, `named` the outline of draw.io's own that it is written as, and `path_box` the box of its
    /// path when the cell is that and not its frame.
    fn two_d(
        &mut self,
        place: Place<'_, 'd>,
        label: text::Label,
        shown: (Vec<Section>, bool),
        named: Option<NamedFigure>,
        path_box: Option<(Affine, Rect)>,
    ) -> Drawn {
        let reader = self.reader;
        let (w, h) = (self.n(&place.sheet, "Width"), self.n(&place.sheet, "Height"));
        let centre = self.px(place.node.to_page(reader, (w / 2.0, h / 2.0)), place.origin);
        // The cell is the box the drawing fills on the page: for a frame turned a quarter, its sides are the frame's swapped.
        let made = phases::vertex_style(self, &place, &label, ((w, h), centre), (shown, named), path_box);
        // A group has no arrowheads: those on a one-dimensional group's own outline are lost, and counted with the effects as any one-dimensional vertex's are.
        phases::vertex_cell(self, place, label, made)
    }

    /// The node of the shape `shape` at `sheet` with the `direction` it is written with, when it is a library annotation that was opened turned by one and a save writes by its name: it
    /// holds `User.drawio_turned`, and is still the master's instance, whose members are the master's parts, or has no member and is still the box it was read as. `None` for every other shape.
    fn turned_node(&self, node: &Node, sheet: &SheetRef, shape: &Shape) -> Option<Node> {
        let reader = self.reader;
        let quarters = match user_text(reader, sheet, library::TURNED_ROW).as_deref() {
            Some("south") => 1,
            Some("west") => 2,
            Some("north") => 3,
            _ => return None,
        };
        stand_in(reader, sheet)?;
        let is_box = || shape.kind != ShapeType::Group && shape.master.is_none() && self.is_still_the_box(sheet);
        let by_name = drawn_as_master(reader, sheet, shape).is_some() || is_box();
        by_name.then(|| node.turned(quarters))
    }

    /// The node of a two-dimensional shape with words whose label is half a turn or three quarters against its box, said the other way round: `None` for every other shape, and
    /// for those whose pose cannot be said so: a lane, a frame with no size (its cell is the box of its path) and a group with members in the file, which draw.io does not turn with it.
    fn about_face_node(&self, node: &Node, sheet: &SheetRef, shape: &Shape) -> Option<Node> {
        let reader = self.reader;
        let small = |name: &str| self.n(sheet, name).abs() <= 1e-9;
        if !node.label_against_its_back(reader)
            || small("Width")
            || small("Height")
            || !shows_something(&shown_parts_with(reader.worked(), node.at()))
        {
            return None;
        }
        let members = shape.kind == ShapeType::Group && reader.resolver().effective_members(node.at()).is_some_and(|members| !members.is_empty());
        if members && !parts_are_the_library_shapes(reader, sheet, shape) || lane::of(reader, node, sheet, self.is_hidden(sheet)).is_some() {
            return None;
        }
        Some(node.about_face())
    }

    /// The keys of the outline of a shape that is no picture (M-OUT-GEO).
    fn outline(&mut self, sheet: &SheetRef, shape: &Shape, sections: &[Section], cut: bool, size: Size, style: &mut Vec<(&'static str, String)>) {
        let reader = self.reader;
        let rounding = self.n(sheet, "Rounding").max(0.0);
        let walked: Vec<Option<Vec<Step>>> = outline::walk_all(sections, size);
        // An outline that was not all read is no named one, whatever is left of it: it is the box, counted.
        let named = super::table_row::named_of(reader, sheet, (sections, &walked, cut), (size, rounding));
        if let Some(keys) = library_keys(reader, sheet, shape, (sections, cut), named.as_deref()) {
            style.extend(keys);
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
        let stencil = Outline {
            sections,
            walked,
            size,
            to_px: outline::own_px(size.height),
            px: (size.width.abs() * PX, size.height.abs() * PX),
            fill: self.n(sheet, "FillPattern") != 0.0,
            line: self.n(sheet, "LinePattern") != 0.0,
            rounding,
            cut,
        };
        self.path_stencil(shape, stencil, style);
    }

    /// The vertex or edge of a one-dimensional shape (`edge.rs`).
    fn one_d(&mut self, place: Place<'_, '_>, label: text::Label) -> (Drawn, Option<(Cell, bool)>) {
        let visible = !self.is_hidden(&place.sheet) || self.has_hidden_ancestor(place.node);
        let made = edge::cell(self, place, label);
        ((made.cell, made.place, visible), made.label)
    }
}

/// The marks and gaps of `lengths` (in line weights) as the page draws them in `dashPattern`: under a flat cap each mark is a weight longer and each gap a weight shorter than
/// the list, which is for a round cap.
fn dash_words(lengths: &[f64], flat: bool) -> String {
    let drawn = lengths.iter().enumerate().map(|(i, &n)| match (flat, i % 2 == 0) {
        (false, _) => n,
        (true, true) => n + 1.0,
        (true, false) => (n - 1.0).max(0.0),
    });
    drawn.map(number).collect::<Vec<_>>().join(" ")
}

/// The row of the key table the shape is still drawn by, if it is a library shape of draw.io's that was drawn as one of DiaCraft's masters and still is (S-R52): it keeps its draw.io name in
/// its `User` rows, a row of that name has the master it is an instance of, and it holds no `Geometry` section of its own (no edit of its outline), nor does a part of it. An edit of its
/// fill, line, text, size, turn or data leaves it so. A name whose master the style's values choose (a block arrow) has a row for each, and the shape is drawn by the first whose
/// master it has.
fn drawn_as_master(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> Option<&'static library::Row> {
    let (name, icon) = stand_in(reader, sheet)?;
    if shape.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && edits_outline(s)) || !parts_are_the_masters(shape) {
        return None;
    }
    let (_, spec) = crate::stencil::known_master(reader.doc().master(shape.master?)?)?;
    let icon = icon.as_ref().map(|(_, value)| value.as_str());
    let mut fitting = library::rows_of(&name, icon).filter(|row| row.kind == library::Kind::Master && row.target == spec.id);
    let (first, second) = (fitting.next()?, fitting.next());
    let Some(second) = second else { return Some(first) };
    // Of the rows that draw the same master, the one that the file's words chose.
    let kept = user_text(reader, sheet, library::VALUES_ROW);
    let chosen = kept.and_then(|kept| [first, second].into_iter().chain(fitting).find(|row| row.is_met_by(&kept)));
    Some(chosen.unwrap_or(first))
}

/// Whether the shape is a line that is written as the box of the library shape it is drawn as (the notched and the striped arrow): it is still that master's
/// instance, it has a height for the box, and neither of its ends is glued, which only an edge can say.
pub(in crate::draw::copy::diagram_copy) fn is_boxed_line(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, shape: &Shape) -> bool {
    mapper.reader.is_one_d(sheet)
        && mapper.n(sheet, "Height") > 1e-9
        && edge::ends_are_free(mapper, node, sheet, shape)
        && drawn_as_master(mapper.reader, sheet, shape).is_some()
}

/// Whether the members of the shape are the parts of the master a library shape of draw.io's is drawn by (a cube's faces, a smiling face's eyes), which draw.io draws itself from the
/// shape's name: they are not written, so that the file holds one cell, which reads back as the library shape (S-R52).
pub(in crate::draw::copy::diagram_copy) fn parts_are_the_library_shapes(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && drawn_as_master(reader, sheet, shape).is_some()
}

/// Whether every shape below `shape` is a part of its master as the open made it: it stands for a shape of the master, holds no text of its own, and neither it nor its outline was
/// changed. An instance of a master that is a group lists a part for each shape of the master, and each holds the master's outline as cells of its own whose formulas are inherited,
/// so a part's change of outline is a formula of its own, or a row or section taken out.
fn parts_are_the_masters(shape: &Shape) -> bool {
    let changed = |section: &diacraft_doc::Section| {
        let formula = |cell: &diacraft_doc::Cell| cell.owns_formula();
        section.del || section.cells.values().any(formula) || section.rows.iter().any(|row| row.del || row.cells.values().any(formula))
    };
    let mut left: Vec<&Shape> = shape.children.iter().map(|part| &**part).collect();
    while let Some(part) = left.pop() {
        if part.del
            || part.master_shape.is_none()
            || part.text.is_some()
            || part.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && changed(s))
        {
            return false;
        }
        left.extend(part.children.iter().map(|part| &**part));
    }
    true
}

/// Whether a `Geometry` section of a shape's own sheet is an edit of its outline: it is taken out, or holds a cell of its own (a formula or a value, not the master's formula inherited
/// with the value it works out to on the shape, which every instance holds once its cells are worked out), or a row taken out.
fn edits_outline(section: &diacraft_doc::Section) -> bool {
    let own = |cell: &diacraft_doc::Cell| cell.origin() == diacraft_doc::Origin::Local;
    section.del || section.cells.values().any(own) || section.rows.iter().any(|row| row.del || row.cells.values().any(own))
}
