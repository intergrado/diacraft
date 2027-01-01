//! The first separator of a structure with no phases: two phases, which share the length of the lanes, in a list that is made for them or in the empty one the structure has.

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape};

use super::super::lists::{
    Anchor, Dir, MIN_INCHES, Screen, Structure, Trigger, band_beside, direction, mirrored_side, phase_band_inches, relayout, right_to_left,
    structure_of, title_room,
};
use super::super::membership::{Graph, lane_ties};
use super::super::outline::calls::is_all_from_before;
use super::super::page::Page;
use super::super::settings::BAND_INCHES;
use super::phase_split::unlocked_frame;
use super::{Created, Inserted, band_boxes, insert_at, not_part, part, phase_side, set_ties};
use crate::draw::ties::{IN_CONTAINER, IN_LIST, LIST_MEMBERS, Ties};
use crate::draw::{Problem, layers, page_stats};
use crate::stencil::Units;
use crate::stencil::container::Side;
use crate::stencil::swimlane::{Part, keep_strip, list_shape, phase_shape, run_right_to_left};

/// The two phases to make, on a page read: their ids, places and look, and where they go in the page's list.
struct FirstTwo {
    dir: Dir,
    backwards: bool,
    /// The box of the phases, or the lanes' where they have none.
    band_box: Screen,
    boxes: Vec<Screen>,
    side: Side,
    /// How deep the title strip of each phase is, and the drawing units to a paper inch.
    strip: f64,
    inch: f64,
    /// Whether the structure was drawn before a theme reached its kind.
    before: bool,
    list: u32,
    first: u32,
    second: u32,
    /// The place in the page's list after which they go.
    behind: usize,
}

impl FirstTwo {
    fn phases(&self) -> [u32; 2] {
        [self.first, self.second]
    }

    /// The shape of the phase `id`, whose box is `b`: its title strip is no thicker than the band it lies in.
    fn phase(&self, id: u32, b: Screen, label: &str) -> Shape {
        let part = Part { before: self.before, ..part(id, b, self.side, (self.strip, 0.0, self.inch), label) };
        let mut phase = phase_shape(&part);
        if self.strip < BAND_INCHES * self.inch {
            keep_strip(&mut phase, self.strip);
        }
        phase
    }

    /// The list that holds the two, in the frame `frame`.
    fn list_of(&self, frame: u32) -> Shape {
        let mut ties = Ties::default();
        ties.add(IN_CONTAINER, frame);
        for phase in self.phases() {
            ties.add(LIST_MEMBERS, phase);
        }
        let mut list = list_shape(
            &part(self.list, self.band_box, Side::Top, (BAND_INCHES * self.inch, 0.0, self.inch), ""),
            crate::stencil::swimlane::PHASES,
            self.dir.turned().number(),
        );
        set_ties(&mut list, &ties);
        // Phases that run across a flowchart from right to left say so; the phases of standing lanes have their labels at the right.
        if self.backwards && self.dir == Dir::Down {
            run_right_to_left(&mut list);
        }
        list
    }
}

/// The first separator of a structure with no phases: two phases that share the length of the lanes. A list of phases that lost its last one, as an older version could leave it, takes them; a
/// structure with no list is given one.
pub(super) fn first_phases(doc: &mut Document, page: u32, s: &Structure, label: &str, above: u32) -> Result<Inserted, Problem> {
    let frame = unlocked_frame(doc, page, s)?;
    let two = plan_two(doc, page, s, frame, above)?;
    match s.phases {
        Some(list) => fill_list(doc, page, list, &two, label)?,
        None => make_list(doc, page, frame, &two, label)?,
    }
    let again = {
        let p = Page::read(doc, page)?;
        structure_of(&p, two.list)?.ok_or_else(|| Problem::failed("the list of phases was not found after it was made"))?
    };
    relayout(doc, page, &again, Trigger::Lanes, Anchor::List)?;
    lane_ties::ties_after_lines(doc, page, &again)?;
    // The list of phases that is made for a styled structure takes the inside's fill; one that is there keeps the fill it has.
    if s.phases.is_none() {
        super::super::swimlane_style::follow(doc, page, two.list, None)?;
    }
    Ok(Inserted {
        id: two.first,
        list: two.list,
        index: 0,
        made: Some(Created { frame, lane_list: s.lanes, lanes: Vec::new(), phase_list: Some(two.list), phases: two.phases().to_vec() }),
    })
}

