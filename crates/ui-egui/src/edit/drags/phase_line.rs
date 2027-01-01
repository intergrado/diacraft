//! The lines between the phases of a cross-functional flowchart, as the window takes hold of them.
//!
//! Each phase has a line at its far end, in the band beside the lanes, so the end of the last phase is one too; inside a lane the lane is taken. The lines are worked out from what
//! [`describe`] says of the page, once for the drawing's generation, revision and page (`docs/commands/window.md`, `window.swimlaneDo`). A press on a line starts the resize of its phase
//! by the far handle, so the drag is that handle's drag in every way. A Separator held over the flowchart is drawn as the line it would make ([`SplitGhost`]).

use diacraft_engine::draw::container::swimlane::{StructureInfo, describe};
use diacraft_engine::draw::container::{Dir, MIN_INCHES};
use egui::{CursorIcon, Pos2};

use super::gesture::{Mode, page_cursor};
use crate::app::DiacraftApp;
use crate::canvas::touch;
use crate::edit::geom::{Basis, Handle, P};
use crate::edit::{Cx, HIT_REACH};

/// The narrowest band that still holds a line, in paper inches: a phase that stands out less than this has none.
const NO_BAND: f64 = 1.0e-9;

/// The lines of the flowcharts of the page on view, read once for the drawing.
#[derive(Debug, Default)]
pub(crate) struct PhaseLines {
    /// The drawing's generation, its revision and the page they were read for.
    key: Option<(u64, u64, u32)>,
    flowcharts: Vec<Flowchart>,
}

/// The line at the far end of a phase, in the band.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PhaseLine {
    /// The phase before the line.
    pub phase: u32,
    /// The ends of the line on the page, in paper inches.
    pub from: P,
    pub to: P,
    /// The side of the phase that the line is, as the page sees it.
    pub handle: Handle,
}

/// What a Separator held at a place of the page would do.
#[derive(Debug, PartialEq)]
pub(crate) enum SplitGhost {
    /// It splits a phase along this line, which runs from one end of it to the other.
    Line(P, P),
    /// Its drop is refused: it is too near a line.
    Refused,
    /// It is over no phase.
    Elsewhere,
}

/// What of one flowchart of the page a line and a Separator are worked with.
#[derive(Debug)]
struct Flowchart {
    /// The frame's box, or the lanes' with no frame (paper inches: left, bottom, right, top).
    rect: Option<[f64; 4]>,
    pool: bool,
    dir: Dir,
    /// The box of each phase.
    phases: Vec<[f64; 4]>,
    /// The edge of the lanes where the phases start: the first phase is split by how far the point is from it, so that the lanes' titles count, as the drop does.
    start: Option<f64>,
    lines: Vec<PhaseLine>,
    /// The frame, the two lists and the phases: what may lie at a line without keeping it from the pointer.
    parts: Vec<u32>,
}

impl PhaseLines {
    /// The line nearest `p` within `reach` inches, and its flowchart.
    fn nearest(&self, p: P, reach: f64) -> Option<(&Flowchart, &PhaseLine)> {
        let every = self.flowcharts.iter().flat_map(|chart| chart.lines.iter().map(move |line| (chart, line)));
        let near = every.map(|(chart, line)| (distance_to(line, p), chart, line)).filter(|(d, ..)| *d <= reach);
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, chart, line)| (chart, line))
    }

    /// What a Separator dropped at `p` would do: it splits the phase it is dropped across, at the point, in the flowchart the point is over.
    fn split_at(&self, p: P) -> SplitGhost {
        let Some(chart) = self.flowcharts.iter().find(|chart| chart.rect.is_some_and(|r| within(r, p))) else { return SplitGhost::Elsewhere };
        let Some((n, &[x0, y0, x1, y1])) = chart.phases.iter().enumerate().find(|(_, r)| within(**r, p)) else { return SplitGhost::Elsewhere };
        let (at, mut lo, mut hi) = match chart.dir {
            Dir::Down => (p.0, x0, x1),
            Dir::Across => (p.1, y0, y1),
        };
        if n == 0
            && let Some(start) = chart.start
        {
            (lo, hi) = (lo.min(start), hi.max(start));
        }
        if at - lo < MIN_INCHES || hi - at < MIN_INCHES {
            return SplitGhost::Refused;
        }
        match chart.dir {
            Dir::Down => SplitGhost::Line((p.0, y0), (p.0, y1)),
            Dir::Across => SplitGhost::Line((x0, p.1), (x1, p.1)),
        }
    }

    /// Whether `p` is over a pool, where a Lane is put into the pool by rule.
    fn over_pool(&self, p: P) -> bool {
        self.flowcharts.iter().any(|chart| chart.pool && chart.rect.is_some_and(|r| within(r, p)))
    }
}

