//! The numbers that the file of the drawing gives a connector, while no edit changed its route: a save writes them again (M-OUT-BACK).

use diacraft_doc::{Connect, FileLine, Owner};
use diacraft_mxfile::write::Point as Pt;

use super::super::shape::{Mapper, Node};
use super::{MAX_POINTS, glue_rows};

/// How far along each axis of the file the reader told the file's frame, in px.
const REACH: f64 = 100.0;

/// How near a place of the file's frame must be to where a save writes it, in px.
const SAME: f64 = 1.0e-3;

/// What the file gives a connector, and where the places of the file are now: a group that moved took them with it.
pub(super) struct Given<'d> {
    line: &'d FileLine,
    /// The place (0, 0) of the file, in the px of the save.
    zero: Pt,
}

impl<'d> Given<'d> {
    /// What the file gives the connector of `node`, whose ends are glued as `glue` says, with its places in px less `origin`. `None` for a connector the file gives nothing or that an edit
    /// changed, for one with an end on a shape that is not written, which ends where it is on the page, and where a px of the file is no px of the save.
    pub(super) fn of(mapper: &Mapper<'_, 'd>, node: &Node, glue: &[Connect], origin: Pt) -> Option<Given<'d>> {
        let Owner::Page(page) = node.at().owner else { return None };
        let reader = mapper.reader;
        let shape = reader.resolver().shape(node.at()).filter(|_| node.left_out.is_empty())?;
        let line = reader.doc().file_lines.line(page, shape).filter(|line| line.points.len() <= MAX_POINTS)?;
        let [zero, across, down] = line.frame.map(|p| mapper.px(node.parent_to_page(reader, p), origin));
        let near = |p: Pt, q: Pt| (p.0 - q.0).abs() <= SAME && (p.1 - q.1).abs() <= SAME;
        let to_scale = near(across, (zero.0 + REACH, zero.1)) && near(down, (zero.0, zero.1 + REACH));
        let written = glue.iter().all(|connect| mapper.ids.contains_key(&connect.to_sheet));
        (to_scale && written).then_some(Given { line, zero })
    }

    /// The first point, the waypoints and the last.
    pub(super) fn points(&self) -> Vec<Pt> {
        let FileLine { begin, end, points, .. } = self.line;
        [begin].into_iter().chain(points).chain([end]).map(|p| (p.0 + self.zero.0, p.1 + self.zero.1)).collect()
    }

    pub(super) fn right_angles(&self) -> bool {
        self.line.right_angles
    }

    /// The shares that the begin (else the end) is fixed at; `None` for an end that the file leaves floating or free.
    pub(super) fn fixed(&self, begin: bool) -> Option<Pt> {
        let [exit, entry] = self.line.fixed;
        if begin { exit } else { entry }
    }

    /// The shares that the begin (else the end) is fixed at on the connector `id`, while the file's numbers are that connector's too: the shares are of the box of its points as they
    /// are written.
    pub(super) fn fixed_on_line(&self, mapper: &Mapper<'_, '_>, id: u32, begin: bool) -> Option<Pt> {
        let node = Node::of(mapper.refs.get(&id)?.clone());
        let glue = glue_rows(mapper, &node, id);
        Given::of(mapper, &node, &glue, (0.0, 0.0)).and_then(|_| self.fixed(begin))
    }
}
