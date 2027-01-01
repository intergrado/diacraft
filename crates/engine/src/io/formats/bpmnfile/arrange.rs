//! Works a page out once everything is on it: a page with positions keeps them, and one without has its processes laid out, each area under the one before it, its boundary events put on their
//! activities, its connectors routed and the page fitted round the drawing.

mod arranged;
mod unseen;

pub(super) use arranged::Arranged;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_bpmn::model::{End, Link, LinkKind, Page, Point, Role};
use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, Owner, Shape, ShapeRef, SheetRef};
use diacraft_layout::{Direction, Style};

use super::flow_points::{self, FlowPoint};
use super::grid::{self, GAP};
use super::links::{self, Made, OnLink};
use super::look;
use super::upright::{self, Message};
use crate::draw::container::swimlane::Created;
use crate::draw::drop_scale::recalculate;
use crate::draw::relayout::{self, Request, Routing};
use crate::draw::routable::OBJ_TYPE;
use crate::draw::{Beside, MAX_SHIFT_SHAPES, Which, page_mut, place_moved_ends};
use crate::graphpage::arrange::{Drawn, MARGIN, fit, part, route, to_margins, work_out};
use crate::graphpage::cells::put;
use crate::graphpage::node::pin;
use crate::graphpage::path::SAME;
use crate::stencil::{length, plain};

/// Most areas without a pool that are laid out, each with a reading of the page. The shapes of any past them stay in their grids.
const MOST_LAID_OUT: usize = 64;

/// The space between two boundary events of one activity, from middle to middle, in inches.
const EVENT_PITCH: f64 = 0.5;

/// The `ObjType` of a shape that no route goes round.
const NO_OBSTACLE: f64 = 4.0;

/// The shapes of one process on a page without positions, as places in the page's list of shapes.
#[derive(Debug)]
struct Block {
    has_pool: bool,
    /// All of them: the parts of the pool and what stands in it, under it or without it.
    shapes: Vec<usize>,
    /// The `ID`s of those a layout places.
    flowing: Vec<u32>,
}

/// A page with everything on it, and what the arranging needs of how it was made.
#[derive(Debug)]
pub(super) struct Built {
    page: u32,
    links: Made,
    blocks: Vec<Block>,
    /// Each boundary event with its activity, how far along it stands from the activity's middle.
    attached: Vec<(usize, usize, f64)>,
    /// The message flows between a shape and a pool, on a page without positions.
    messages: Vec<Message>,
    /// Where each pool's frame is in the page's list of shapes, and where the first shape is that is no part of a pool.
    pools: (Vec<usize>, usize),
    /// The space between the ranks of a layout.
    between: f64,
    /// The `ID`s of the page's shapes, in the order of the file's page.
    shapes: Vec<u32>,
    /// What the file says of the looks of the shapes, put on once the values of the page are worked out, and one unit of its diagram in inches.
    pub(super) dresses: Vec<look::Dress>,
    pub(super) unit: f64,
    /// The activities with roles, each by the `ID` of its shape.
    pub(super) activities: Vec<(u32, Vec<Role>)>,
    /// Each boundary event with the activity it is attached to, both by the `ID`s of their shapes.
    pub(super) ties: Vec<(u32, u32)>,
}

/// A `Connect` row by its connector and which end it is of, with the shape that end is glued to.
type Glue = ((u32, Option<Arc<str>>), u32);

/// A shape by its place in the page's list, with the `ObjType` cell that it holds of its own, if any.
type Aside = (usize, Option<Cell>);

