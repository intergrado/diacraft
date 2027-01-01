//! The second try of a connector on the page: its way past the other shapes, when the path its two ends give meets one.
//!
//! The first path is made from the ends alone (`route.rs`, `route_clear.rs`) and stays when it is clear, so a connector with nothing in its way is drawn as it always was. Else the connector
//! takes the lane a layout kept for it (`lane.rs`), or the way the router finds round the obstacles of the page's scene (`diacraft_route`). A curve has its corners held off the shapes
//! (`curve.rs`), and a label moves along the path to a place that is clear (`spot.rs`).
//!
//! A straight connector goes round nothing. It takes a lane all the same where a layout asks for it.

mod curve;
mod lane;
mod obstacle_routing;
mod spot;

use std::cmp::Ordering;

use diacraft_doc::ShapeRef;
use diacraft_route::{Clearance, Dir, DirSet, End, Outcome, Point, Rect, Request, Settings, Wires, Work, enters_any, route};

use crate::draw::connectors::EndFacts;
use crate::draw::label;
use crate::draw::line_end::{Leg, length_along};
use crate::draw::read::Reader;
use crate::draw::route::{self as first_try, P};
use crate::draw::route_clear;
use crate::draw::route_scene::Scene;
use crate::draw::rows::cubic;
use crate::draw::style::PathStyle;

pub(in crate::draw) use lane::Lanes;
pub(in crate::draw) use obstacle_routing::ObstacleRouting;

/// Membership checks in the router are linear in the exemptions. A stack of many boxes covering the ends keeps the old route.
const MAX_EXEMPT: usize = 16;

/// What the measure of a label is charged, in steps of the work: about what a search of a small area costs.
const LABEL_STEPS: u64 = 2_000;

/// Two routes whose costs are nearer than this, in drawing units, cost the same: what the rounding of the router's places leaves (the middle of a room is worked out, not given).
const SAME_COST: f64 = 1.0e-6;

/// The connector a second try is asked for.
pub(in crate::draw) struct Asked<'a> {
    pub id: u32,
    pub style: PathStyle,
    /// The way its routing style flows, which a way round a shape prefers to set out by. `None` for a style with no direction.
    pub lean: Option<first_try::Dir>,
    /// The path the two ends give, in page coordinates, after resolving glue and routing round the glued shapes.
    pub path: &'a [P],
    /// The path a line with a free end takes in its place where a shape stands in the way of that one.
    pub other: Option<&'a [P]>,
    pub ends: [&'a EndFacts; 2],
    /// The shapes the ends are glued to.
    pub glued: [Option<u32>; 2],
    /// Where the connector is, for its label.
    pub at: &'a ShapeRef,
}

/// A way past the shapes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::draw) struct Way {
    /// Its corners, the two ends among them.
    pub corners: Vec<P>,
    /// The control points of the curve a curved connector draws along it, when they are more than its corners.
    pub control: Option<Vec<P>>,
    /// Where the label stands, when it is not where the route alone puts it.
    pub label_at: Option<P>,
    /// Whether its corners are those of the lane a layout kept for the connector.
    pub on_lane: bool,
}

/// What the second try came to.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::draw) enum Second {
    /// The first path meets no shape.
    Clear,
    Past(Way),
    /// There is no way past the shapes.
    NoWay,
    /// The search was given up before it was done.
    GivenUp(GivenUp),
}

/// Why a search for a way was given up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw) enum GivenUp {
    /// The work of the edit, or of one route, ran out.
    Work,
    /// The way has more corners than a route may have.
    Corners,
}

