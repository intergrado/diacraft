//! The numbers that a file DiaCraft wrote gives its connectors, kept for a save that writes them again (M-OUT-BACK).
//!
//! A connector's cells hold places, and a save that measures them again gives other last digits than the file has. The connectors of another program's file are not kept: a save
//! writes those by DiaCraft's own rules (M-OUT-EDGE). Nor is one whose style says what no save of DiaCraft writes, since it is written with another style, by which its numbers would be read
//! another way.

use std::sync::Arc;

use diacraft_doc::FileLine;

use super::edges::Space;
use super::route::has_edge_style;
use crate::error::DrawioError;
use crate::model::passes::walk::Walk;
use crate::model::{Builder, PageFacts};
use crate::read::cells::Graph;
use crate::read::geom::Pt;
use crate::report::{LineRead, Reading, Unit};
use crate::style::{CellKind, Key, Style};

/// How far along each axis of the file its frame is told, in px.
const REACH: f64 = 100.0;

/// What a line holds beside its waypoints, in bytes.
const LINE_BYTES: usize = std::mem::size_of::<LineRead>() + std::mem::size_of::<FileLine>();

const EXIT: EndKeys = [Key::ExitX, Key::ExitY, Key::ExitDx, Key::ExitDy, Key::ExitPerimeter];

const ENTRY: EndKeys = [Key::EntryX, Key::EntryY, Key::EntryDx, Key::EntryDy, Key::EntryPerimeter];

/// The keys of a fixed end: its shares, its offset and whether it is moved out to the outline.
type EndKeys = [Key; 5];

impl Builder {
    /// Keeps the numbers of each connector of the page as the file gives them, for the engine, which knows when an edit changes a route. `facts` hold the page as it is laid out at last.
    pub(in crate::model) fn note_lines(
        &mut self,
        reading: &mut Reading<'_>,
        graph: &Graph,
        walk: &Walk,
        facts: &PageFacts<'_>,
    ) -> Result<(), DrawioError> {
        for cid in &walk.connectors {
            let (Some(cell), Some(place)) = (graph.cell(*cid), walk.places.get(cid.index())) else { continue };
            let Some(geometry) = cell.geometry.as_deref() else { continue };
            let (Some(begin), Some(end)) = (geometry.source_point, geometry.target_point) else { continue };
            let style = self.styles.resolve(Some(&cell.style), CellKind::Connector, reading)?;
            if !is_written_by_a_save(&style) {
                continue;
            }
            let count = geometry.points.len();
            reading.charge(Unit::ModelItems, u64::try_from(count).unwrap_or(u64::MAX).saturating_add(1))?;
            self.tally.charge(count.saturating_mul(std::mem::size_of::<(f64, f64)>()).saturating_add(LINE_BYTES))?;
            let space = Space::of(walk, place, &facts.layout);
            let at = |x: f64, y: f64| space.map(Pt { x: place.frame.x + x, y: place.frame.y + y });
            let line = FileLine {
                begin: (begin.x, begin.y),
                end: (end.x, end.y),
                points: geometry.points.iter().map(|p| (p.x, p.y)).collect(),
                fixed: [EXIT, ENTRY].map(|[x, y, ..]| style.num(x).zip(style.num(y))),
                right_angles: style.text(Key::EdgeStyle) == Some("orthogonalEdgeStyle"),
                frame: [at(0.0, 0.0), at(REACH, 0.0), at(0.0, REACH)],
            };
            reading.report.lines.push(LineRead { page: facts.position, id: place.id, line: Arc::new(line) });
        }
        Ok(())
    }
}

/// Whether the route and the ends of `style` are such as a save of DiaCraft writes: right angles or the points alone, and each end with both its shares, no offset and no outline, or with
/// neither share.
fn is_written_by_a_save(style: &Style) -> bool {
    let route = matches!(style.text(Key::EdgeStyle), None | Some("none" | "orthogonalEdgeStyle"));
    let nothing = |key: Key| style.num(key).unwrap_or(0.0) == 0.0;
    route
        && has_edge_style(style)
        && style.own_value("orthogonalLoop").is_none()
        && [EXIT, ENTRY].into_iter().all(|[x, y, dx, dy, perimeter]| match (style.num(x), style.num(y)) {
            (None, None) => true,
            (Some(_), Some(_)) => nothing(dx) && nothing(dy) && !style.flag(perimeter),
            _ => false,
        })
}