/// Reads where the two phases go.
fn plan_two(doc: &Document, page: u32, s: &Structure, frame: u32, above: u32) -> Result<FirstTwo, Problem> {
    let p = Page::read(doc, page)?;
    let inch = p.k;
    let dir = direction(&p, s.lanes)?.ok_or_else(|| not_part(s.lanes))?;
    let backwards = right_to_left(&p, s, dir)?;
    let lanes = p.bounds(s.lanes)?.map(Screen::of).ok_or_else(|| Problem::failed("the list of lanes has no box"))?;
    let titles = title_room(&p, s, dir, backwards)?;
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count.saturating_add(3) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let mut last = highest.max(above);
    let mut fresh = || -> Result<u32, Problem> {
        last = last.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        Ok(last)
    };
    let list = match s.phases {
        Some(list) => list,
        None => fresh()?,
    };
    let (first, second) = (fresh()?, fresh()?);
    let band = match s.phases {
        Some(list) => band_beside(&p, list, dir, lanes, &[])?,
        None => phase_band_inches(Units::of_page(doc, page)) * inch,
    };
    // The titles are at the lanes' start, which a structure that runs from right to left has at its right.
    let mirrored = backwards && dir == Dir::Down;
    let seen = |b: Screen| if mirrored { b.mirrored() } else { b };
    let half = lanes.cross(dir) / 2.0;
    let (boxes, band_box) = band_boxes(dir, seen(lanes), band, &[half, half], (titles, MIN_INCHES * inch));
    Ok(FirstTwo {
        dir,
        backwards,
        band_box: band_box.map_or(lanes, seen),
        boxes: boxes.into_iter().map(seen).collect(),
        side: if backwards { mirrored_side(phase_side(dir)) } else { phase_side(dir) },
        strip: (BAND_INCHES * inch).min(band),
        inch,
        before: is_all_from_before(&p, s)?,
        list,
        first,
        second,
        // They go in front of the list of lanes, whose fill is the inside of a styled structure, and behind the lanes; in a list that is there, in front of it.
        behind: s.phases.and_then(|list| p.at(list)).or_else(|| p.at(s.lanes)).or_else(|| p.at(frame)).unwrap_or(0),
    })
}

/// Makes the list with its two phases, and the frame holds it.
fn make_list(doc: &mut Document, page: u32, frame: u32, two: &FirstTwo, label: &str) -> Result<(), Problem> {
    let mut made = vec![two.list_of(frame)];
    for (id, b) in two.phases().into_iter().zip(&two.boxes) {
        let mut phase = two.phase(id, *b, label);
        let mut ties = Ties::default();
        ties.add(IN_LIST, two.list);
        set_ties(&mut phase, &ties);
        made.push(phase);
    }
    for (n, shape) in made.into_iter().enumerate() {
        insert_at(doc, page, two.behind + 1 + n, shape)?;
    }
    let graph = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        graph.join(&p, frame, two.list, None)?;
        graph
    };
    graph.write(doc, page)?;
    Ok(())
}

/// Puts the two phases in the empty list `list`, which may not be on a locked layer.
fn fill_list(doc: &mut Document, page: u32, list: u32, two: &FirstTwo, label: &str) -> Result<(), Problem> {
    layers::refuse_locked(doc, page, &[list])?;
    for (n, (id, b)) in two.phases().into_iter().zip(&two.boxes).enumerate() {
        insert_at(doc, page, two.behind + 1 + n, two.phase(id, *b, label))?;
        let graph = {
            let p = Page::read(doc, page)?;
            let mut graph = Graph::new();
            graph.list_put(&p, list, id, Some(n))?;
            graph
        };
        graph.write(doc, page)?;
    }
    Ok(())
}