/// The obstacles one connector has to pass.
struct Field<'a, 'r> {
    scene: &'a Scene,
    work: &'a mut Work,
    ends: [Point; 2],
    /// The obstacles that are none for this connector, since they hold an end of it.
    exempt: Vec<u32>,
    /// Those and the shapes the ends are glued to, whose real outlines the first path and [`route_clear::crosses`] keep to.
    passed: Vec<u32>,
    /// The connector, and its label once it is asked for.
    connector: (&'a Reader<'r>, &'a ShapeRef),
    label: Option<Option<label::Own>>,
}

/// A place an end of a search may be at, and the way it leaves by, if it has one.
type Start = (Point, Option<Dir>);

/// The best way found so far: whether it runs along a line it is glued to and how wide it passes, its cost, its bends and its corners.
type Best = ((bool, Clearance), f64, usize, Vec<P>);

impl<'a, 'r> Field<'a, 'r> {
    /// `None` for ends that are no places or one place.
    fn new(
        scene: &'a Scene,
        work: &'a mut Work,
        connector: (&'a Reader<'r>, &'a ShapeRef),
        asked: &Asked<'_>,
    ) -> Result<Option<Field<'a, 'r>>, GivenUp> {
        let (Some(&begin), Some(&end)) = (asked.path.first(), asked.path.last()) else { return Ok(None) };
        let ends = [begin, end].map(|(x, y)| Point::new(x, y));
        if !ends.iter().all(Point::is_ok) || ends[0] == ends[1] {
            return Ok(None);
        }
        let mut exempt = Vec::new();
        // Only a shape whose box holds an end is none. One that holds just the place a stub reaches is gone round: the router shortens that stub (item 4, item 5).
        for at in ends {
            exempt.extend(holders(scene, work, at).ok_or(GivenUp::Work)?);
        }
        exempt.sort_unstable();
        exempt.dedup();
        if exempt.len() > MAX_EXEMPT {
            return Ok(None);
        }
        let passed = exempt.iter().copied().chain(asked.glued.into_iter().flatten()).collect();
        Ok(Some(Field { scene, work, ends, exempt, passed, connector, label: None }))
    }

    /// The connector's own label, as a route places it: measured the first time it is asked for, at a charge of [`LABEL_STEPS`].
    fn label(&mut self) -> Option<label::Own> {
        if let Some(known) = self.label {
            return known;
        }
        let own = self.work.charge(LABEL_STEPS).then(|| label::own(self.connector.0, self.connector.1)).flatten();
        self.label = Some(own);
        own
    }

    /// Whether a leg of `path` goes into an obstacle.
    fn meets(&mut self, path: &[P]) -> bool {
        let points: Vec<Point> = path.iter().map(|&(x, y)| Point::new(x, y)).collect();
        enters_any(self.scene.obstacles(), &points, &self.passed, self.work)
    }

    /// Whether what a connector of `style` draws along `corners` goes into an obstacle.
    fn meets_drawn(&mut self, corners: &[P], style: PathStyle) -> bool {
        self.meets(corners) || (style == PathStyle::Curved && corners.len() > 2 && self.meets(&curve::drawn_along(corners)))
    }

    /// The gap a path aims to keep from a shape, the smaller of the two axes.
    fn clearance(&self) -> f64 {
        let (x, y) = self.scene.settings().clearance;
        x.min(y)
    }

    /// The second try with the lane the layout kept, if it kept one, and whether the connector takes it even where its path is clear.
    fn second(&mut self, asked: &Asked<'_>, lane: Option<(&diacraft_layout::Lane, bool)>) -> Second {
        let is_clear = !self.meets_drawn(asked.path, asked.style);
        if is_clear && lane.is_none() {
            return Second::Clear;
        }
        if is_clear && !lane.is_some_and(|(_, is_apart)| is_apart) {
            // A layout places labels too: one that meets a shape moves along the path, or goes to the lane with its connector.
            let Some(label) = self.label() else { return Second::Clear };
            let control = (asked.style == PathStyle::Curved).then(|| cubic::control_points(asked.path));
            match spot::find(self, asked.path, control.as_deref(), label, None) {
                spot::Spot::AsRouted => return Second::Clear,
                spot::Spot::At(at) => return Second::Past(Way { corners: asked.path.to_vec(), label_at: Some(at), ..Way::default() }),
                spot::Spot::None => {}
            }
        }
        if let Some((lane, is_apart)) = lane
            && let Some(corners) = lane::through(self, asked, lane, is_apart)
        {
            return Second::Past(Way { on_lane: true, ..self.way(corners, asked, lane.label, is_apart) });
        }
        if is_clear {
            return Second::Clear;
        }
        if asked.style == PathStyle::Curved && !self.meets(asked.path) {
            return Second::Past(self.way(asked.path.to_vec(), asked, None, false));
        }
        if asked.style == PathStyle::Straight {
            return Second::NoWay;
        }
        if let Some(other) = asked.other.filter(|other| !self.meets(other)) {
            return Second::Past(self.way(other.to_vec(), asked, None, false));
        }
        match self.round(asked) {
            Ok(Some(corners)) => Second::Past(self.way(corners, asked, None, false)),
            Ok(None) => Second::NoWay,
            Err(given_up) => Second::GivenUp(given_up),
        }
    }

    /// The way round the obstacles that the router finds (items 5 and 8): from each place an end may leave from ([`places_to_leave`]), the one that keeps the widest clearance, since a
    /// smaller one is for where no place gives a way; of those the cheapest, and of two as cheap the one of fewer bends; the first found of two alike. A way that sets out against the
    /// flow of the connector's style costs as much more here as in the router's own search: the settings of the one are the settings of the other. A way that runs along a line
    /// that an end is on is for where every other way does too.
    fn round(&mut self, asked: &Asked<'_>) -> Result<Option<Vec<P>>, GivenUp> {
        let [begin, end] = self.ends;
        let [from, to] = asked.ends;
        let settings = self.scene.settings_leaning(asked.lean.map(router_way));
        let lines: Vec<Leg> = asked.ends.iter().filter_map(|end| end.line.as_ref()).flat_map(|line| line.legs.iter().copied()).collect();
        let mut best: Option<Best> = None;
        for first in places_to_leave(begin, from) {
            for last in places_to_leave(end, to) {
                let Some((clearance, corners)) = self.search([first, last], asked, &settings)? else { continue };
                let (cost, bends) = price(&corners, settings.bend);
                let cost = cost + lean_cost(&corners, settings.lean);
                let kept = (length_along(&corners, &lines) > SAME_COST, clearance);
                let is_better = best.as_ref().is_none_or(|(widest, least, fewest, _)| match kept.cmp(widest) {
                    Ordering::Less => true,
                    Ordering::Equal => cost < least - SAME_COST || (cost <= least + SAME_COST && bends < *fewest),
                    Ordering::Greater => false,
                });
                if is_better {
                    best = Some((kept, cost, bends, corners));
                }
            }
        }
        Ok(best.map(|(.., corners)| corners))
    }

    /// One search of the router with `settings` between the ends `starts`, each a place and the way it leaves, if any, and the clearance its way keeps: the shapes that hold either of
    /// them are none for it.
    fn search(&mut self, starts: [Start; 2], asked: &Asked<'_>, settings: &Settings) -> Result<Option<(Clearance, Vec<P>)>, GivenUp> {
        let mut exempt = self.exempt.clone();
        for (at, _) in starts {
            exempt.extend(holders(self.scene, self.work, at).ok_or(GivenUp::Work)?);
        }
        exempt.sort_unstable();
        exempt.dedup();
        let [(begin, begin_way), (end, end_way)] = starts;
        let end_of = |at: Point, way: Option<Dir>, stands_on: Option<u32>| End { at, ways: way.map_or(DirSet::ANY, DirSet::only), stands_on };
        let request =
            Request { begin: end_of(begin, begin_way, asked.glued[0]), end: end_of(end, end_way, asked.glued[1]), exempt, glued: asked.glued };
        // The search avoids shapes only. The existing wires include this connector's previous path.
        let wires = Wires::new(Vec::new());
        match route(self.scene.obstacles(), &wires, &request, settings, self.work) {
            Outcome::Routed { points, clearance, .. } => {
                let corners: Vec<P> = points.into_iter().map(|point| (point.x, point.y)).collect();
                let ways = [begin_way.map(first_way), end_way.map(first_way)];
                Ok((!crosses_glued_leaving(&corners, ways, asked)).then_some((clearance, corners)))
            }
            Outcome::NoWay => Ok(None),
            Outcome::OutOfWork => Err(GivenUp::Work),
            Outcome::Refused(_) => Err(GivenUp::Corners),
        }
    }

    /// The way along `corners`, with the curve and the label it carries. `kept` is the place a layout kept for the label, and `is_beside` whether the way runs beside those of other
    /// connectors between the same two shapes ([`curve::control`]).
    fn way(&mut self, corners: Vec<P>, asked: &Asked<'_>, kept: Option<P>, is_beside: bool) -> Way {
        let control = (asked.style == PathStyle::Curved).then(|| curve::control(self, &corners, is_beside)).flatten();
        let drawn_on = (asked.style == PathStyle::Curved).then(|| control.clone().unwrap_or_else(|| cubic::control_points(&corners)));
        let label_at = self.label().and_then(|label| match spot::find(self, &corners, drawn_on.as_deref(), label, kept) {
            spot::Spot::At(at) => Some(at),
            // The curve held off a shape is not the one its corners alone give.
            spot::Spot::AsRouted if control.is_some() => label.place(&corners, control.as_deref()),
            spot::Spot::AsRouted | spot::Spot::None => None,
        });
        Way { corners, control, label_at, on_lane: false }
    }
}

/// An exempt axis-aligned box may still hold a glued shape the route must not cross.
fn crosses_glued(corners: &[P], asked: &Asked<'_>) -> bool {
    let [from, to] = asked.ends;
    crosses_glued_leaving(corners, [from.dir, to.dir], asked)
}

/// [`crosses_glued`] for a route whose ends are its first and last corner and leave by `ways`.
fn crosses_glued_leaving(corners: &[P], ways: [Option<first_try::Dir>; 2], asked: &Asked<'_>) -> bool {
    let (Some(&begin), Some(&end)) = (corners.first(), corners.last()) else { return true };
    let [from, to] = asked.ends;
    route_clear::crosses(corners, begin, ways[0], end, ways[1], from.quad.as_ref(), to.quad.as_ref())
}

/// Where an end at `at` may leave from: on a shape that takes a line at its connection points only, from where it is and from the point of each other side that has one; else as [`starts`] says.
fn places_to_leave(at: Point, facts: &EndFacts) -> Vec<Start> {
    let Some(points) = &facts.only_at else { return starts(at, facts) };
    let here = (at, facts.dir.map(router_way));
    let others = points.iter().map(|&(place, way)| (Point::new(place.0, place.1), Some(router_way(way)))).filter(|&(_, way)| way != here.1);
    std::iter::once(here).chain(others).collect()
}

/// Where an end at `at` may leave from (item 5): an end glued to the whole of a shape whose box is level and upright from where it is and from the middle of each other side of
/// the box, outward; an end on a line from where it is, by each way that does not run along the line; any other end from where it is, the way its point faces.
fn starts(at: Point, facts: &EndFacts) -> Vec<Start> {
    let here = (at, facts.dir.map(router_way));
    if let Some(line) = &facts.line {
        let others = line.ways.iter().map(|way| Some(router_way(*way))).filter(|way| *way != here.1);
        return std::iter::once(here).chain(others.map(|way| (at, way))).collect();
    }
    let Some(sides) = facts.quad.as_ref().filter(|_| facts.whole).and_then(sides) else { return vec![here] };
    std::iter::once(here).chain(sides.into_iter().filter(|&(_, way)| Some(way) != here.1).map(|(at, way)| (at, Some(way)))).collect()
}

/// The middle of each side of the box `quad`, and the way out of it, right, up, left and down: `None` for a box that is not level and upright, or has no area.
fn sides(quad: &route_clear::Quad) -> Option<[(Point, Dir); 4]> {
    let (x0, x1) = quad.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
    let (y0, y1) = quad.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.1), hi.max(p.1)));
    let on_box = |v: f64, lo: f64, hi: f64| (v - lo).abs() <= SAME_COST || (v - hi).abs() <= SAME_COST;
    let is_box = quad.iter().all(|p| on_box(p.0, x0, x1) && on_box(p.1, y0, y1)) && x1 - x0 > SAME_COST && y1 - y0 > SAME_COST;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    is_box
        .then(|| [(Point::new(x1, cy), Dir::Right), (Point::new(cx, y1), Dir::Up), (Point::new(x0, cy), Dir::Left), (Point::new(cx, y0), Dir::Down)])
}

