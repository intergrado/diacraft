//! The connectors of a page: each flow an instance of its master, glued to the whole of what is at its ends, along the file's path or routed. An end on another flow
//! is glued to that flow's own point (`flow_points`).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_bpmn::model::{End, Frame, Link, LinkKind, Page, Point};
use diacraft_doc::{Cell, Connect, Connects, Document, Links, Rows, Shape, Text, TextPart, Value};
use diacraft_sheetxml::model::SharedUnits;
use kurbo::BezPath;

use super::flow_points::{self, FlowPoint};
use super::grid::Frames;
use super::pools::common;
use super::rows;
use super::scopes::{self, TIE_BYTES};
use super::user_rows;
use crate::draw::container::swimlane::Created;
use crate::draw::{Beside, EndGlue, ImportedEnd, LABEL_BACKGROUND, TextExtent, Which, imported_line, page_mut};
use crate::graphpage::arrange::{Drawn, Named};
use crate::graphpage::cells::{PER_INCH, put};
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::{Letters, Ruler, letters_height, paragraphs, set_edge_block};
use crate::graphpage::node::{Bundles, Place, between, facing};
use crate::graphpage::parted::parted;
use crate::graphpage::path::{self, SAME, append, follow_width, half_way, place_text};
use crate::graphpage::{LABEL_SPACE, Meter, NoMemory};
use crate::stencil::{length, plain};

/// What the model holds for a connector beside its texts and its path, and for each point of a path.
const LINK_BYTES: usize = 65_536;
const POINT_BYTES: usize = 2_048;

/// How often the model holds each text of a connector.
const TEXT_COPIES: usize = 4;

/// The setting of a path made by hand, which a route made anew does not replace.
const BY_HAND: f64 = 3.0;

/// The size of a connector's text, in points, as its master sets it, and how its arrowhead is drawn: its number, its size class and the weight of the line in inches.
const TEXT_POINTS: f64 = 8.0;
const ARROW: (i64, i64, f64) = (4, 2, 0.01);

/// What the ends of the connectors are at.
pub(super) struct Ends<'a> {
    pub(super) frames: &'a Frames,
    pub(super) pools: &'a [Created],
    pub(super) nodes: &'a [u32],
}

/// The connectors made, for the arranging of the page.
#[derive(Debug, Default)]
pub(super) struct Made {
    /// The `ID` of each connector, in the order of the page's list.
    pub(super) ids: Vec<u32>,
    /// Where the first of them is in the page's list of shapes.
    pub(super) first: usize,
    pub(super) unrouted: Vec<u32>,
    pub(super) texts: Vec<TextExtent>,
    pub(super) bundles: Bundles,
    /// The ends on other connectors, on a page without positions, where they wait for the routes of these.
    pub(super) on_links: Vec<OnLink>,
    /// The own points that something is glued to, by the place of their flow.
    pub(super) points: HashMap<usize, FlowPoint>,
}

/// An end of a connector that is on another connector.
#[derive(Clone, Copy, Debug)]
pub(super) struct OnLink {
    /// The connector, as its place in the page's list, and which of its ends it is.
    pub(super) link: usize,
    pub(super) end: Which,
    /// The other connector, as its place in the same list.
    pub(super) other: usize,
    /// Whether the other one has a point of its own, which the end is glued to. On any other the end stands at the middle.
    pub(super) is_glued: bool,
}

impl Ends<'_> {
    /// The shape that `end` is glued to the whole of, and its box. `None` for an end at a flow, and at nothing that holds glue.
    pub(super) fn shape(&self, end: End) -> Option<(u32, Frame)> {
        match end {
            End::Node(node) => self.nodes.get(node).copied().zip(self.frames.nodes.get(node).copied()),
            End::Pool(pool) => self.pools.get(pool).map(|made| made.frame).zip(self.frames.pools.get(pool).map(|pool| pool.frame)),
            End::Lane { pool, lane } => {
                let id = self.pools.get(pool).and_then(|made| made.lanes.get(lane)).copied();
                id.zip(self.frames.pools.get(pool).and_then(|pool| pool.lane(lane)))
            }
            End::Link(_) | End::Flow(_) | End::Free => None,
        }
    }
}