impl DiacraftApp {
    /// Reads the lines of `page` once for the drawing's generation and revision. A page with no swimlanes is not read, and one the engine cannot read in the work one command may take has
    /// no lines.
    pub(in crate::edit) fn phase_lines_update(&mut self, page: u32) {
        if !self.swimlane_present() || self.group_on_view(page).is_some() {
            self.ui.swimlane.phase_lines = PhaseLines::default();
            return;
        }
        let key = (self.ui.generation, self.session.revision(), page);
        if self.ui.swimlane.phase_lines.key == Some(key) {
            return;
        }
        let structures = self.session.document().map(|doc| {
            crate::test_support::edit::phases_described();
            describe(doc, page).unwrap_or_default()
        });
        let flowcharts = structures.unwrap_or_default().iter().map(flowchart_of).collect();
        self.ui.swimlane.phase_lines = PhaseLines { key: Some(key), flowcharts };
    }

    /// What a Separator held at `p` on `page` would do.
    pub(in crate::edit) fn separator_ghost(&mut self, page: u32, p: P) -> SplitGhost {
        self.phase_lines_update(page);
        self.ui.swimlane.phase_lines.split_at(p)
    }

    /// Whether `p` on `page` is over a pool.
    pub(in crate::edit) fn over_pool(&mut self, page: u32, p: P) -> bool {
        self.phase_lines_update(page);
        self.ui.swimlane.phase_lines.over_pool(p)
    }

    /// The line a pointer at `p` takes hold of, `reach` inches from it: none where a shape that is no phase, list or frame of the line's flowchart is met, so a shape over the band, a
    /// connector across it and a lane beside it keep the press, and none of a phase that cannot be picked or sized.
    pub(in crate::edit) fn phase_line_at(&self, cx: &Cx, p: P, reach: f64) -> Option<&PhaseLine> {
        let (chart, line) = self.ui.swimlane.phase_lines.nearest(p, reach)?;
        let scene = self.ui.edit.scene.as_ref().filter(|scene| scene.page == cx.page)?;
        if scene.hit(p, cx.reach(HIT_REACH)).is_some_and(|hit| !chart.parts.contains(&hit.id)) {
            return None;
        }
        let item = scene.get(line.phase).filter(|_| scene.selectable(line.phase))?;
        let basis = item.basis()?;
        (item.resizable() && !item.in_turned_group && item.takes_handle(own_handle(&basis, line.handle))).then_some(line)
    }

    /// A press at `p` on a line: its phase is selected and the resize of its far handle begins.
    pub(in crate::edit) fn press_on_phase_line(&mut self, cx: &Cx, p: P) -> Option<Mode> {
        let line = self.phase_line_at(cx, p, cx.reach(HIT_REACH))?;
        let (id, side) = (line.phase, line.handle);
        let basis = self.ui.edit.scene.as_ref()?.get(id)?.basis()?;
        self.set_selection(cx.page, vec![id]);
        Some(Mode::Resize { id, handle: own_handle(&basis, side), basis })
    }

    /// The cursor over a line: the arrows that make something wider, across the line.
    pub(in crate::edit) fn phase_line_cursor(&self, cx: &Cx, p: P) -> Option<CursorIcon> {
        self.phase_line_at(cx, p, cx.reach(HIT_REACH)).map(|line| page_cursor(line.handle))
    }

    /// Where a finger held at `at` takes hold of a line: the middle of it, which is in the band, so that the mouse's press there takes the same line.
    pub(in crate::edit) fn finger_phase_line(&mut self, cx: &Cx, at: Pos2) -> Option<Pos2> {
        self.phase_lines_update(cx.page);
        let line = self.phase_line_at(cx, cx.page_at(at), cx.reach(touch::REACH))?;
        Some(cx.screen_at(((line.from.0 + line.to.0) / 2.0, (line.from.1 + line.to.1) / 2.0)))
    }
}