/// What a route along `corners` costs, its length and `bend` for each corner between its ends, and how many corners those are.
#[expect(clippy::cast_precision_loss, reason = "the router's route holds at most MAX_ROUTE_POINTS (48) corners, exact in f64")]
fn price(corners: &[P], bend: f64) -> (f64, usize) {
    let length: f64 = corners.windows(2).filter_map(|leg| Some((leg.get(1)?.0 - leg.first()?.0).hypot(leg.get(1)?.1 - leg.first()?.1))).sum();
    let bends = corners.len().saturating_sub(2);
    (length + bend * bends as f64, bends)
}

/// What a route along `corners` costs more for a first leg against the flow of `lean`, the way and the cost of the router's settings: what the router counts for it.
fn lean_cost(corners: &[P], lean: Option<(Dir, f64)>) -> f64 {
    let (Some((flow, cost)), [first, second, ..], Some(last)) = (lean, corners, corners.last()) else { return 0.0 };
    let way = first_try::Dir::from_vector(second.0 - first.0, second.1 - first.1).map(router_way);
    let is_against = way.is_some_and(|way| way.is_against(flow, Point::new(first.0, first.1), Point::new(last.0, last.1)));
    if is_against { cost } else { 0.0 }
}

/// A way of the router as the first try has it.
fn first_way(dir: Dir) -> first_try::Dir {
    match dir {
        Dir::Right => first_try::Dir::Right,
        Dir::Up => first_try::Dir::Up,
        Dir::Left => first_try::Dir::Left,
        Dir::Down => first_try::Dir::Down,
    }
}

/// The obstacles whose box holds `at`, its sides left out. `None` when the work ran out, or a query was cut.
fn holders(scene: &Scene, work: &mut Work, at: Point) -> Option<Vec<u32>> {
    let query = scene.obstacles().query(&Rect::of(at, at), work);
    if query.cut || work.is_spent() {
        return None;
    }
    let holds = |rect: &Rect| rect.x0 < at.x && at.x < rect.x1 && rect.y0 < at.y && at.y < rect.y1;
    Some(query.hits.into_iter().filter(|obstacle| holds(&obstacle.rect)).map(|obstacle| obstacle.id).collect())
}

/// A way of the first try as the router has it.
fn router_way(dir: first_try::Dir) -> Dir {
    match dir {
        first_try::Dir::Right => Dir::Right,
        first_try::Dir::Up => Dir::Up,
        first_try::Dir::Left => Dir::Left,
        first_try::Dir::Down => Dir::Down,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/obstacle_detour/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/obstacle_detour/kani_proofs.rs"]
mod kani_proofs;