/// The size of the text of a connector, in inches.
fn measured(ruler: &mut Ruler, link: &Link) -> (f64, f64) {
    ruler.size(&paragraphs(&link.label.text), &Letters { size: text_points(link), ..Letters::USUAL })
}

/// The size of the text of `link` in points: what the file says, else the master's.
fn text_points(link: &Link) -> f64 {
    link.text_size.map_or(TEXT_POINTS, |inches| inches * PER_INCH)
}

/// The least space between two columns in which the name of every sequence flow fits, between the steps and clear of the arrowhead.
pub(super) fn way(page: &Page) -> f64 {
    let reach = diacraft_render::line_end_reach(ARROW.0, ARROW.1, ARROW.2);
    let mut ruler = Ruler::new();
    let named = page.links.iter().filter(|link| matches!(link.kind, LinkKind::Sequence(_)) && !link.label.text.is_empty() && link.from != link.to);
    let names = named.map(|link| {
        let (width, height) = measured(&mut ruler, link);
        Named { id: 0, size: (width, letters_height(height, text_points(link))), reach }
    });
    Drawn { names: names.collect(), ..Drawn::default() }.way(true)
}

/// Charges `meter` for all the connectors of `page`, before one of them is made.
pub(super) fn charge(page: &Page, meter: &mut Meter) -> Result<(), NoMemory> {
    page.links.iter().try_for_each(|link| {
        let label = &link.label;
        let texts = [&label.id, &label.name, &label.documentation, &label.text].iter().map(|text| text.len()).fold(0, usize::saturating_add);
        let condition = link.condition.as_ref().map_or(0, |condition| condition.text.len().saturating_add(condition.language.len()));
        let texts = texts.saturating_add(condition).saturating_add(link.categories.len());
        let points = link.path.len().saturating_mul(POINT_BYTES);
        let ties = scopes::round_both(page, link.from, link.to).saturating_mul(TIE_BYTES);
        meter.charge(LINK_BYTES.saturating_add(points).saturating_add(ties).saturating_add(texts.saturating_mul(TEXT_COPIES)))
    })
}

/// Puts the connectors of `page` on the page `id`, in front of its shapes, what one has like another before it as one allocation. [`charge`] has charged for them.
pub(super) fn make(doc: &mut Document, id: u32, page: &Page, ends: &Ends<'_>, given: &mut Instances, meter: &mut Meter) -> Result<Made, Unmade> {
    let ids = page.links.iter().map(|_| given.next_id()).collect::<Result<Vec<u32>, NoMemory>>()?;
    // What a layout draws has no path yet, and what is on it waits for that ([`OnLink`]).
    let points = if page.areas.is_empty() { flow_points::find(page, ends, &ids) } else { HashMap::new() };
    let mut made = Made { first: doc.page(id).map_or(0, |page| page.shapes.len()), ..Made::default() };
    let mut ruler = Ruler::new();
    let mut glue: Vec<Connect> = Vec::new();
    let mut units = SharedUnits::default();
    for (at, (link, shape_id)) in page.links.iter().zip(ids.iter().copied()).enumerate() {
        let label = &link.label;
        let (begin, finish) = (ends.shape(link.from), ends.shape(link.to));
        let on_flows = [link.from, link.to].map(|end| if let End::Flow(flow) = end { points.get(&flow) } else { None });
        let path = ending_on(parted(&link.path), on_flows);
        let boxes = [(begin, on_flows[0]), (finish, on_flows[1])].map(|(shape, point)| shape.map(|(_, frame)| frame).or(point.map(standing)));
        let (from, to) = places(link, &path, boxes);
        let whole = |end: Option<(u32, Frame)>| end.map(|(shape, _)| EndGlue::Whole { shape });
        let (mut shape, rows) = imported_line(shape_id, (whole(begin), from), (whole(finish), to));
        given.become_one(doc, meter, &mut shape, rows::link_master(link.kind))?;
        dress(&mut shape, link);
        draw_path(&mut shape, from, to, &path);
        glue.extend(rows);
        for (end, point) in [Which::Begin, Which::End].into_iter().zip(on_flows) {
            glue.extend(point.map(|point| flow_points::on_flow(&mut shape, end, point)));
        }
        if let Some(own) = points.get(&at) {
            flow_points::hold(&mut shape, (from, to), own.at);
        }
        if !label.text.is_empty() {
            let size = write_text(&mut shape, link, (from, to), &mut ruler);
            // The page holds the margins of the text block too.
            let block = (size.0 + 2.0 * LABEL_SPACE.0, size.1 + 2.0 * LABEL_SPACE.1);
            made.texts.push(TextExtent { place: made.first.saturating_add(at), size: block });
        } else if let Some(at) = half(&path) {
            place_text(&mut shape, &path::Frame::between(from, to), at, true);
        } else {
            put(Arc::make_mut(&mut shape.sheet), "TextBkgnd", Cell::constant(Value::from_text(LABEL_BACKGROUND)));
        }
        if link.path.is_empty() {
            made.unrouted.push(shape_id);
            if let (Some(begin), Some(finish)) = (whole(begin), whole(finish)) {
                let spots = between([ImportedEnd { glue: begin, at: from }, ImportedEnd { glue: finish, at: to }]);
                let size = if label.text.is_empty() { (0.0, 0.0) } else { measured(&mut ruler, link) };
                made.bundles.entry(spots).or_default().push(Beside { id: shape_id, label: size });
            }
        }
        made.on_links.extend([(link.from, Which::Begin), (link.to, Which::End)].into_iter().filter_map(|(on, end)| match on {
            End::Link(other) => Some(OnLink { link: at, end, other, is_glued: false }),
            End::Flow(other) if !points.contains_key(&other) => Some(OnLink { link: at, end, other, is_glued: true }),
            _ => None,
        }));
        let mut shape = Arc::new(shape);
        units.share(&mut shape);
        page_mut(doc, id).ok_or(NoMemory)?.push_shape(shape);
    }
    if let Some(held) = page_mut(doc, id) {
        held.connects = Connects::from_vec(glue);
    }
    Ok(Made { ids, points, ..made })
}