/// The lines of the flowchart `st`: one at the far end of each phase, as long as the band is deep.
pub(crate) fn lines_of(st: &StructureInfo) -> Vec<PhaseLine> {
    let Some(lanes) = union_of(st.lanes.iter().filter_map(|lane| lane.rect)) else { return Vec::new() };
    st.phases.iter().filter_map(|phase| line_of(phase.id, phase.rect?, lanes, st.dir, st.right_to_left)).collect()
}

fn flowchart_of(st: &StructureInfo) -> Flowchart {
    let lists = st.frame.into_iter().chain([st.lane_list]).chain(st.phase_list);
    Flowchart {
        rect: st.rect,
        pool: st.pool,
        dir: st.dir,
        phases: st.phases.iter().filter_map(|phase| phase.rect).collect(),
        // The left of lanes that lie (the right from right to left), the top of lanes that stand.
        start: union_of(st.lanes.iter().filter_map(|lane| lane.rect)).map(|[x0, _, x1, y1]| match st.dir {
            Dir::Down if st.right_to_left => x1,
            Dir::Down => x0,
            Dir::Across => y1,
        }),
        lines: lines_of(st),
        parts: lists.chain(st.phases.iter().map(|phase| phase.id)).collect(),
    }
}

/// The line at the far end of the phase `phase` with the box (left, bottom, right, top) beside the lanes' box; `None` where the phase does not stand out beside the lanes.
fn line_of(phase: u32, [x0, y0, x1, y1]: [f64; 4], [lx0, ly0, lx1, ly1]: [f64; 4], dir: Dir, right_to_left: bool) -> Option<PhaseLine> {
    // The band is what the phase holds beside the lanes: above them for lanes that lie across the page, at their side for standing ones.
    let (lo, hi) = match dir {
        Dir::Down => deeper((ly1, y1), (y0, ly0)),
        Dir::Across => deeper((x0, lx0), (lx1, x1)),
    };
    let line = (hi - lo > NO_BAND).then(|| match dir {
        Dir::Down => {
            let (x, handle) = if right_to_left { (x0, Handle::West) } else { (x1, Handle::East) };
            PhaseLine { phase, from: (x, lo), to: (x, hi), handle }
        }
        // Standing lanes' phases run down the page whichever way the lanes are read.
        Dir::Across => PhaseLine { phase, from: (lo, y0), to: (hi, y0), handle: Handle::South },
    });
    // A box that is no number is no place to press.
    line.filter(|line| [line.from.0, line.from.1, line.to.0, line.to.1].iter().all(|v| v.is_finite()))
}

/// Whether `p` is in the box (left, bottom, right, top), its edges too, as a drop reads it.
fn within([x0, y0, x1, y1]: [f64; 4], p: P) -> bool {
    p.0 >= x0 && p.0 <= x1 && p.1 >= y0 && p.1 <= y1
}

/// The smallest box that holds all of `boxes`.
fn union_of(boxes: impl Iterator<Item = [f64; 4]>) -> Option<[f64; 4]> {
    boxes.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

/// The longer of two spans.
fn deeper(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    if a.1 - a.0 >= b.1 - b.0 { a } else { b }
}

/// How far `p` is from the line, which runs along one of the page's axes.
fn distance_to(line: &PhaseLine, p: P) -> f64 {
    // How far `v` lies outside the span from `a` to `b`.
    let off = |v: f64, a: f64, b: f64| (a.min(b) - v).max(v - a.max(b)).max(0.0);
    off(p.0, line.from.0, line.to.0).hypot(off(p.1, line.from.1, line.to.1))
}

/// The handle of the shape laid out as `basis` lays it that faces the way `side` faces on the page: a phase another program drew may be turned or flipped.
fn own_handle(basis: &Basis, side: Handle) -> Handle {
    let (lo, hi) = basis.local_box();
    let middle = basis.to_page(((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0));
    let (dx, dy) = side.edges();
    let toward = |handle: Handle| {
        let at = basis.to_page(handle.at(lo, hi));
        (at.0 - middle.0) * f64::from(dx) + (at.1 - middle.1) * f64::from(dy)
    };
    [Handle::East, Handle::West, Handle::North, Handle::South].into_iter().max_by(|a, b| toward(*a).total_cmp(&toward(*b))).unwrap_or(side)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drags/phase_line/tests.rs"]
mod tests;