impl Built {
    /// `nodes` are the `ID`s of the page's shapes and `pools` what its pools are made of, the pools first in the page's list of shapes and the shapes after them.
    pub(super) fn new(id: u32, page: &Page, pools: &[Created], nodes: Vec<u32>, links: Made) -> Built {
        let mut starts = Vec::with_capacity(pools.len());
        let mut first = 0_usize;
        for pool in pools {
            let parts = pool.lanes.len().saturating_add(2);
            starts.push((first, parts));
            first = first.saturating_add(parts);
        }
        let blocks = page.areas.iter().map(|area| {
            let mut shapes: Vec<usize> = area.steps.iter().map(|step| step.node).chain(area.loose.iter().copied()).collect();
            shapes.sort_unstable();
            let flowing = shapes.iter().filter_map(|node| nodes.get(*node)).copied().collect();
            shapes.iter_mut().for_each(|node| *node = node.saturating_add(first));
            if let Some((start, parts)) = area.pool.and_then(|pool| starts.get(pool)) {
                shapes.extend(*start..start.saturating_add(*parts));
            }
            Block { has_pool: area.pool.is_some(), shapes, flowing }
        });
        let attached = grid::attached(page).into_iter().map(|(event, activity, along)| (event + first, activity + first, along)).collect();
        let blocks = blocks.collect();
        let shapes = nodes.clone();
        let (messages, between) = if page.areas.is_empty() { (Vec::new(), GAP) } else { (messages(page), grid::between_ranks(page)) };
        let pools = (starts.into_iter().map(|(start, _)| start).collect(), first);
        let (dresses, unit, activities) = (Vec::new(), 0.0, Vec::new());
        let ties = page.nodes.iter().zip(&shapes).filter_map(|(node, event)| Some((*event, *shapes.get(node.attached?)?))).collect();
        Built { page: id, blocks, links, attached, messages, pools, between, shapes, dresses, unit, activities, ties }
    }

    /// The page's `ID` and the `ID`s of its shapes, in the order of the file's page.
    pub(super) fn shapes(&self) -> (u32, &[u32]) {
        (self.page, &self.shapes)
    }

    fn drawn(&self) -> Drawn {
        let bundles: Vec<Vec<Beside>> = self.links.bundles.values().filter(|bundle| bundle.len() > 1).cloned().collect();
        Drawn { unrouted: self.links.unrouted.clone(), texts: self.links.texts.clone(), bundles, names: Vec::new() }
    }
}

/// Arranges the page `built`. `None` when the memory ran out.
///
/// The whole page is worked out once, when its shapes stand where they stay: it is the dearest step, and a shape's pin and size hold their numbers from when it is made. Before it and after it the
/// members that draw nothing are off the page ([`unseen`]).
pub(super) fn arrange(doc: &mut Document, built: &Built) -> Option<Arranged> {
    let page = built.page;
    if doc.page(page).is_none_or(|page| page.shapes.is_empty()) {
        return Some(Arranged::default());
    }
    let figures = built.pools.1..built.links.first;
    let mut drawn = built.drawn();
    let refused = if built.blocks.is_empty() { None } else { unseen::without(doc, page, figures.clone(), |doc| place(doc, built, &mut drawn)) };
    work_out(doc, page)?;
    unseen::without(doc, page, figures, |doc| join(doc, built, &drawn, refused))
}

/// Puts the shapes of a page without positions where they stay, and lays the message flows that can be straight, which leave `drawn` with it. → why a layout was not made.
fn place(doc: &mut Document, built: &Built, drawn: &mut Drawn) -> Option<String> {
    let page = built.page;
    let (mut refused, own_ways) = lay_out(doc, built);
    // Those the layout gave ways of their own keep them: they are neither routed again nor drawn beside each other. A block moves as one, its ways with it.
    drawn.bundles = drawn.beside_but(&own_ways);
    drawn.unrouted.retain(|id| !own_ways.contains(id));
    let mut moved = stack(doc, built);
    for (event, activity, along) in &built.attached {
        moved.extend(stand_on(doc, page, *event, *activity, *along));
    }
    // The layout put the ends of the flows where the shapes stood then, and no evaluation moves a `_WALKGLUE` end: they follow the shapes that went elsewhere.
    if let Err(problem) = place_moved_ends(doc, page, &moved) {
        refused.get_or_insert(problem.message);
    }
    let laid = lay_messages(doc, built);
    drawn.unrouted.retain(|id| !laid.contains(id));
    drawn.bundles.iter_mut().for_each(|bundle| bundle.retain(|one| !laid.contains(&one.id)));
    drawn.bundles.retain(|bundle| bundle.len() > 1);
    if doc.page(page).is_some_and(|page| page.shapes.len() > MAX_SHIFT_SHAPES) {
        // The fit carries so many shapes and no more, so a page past that stands at its margins from the start.
        to_margins(doc, page, drawn, MARGIN);
    }
    refused
}