/// The box of an end that is glued to the own point of a flow: it has no size.
fn standing(point: &FlowPoint) -> Frame {
    Frame { centre: point.at, size: (0.0, 0.0) }
}

/// `path` with its first and its last point on the own points of the flows that they are glued to, which is where the glue puts them.
fn ending_on<'p>(path: Cow<'p, [Point]>, [first, last]: [Option<&FlowPoint>; 2]) -> Cow<'p, [Point]> {
    if path.is_empty() || first.or(last).is_none() {
        return path;
    }
    let mut path = path.into_owned();
    if let Some((begin, point)) = path.first_mut().zip(first) {
        *begin = point.at;
    }
    if let Some((end, point)) = path.last_mut().zip(last) {
        *end = point.at;
    }
    Cow::Owned(path)
}

/// Where a connector begins and ends before it is routed: at the ends of `path`, the file's, or on the sides that the boxes of what it is glued to turn to each other.
pub(super) fn places(link: &Link, path: &[Point], [begin, finish]: [Option<Frame>; 2]) -> (Point, Point) {
    if let (Some(first), Some(last)) = (path.first(), path.last()) {
        return (*first, *last);
    }
    let place = |frame: Frame| Place { centre: frame.centre, size: frame.size };
    match (begin.map(place), finish.map(place)) {
        (Some(from), Some(to)) => facing(&from, &to, link.from == link.to),
        // The free end is put on the other connector once that has its route.
        (Some(one), None) | (None, Some(one)) => (one.centre, one.centre),
        (None, None) => ((0.0, 0.0), (0.0, 0.0)),
    }
}

/// Lets `shape`, made as the connector tool makes one, take its look from its master, and gives it the Shape Data of `link`.
fn dress(shape: &mut Shape, link: &Link) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // What the tool writes for a connector with no master hides the master's: its arrowhead, its see-through inside, whether it may be split, and its styles.
    for name in ["EndArrow", "FillPattern", "ShapeSplittable"] {
        sheet.cells.remove(name);
    }
    sheet.links = Links::default();
    if link.path.is_empty() {
        put(sheet, "ShapeRouteStyle", plain(1.0));
        put(sheet, "ConLineRouteExt", plain(1.0));
    } else {
        put(sheet, "ConFixedCode", plain(BY_HAND));
    }
    let mut data = common(&link.label);
    data.extend(rows::of_link(link.kind));
    data.extend(rows::categories(&link.categories));
    rows::write(sheet, &data);
    user_rows::of_link(sheet, link);
}

