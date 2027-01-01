//! The path of a one-dimensional shape's shown `Geometry` sections and the runs it draws.

use diacraft_doc::SheetRef;
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::block::Block;

use super::super::line_path::{self, JOINED};
use super::super::outline::{self, Section, Step};
use super::super::scene::path::end_of;
use super::super::shape::Mapper;
use crate::draw::connectors::block;

/// The path of a one-dimensional shape's shown `Geometry` sections.
pub(super) struct Path {
    pub(super) sections: Vec<Section>,
    /// Whether every row is a straight one.
    pub(super) straight: bool,
    /// Whether the route is one DiaCraft wrote and keeps: its sections are one route, however many runs its line jumps cut it into.
    routed: bool,
    /// The wide arrow or the pair of lines that the connector is drawn as: its section is the route alone, which draw.io draws the outline along.
    pub(super) block: Option<Block>,
}

impl Path {
    /// The runs that the path draws, one for each that has a leg or a curve in a section with a line or a fill, each with whether it ends where it began: a polygon or a
    /// curve that comes back to its start. A straight section that goes on where the line before it ends draws that run on.
    fn runs(&self, size: Size) -> Vec<bool> {
        let mut steps: Vec<Step> = Vec::new();
        let mut lined = false;
        for (section, walked) in self.sections.iter().zip(outline::walk_all(&self.sections, size)) {
            let Some(walked) = walked.filter(|_| !(section.no_fill && section.no_line)) else { continue };
            let goes_on = self.straight && lined && !section.no_line;
            for step in walked {
                let stays =
                    matches!(step, Step::Move(to) if goes_on && steps.last().and_then(end_of).is_some_and(|from| from.distance(to) <= JOINED));
                if !stays {
                    steps.push(step);
                }
            }
            lined = !section.no_line;
        }
        let drawn = |run: &&[Step]| run.iter().any(|step| !matches!(step, Step::Move(_) | Step::Close));
        let closed = |run: &[Step]| {
            let curved = run.iter().any(|step| matches!(step, Step::Quad(..) | Step::Cubic(..) | Step::Arc { .. }));
            has_polygon(run) || curved && run.iter().any(|step| matches!(step, Step::Close))
        };
        steps.split(|step| matches!(step, Step::Move(_))).filter(drawn).map(closed).collect()
    }

    /// Whether the path has sections and none of them has a line.
    pub(super) fn has_no_line(&self) -> bool {
        !self.sections.is_empty() && self.sections.iter().all(|section| section.no_line)
    }

    /// Whether some run ends where it began.
    pub(super) fn closes(&self, size: Size) -> bool {
        self.runs(size).into_iter().any(|closed| closed)
    }

    /// Whether the path draws more than one line: a route's line jumps are no second line of it.
    pub(super) fn has_several_runs(&self, size: Size) -> bool {
        !self.routed && self.runs(size).len() > 1
    }
}

pub(super) fn path_of(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> (Path, bool) {
    let (mut sections, cut) = outline::shown_for(mapper.reader, sheet, mapper.rows, mapper.is_hidden(sheet));
    let block = block::block_of(mapper.reader, sheet);
    if block.is_some() {
        sections.retain(|section| section.ix == Some(0));
        sections.iter_mut().for_each(|section| section.no_line = false);
    }
    let routed = mapper.reader.is_routed(sheet);
    let straight = line_path::is_straight(&sections, routed);
    (Path { sections, straight, routed, block }, cut)
}

/// Whether a section's steps hold a run of two lines or more that is closed.
fn has_polygon(steps: &[Step]) -> bool {
    let mut legs = 0usize;
    for step in steps {
        match step {
            Step::Move(_) => legs = 0,
            Step::Line(_) => legs += 1,
            Step::Close if legs >= 2 => return true,
            _ => {}
        }
    }
    false
}

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/engine/src/draw/copy/diagram_copy/edge/path/kani_proofs.rs"]
mod kani_proofs;