/// Routes the connectors of a page that is worked out, and fits a page without positions round the drawing. `refused` is why a layout was not made. `None` when the memory ran out.
fn join(doc: &mut Document, built: &Built, drawn: &Drawn, refused: Option<String>) -> Option<Arranged> {
    let page = built.page;
    let mut arranged = Arranged { left_unrouted: route(doc, page, &drawn.unrouted), refused };
    // Connectors side by side have their paths before anything is put on the middle of one.
    part(doc, page, &drawn.bundles);
    if built.blocks.is_empty() {
        return Some(arranged);
    }
    if tie_to_links(doc, built)? {
        let last: Vec<u32> = built.links.on_links.iter().filter_map(|on| built.links.ids.get(on.link)).copied().collect();
        route(doc, page, &last);
    }
    if let Err(why) = fit(doc, page, drawn, MARGIN) {
        arranged.refused.get_or_insert(why);
    }
    Some(arranged)
}

/// Lays out each area that has no pool, by Re-Layout Page's flowchart from left to right. → why one of them was not, and the connectors that were given ways
/// of their own beside others ([`relayout::Done::own_ways`]).
fn lay_out(doc: &mut Document, built: &Built) -> (Option<String>, HashSet<u32>) {
    let mut refused = None;
    let mut own_ways = HashSet::new();
    let own = lend(doc, built);
    let aside = set_aside(doc, built);
    // One shape alone stands where it is.
    let blocks = built.blocks.iter().filter(|block| !block.has_pool && block.flowing.len() > 1);
    for (at, block) in blocks.enumerate() {
        if at >= MOST_LAID_OUT {
            refused.get_or_insert_with(|| format!("the file holds more than {MOST_LAID_OUT} processes without lanes"));
            break;
        }
        let before = doc.clone();
        for between in [built.between, GAP] {
            let request = Request {
                style: Style::Flowchart(Direction::LeftToRight),
                avenue: (between, GAP),
                cells: Vec::new(),
                routing: Routing::Everywhere(1.0, 1.0),
                resize_page: None,
                org: false,
                straight_bends: crate::draw::relayout::STRAIGHT_BENDS_AT_LANES,
            };
            let problem = match relayout::relayout(doc, built.page, Some(&block.flowing), &request) {
                Ok(done) => {
                    own_ways.extend(done.own_ways);
                    break;
                }
                Err(problem) => problem,
            };
            *doc = before.clone();
            // Where a page cannot hold the space the names need, the usual space is tried.
            if between <= GAP {
                refused.get_or_insert(problem.message);
                break;
            }
        }
    }
    bring_back(doc, built.page, aside);
    give_back(doc, built.page, &own);
    (refused, own_ways)
}

/// Takes the events on activities out of the way of the routes that the layout makes: an event stands where the grid has it until the activity has its place, and a flow that goes round it there
/// turns for nothing. → what each event held, for [`bring_back`].
fn set_aside(doc: &mut Document, built: &Built) -> Vec<Aside> {
    let mut aside = Vec::with_capacity(built.attached.len());
    for (event, _, _) in &built.attached {
        if let Some(shape) = shape_at(doc, built.page, *event) {
            aside.push((*event, shape.sheet.cell(OBJ_TYPE).cloned()));
            put(Arc::make_mut(&mut shape.sheet), OBJ_TYPE, plain(NO_OBSTACLE));
        }
    }
    aside
}

/// Gives the events `aside` the cell they held before [`set_aside`].
fn bring_back(doc: &mut Document, page: u32, aside: Vec<Aside>) {
    for (event, held) in aside {
        let Some(shape) = shape_at(doc, page, event) else { continue };
        let sheet = Arc::make_mut(&mut shape.sheet);
        match held {
            Some(cell) => put(sheet, OBJ_TYPE, cell),
            None => drop(sheet.cells.remove(OBJ_TYPE)),
        }
    }
}

/// Glues each connector of an event on an activity to the activity for the time of the layout, in which the event takes no part, so that what the event leads to comes after the activity. → the
/// glue as it was, for [`give_back`].
fn lend(doc: &mut Document, built: &Built) -> Vec<Glue> {
    let Some(page) = page_mut(doc, built.page) else { return Vec::new() };
    let id = |at: usize| page.shapes.get(at).map(|shape| shape.id);
    let on: HashMap<u32, u32> = built.attached.iter().filter_map(|(event, activity, _)| id(*event).zip(id(*activity))).collect();
    if on.is_empty() {
        return Vec::new();
    }
    let mut own = Vec::new();
    let lent = page.connects.iter().map(|row| match on.get(&row.to_sheet) {
        Some(activity) => {
            own.push(((row.from_sheet, row.from_cell.clone()), row.to_sheet));
            Connect { to_sheet: *activity, ..row.clone() }
        }
        None => row.clone(),
    });
    let lent: Vec<Connect> = lent.collect();
    page.connects = Connects::from_vec(lent);
    own
}