/// Draws `shape` from `from` to `to`, along `points` when the file gives a path.
fn draw_path(shape: &mut Shape, from: Point, to: Point, points: &[Point]) {
    let frame = path::Frame::between(from, to);
    let Some(rows) = path::rows(shape) else { return };
    append(rows, "MoveTo", (0.0, 0.0));
    let mut pen = from;
    // A point the path stands still at draws nothing.
    for point in points.iter().skip(1) {
        if (point.0 - pen.0).hypot(point.1 - pen.1) > SAME {
            append(rows, "LineTo", frame.local(*point));
            pen = *point;
        }
    }
    if rows.len() < 2 {
        append(rows, "LineTo", (frame.width, 0.0));
    }
    follow_width(rows, frame.width);
}

/// Lays the connector `shape` straight from `from` to `to`, as a path from a file lies, with its text half way along it.
pub(super) fn lay_straight(shape: &mut Shape, from: Point, to: Point) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("BeginX", from.0), ("BeginY", from.1), ("EndX", to.0), ("EndY", to.1)] {
        // The glue's formula stays, and its value is the place.
        let held = sheet.cells.get(name).cloned().unwrap_or_default();
        put(sheet, name, Cell { value: length(value).value, ..held });
    }
    for name in ["ShapeRouteStyle", "ConLineRouteExt"] {
        sheet.cells.remove(name);
    }
    put(sheet, "ConFixedCode", plain(BY_HAND));
    if let Some(rows) = path::rows(shape) {
        *rows = Rows::default();
    }
    draw_path(shape, from, to, &[]);
    if shape.text.is_some() {
        place_text(shape, &path::Frame::between(from, to), ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0), true);
    }
}

/// Gives the connector its name, upright, half way along the file's path when it has one. → how large the text is, in inches.
fn write_text(shape: &mut Shape, link: &Link, (from, to): (Point, Point), ruler: &mut Ruler) -> (f64, f64) {
    let text = &link.label.text;
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::clone(text))], ..Text::default() }));
    if let Some(at) = half(&link.path) {
        place_text(shape, &path::Frame::between(from, to), at, true);
    }
    set_edge_block(shape);
    measured(ruler, link)
}

/// The point half way along the line through `points`: the first of them, when they are all at one place. `None` for no point.
pub(super) fn half(points: &[Point]) -> Option<Point> {
    let (first, rest) = points.split_first()?;
    let mut drawn = BezPath::new();
    drawn.move_to(*first);
    rest.iter().for_each(|point| drawn.line_to(*point));
    Some(half_way(&drawn).unwrap_or(*first))
}

/// Where `shape`, a connector of the page, begins and ends now.
pub(super) fn ends_now(shape: &Shape) -> Option<(Point, Point)> {
    let cell = |name: &str| number(shape.sheet.cell(name));
    Some(((cell("BeginX")?, cell("BeginY")?), (cell("EndX")?, cell("EndY")?)))
}

/// The middle of the path that `shape`, a connector of the page, has now.
pub(super) fn middle(shape: &Shape) -> Option<Point> {
    let (from, to) = ends_now(shape)?;
    let geometry = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry")?;
    let mut drawn = BezPath::new();
    for row in geometry.rows.iter() {
        let Some(point) = number(row.cells.get("X")).zip(number(row.cells.get("Y"))) else { continue };
        if drawn.elements().is_empty() { drawn.move_to(point) } else { drawn.line_to(point) }
    }
    // The path is in the frame of the connector, which lies along the line between its ends.
    let angle = (to.1 - from.1).atan2(to.0 - from.0);
    let (x, y) = half_way(&drawn)?;
    Some((from.0 + x * angle.cos() - y * angle.sin(), from.1 + x * angle.sin() + y * angle.cos()))
}

/// The number that `cell` holds.
fn number(cell: Option<&Cell>) -> Option<f64> {
    cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}