/// Glues the ends `own` to what they were glued to before [`lend`].
fn give_back(doc: &mut Document, page: u32, own: &[Glue]) {
    let own: HashMap<&(u32, Option<Arc<str>>), u32> = own.iter().map(|(end, to)| (end, *to)).collect();
    let Some(page) = page_mut(doc, page).filter(|_| !own.is_empty()) else { return };
    let rows = page.connects.iter().map(|row| match own.get(&(row.from_sheet, row.from_cell.clone())) {
        Some(to_sheet) => Connect { to_sheet: *to_sheet, ..row.clone() },
        None => row.clone(),
    });
    let rows: Vec<Connect> = rows.collect();
    page.connects = Connects::from_vec(rows);
}

fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name)?.value.as_ref()?.number()
}

/// The middle and the size of the shape at `at` in the list of the page `page`, whose pin is its middle.
fn frame(doc: &Document, page: u32, at: usize) -> Option<(Point, (f64, f64))> {
    let shape = doc.page(page)?.shapes.get(at)?;
    // An instance that has its master's size holds no size of its own.
    let master = || shape.master.and_then(|id| doc.master(id))?.shapes.get(0);
    let length = |name: &str| number(shape, name).or_else(|| number(master()?, name));
    Some(((length("PinX")?, length("PinY")?), (length("Width")?, length("Height")?)))
}

fn shape_at(doc: &mut Document, page: u32, at: usize) -> Option<&mut Shape> {
    page_mut(doc, page)?.shapes.get_mut(at).map(Arc::make_mut)
}

/// Puts the middle of the shape at `at` in the list of the page `page` at `to`. → its `ID`, when that is somewhere else.
fn move_to(doc: &mut Document, page: u32, at: usize, to: Point) -> Option<u32> {
    let was = frame(doc, page, at).map(|(centre, _)| centre);
    let shape = shape_at(doc, page, at)?;
    pin(shape, to);
    let stayed = was.is_some_and(|was| (was.0 - to.0).abs() <= SAME && (was.1 - to.1).abs() <= SAME);
    (!stayed).then_some(shape.id)
}

/// Moves the areas so that each starts under the one before it, at the same left edge, whatever the layout made of them. → the `ID`s of the shapes that moved.
fn stack(doc: &mut Document, built: &Built) -> BTreeSet<u32> {
    let mut moved = BTreeSet::new();
    let mut top = 0.0;
    for block in &built.blocks {
        let boxes: Vec<(usize, Point, (f64, f64))> =
            block.shapes.iter().filter_map(|at| frame(doc, built.page, *at).map(|(centre, size)| (*at, centre, size))).collect();
        let edge = |least: f64, value: f64| least.min(value);
        let left = boxes.iter().map(|(_, centre, size)| centre.0 - size.0 / 2.0).fold(f64::INFINITY, edge);
        let high = boxes.iter().map(|(_, centre, size)| centre.1 + size.1 / 2.0).fold(f64::NEG_INFINITY, f64::max);
        let low = boxes.iter().map(|(_, centre, size)| centre.1 - size.1 / 2.0).fold(f64::INFINITY, edge);
        if !(left.is_finite() && high.is_finite() && low.is_finite()) {
            continue;
        }
        let by = (-left, top - high);
        for (at, centre, _) in boxes {
            moved.extend(move_to(doc, built.page, at, (centre.0 + by.0, centre.1 + by.1)));
        }
        top += low - high - GAP;
    }
    moved
}

/// Puts the event at `event` on the lower edge of the activity at `activity`, `along` from its middle. → its `ID`, if it moved.
fn stand_on(doc: &mut Document, page: u32, event: usize, activity: usize, along: f64) -> Option<u32> {
    let (centre, size) = frame(doc, page, activity)?;
    move_to(doc, page, event, (centre.0 + along, centre.1 - size.1 / 2.0))
}

/// Puts each end that is on another connector at the middle of it, now that it has its route, glued to the own point of a flow, and works out what reads it. → whether there was one,
/// `None` when the memory ran out.
fn tie_to_links(doc: &mut Document, built: &Built) -> Option<bool> {
    let mut points: HashMap<usize, Option<FlowPoint>> = HashMap::new();
    let (mut glue, mut moved) = (Vec::new(), Vec::new());
    for on in &built.links.on_links {
        // Many may end on one flow, whose path is followed once and which holds its point once.
        let point = *points.entry(on.other).or_insert_with(|| {
            let point = middle_of(doc, built, on)?;
            if on.is_glued {
                moved.extend(cells_of(built, on.other, flow_points::cells()));
            }
            Some(point)
        });
        let Some((point, shape)) = point.zip(shape_at(doc, built.page, place_of(built, on.link))) else { continue };
        let names = match on.end {
            Which::Begin => ["BeginX", "BeginY"],
            Which::End => ["EndX", "EndY"],
        };
        if on.is_glued {
            glue.push(flow_points::on_flow(shape, on.end, &point));
        } else {
            let sheet = Arc::make_mut(&mut shape.sheet);
            names.into_iter().zip([point.at.0, point.at.1]).for_each(|(name, at)| put(sheet, name, length(at)));
        }
        moved.extend(cells_of(built, on.link, names.map(CellAddr::direct)));
    }
    if let Some(page) = page_mut(doc, built.page).filter(|_| !glue.is_empty()) {
        page.connects = page.connects.iter().cloned().chain(glue).collect();
    }
    recalculate(doc, built.page, moved).ok()?;
    Some(!built.links.on_links.is_empty())
}

/// The middle of the connector that `on` ends on, which holds it as its own point where the end is to be glued to it.
fn middle_of(doc: &mut Document, built: &Built, on: &OnLink) -> Option<FlowPoint> {
    let shape = shape_at(doc, built.page, place_of(built, on.other))?;
    let point = FlowPoint { flow: shape.id, at: links::middle(shape)? };
    if on.is_glued {
        let ends = links::ends_now(shape)?;
        flow_points::hold(shape, ends, point.at);
    }
    Some(point)
}

/// Where the connector at `link` of the file's page is in the page's list of shapes.
fn place_of(built: &Built, link: usize) -> usize {
    built.links.first.saturating_add(link)
}

/// The cells `cells` of the connector at `link` of the file's page.
fn cells_of(built: &Built, link: usize, cells: [CellAddr; 2]) -> impl Iterator<Item = (SheetRef, CellAddr)> + use<> {
    let path = u32::try_from(place_of(built, link)).ok().map(|at| vec![at]);
    let of = path.map(|path| SheetRef::Shape(ShapeRef { owner: Owner::Page(built.page), path }));
    of.into_iter().flat_map(move |of| cells.clone().map(|cell| (of.clone(), cell)))
}

/// The message flows of `page` between a shape and a pool.
fn messages(page: &Page) -> Vec<Message> {
    let flows = page.links.iter().enumerate().filter(|(_, link)| link.kind == LinkKind::Message);
    let between = |(link, flow): (usize, &Link)| match (flow.from, flow.to) {
        (End::Node(shape), End::Pool(pool)) => Some(Message { link, shape, pool, is_from_shape: true }),
        (End::Pool(pool), End::Node(shape)) => Some(Message { link, shape, pool, is_from_shape: false }),
        _ => None,
    };
    flows.filter_map(between).collect()
}

/// Lays the message flows straight that can be. → their `ID`s.
fn lay_messages(doc: &mut Document, built: &Built) -> HashSet<u32> {
    if built.messages.is_empty() {
        return HashSet::new();
    }
    let (pools, first) = &built.pools;
    let boxes = |places: &mut dyn Iterator<Item = usize>| places.map(|at| frame(doc, built.page, at)).collect::<Option<Vec<_>>>();
    let Some((shapes, pools)) = boxes(&mut (*first..built.links.first)).zip(boxes(&mut pools.iter().copied())) else { return HashSet::new() };
    let mut laid = HashSet::new();
    for (link, from, to) in upright::paths(&built.messages, &shapes, &pools) {
        if let (Some(id), Some(shape)) = (built.links.ids.get(link), shape_at(doc, built.page, built.links.first.saturating_add(link))) {
            links::lay_straight(shape, from, to);
            laid.insert(*id);
        }
    }
    laid
}

/// How far from its activity's middle the event at `place` of `count` on it stands.
#[expect(clippy::cast_precision_loss, reason = "a page holds at most MAX_NODES boundary events, exact in f64")]
pub(super) fn along_activity(place: usize, count: usize) -> f64 {
    (place as f64 + 1.0 - (count as f64 + 1.0) / 2.0) * EVENT_PITCH
}
