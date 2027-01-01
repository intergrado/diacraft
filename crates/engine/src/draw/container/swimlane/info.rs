//! What a query tells of the swimlanes of a page: each structure with its lanes and phases (`swimlane.info`), and what part of one a shape is.

mod label;

pub(in crate::draw::container) use label::label_of;

use std::collections::HashSet;

use diacraft_doc::Document;

use super::super::lists::{Dir, MAX_LIST_MEMBERS, Role, Screen, direction, is_pool, mirrored_side, right_to_left, role, structure_of};
use super::super::page::{Page, Rect};
use super::super::settings::Settings;
use super::{lane_side, phase_side, side_beside};
use crate::draw::{Problem, page_index};
use crate::stencil::container::Side;

/// One lane of a structure, as a command reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct PartInfo {
    pub id: u32,
    /// A lane's thickness or a phase's width, in paper inches.
    pub size: f64,
    pub heading: Side,
    pub text: String,
    /// The box on the page in paper inches: left, bottom, right, top.
    pub rect: Option<[f64; 4]>,
}

/// A structure, as `swimlane.info` reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureInfo {
    /// Whether the frame is a pool's.
    pub pool: bool,
    pub frame: Option<u32>,
    pub lane_list: u32,
    pub phase_list: Option<u32>,
    pub dir: Dir,
    /// Whether it runs from right to left.
    pub right_to_left: bool,
    /// The length of the lanes, in paper inches.
    pub length: f64,
    /// The structure's margin, in paper inches: the frame's `User.visMargins` as the Margins menu marks it, and 0 for a structure with no frame.
    pub margin: f64,
    /// The frame's box (or the list of lanes', when there is no frame) in paper inches: left, bottom, right, top.
    pub rect: Option<[f64; 4]>,
    pub lanes: Vec<PartInfo>,
    pub phases: Vec<PartInfo>,
    /// The style its frame names: one of the table's ids, or `None` for a frame that names none (a pool, another program's).
    pub style: Option<&'static str>,
}

/// The structures of a page, each once (a query).
pub fn describe(doc: &Document, page: u32) -> Result<Vec<StructureInfo>, Problem> {
    let p = Page::read(doc, page)?;
    let mut out: Vec<StructureInfo> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for id in &p.containers {
        if role(&p, *id)? != Role::Lanes || !seen.insert(*id) {
            continue;
        }
        let Some(dir) = direction(&p, *id)? else { continue };
        let Some(s) = structure_of(&p, *id)? else { continue };
        let backwards = right_to_left(&p, &s, dir)?;
        let side_of = |side: Side| if backwards { mirrored_side(side) } else { side };
        let lanes = p.list_members_of(s.lanes)?;
        let phases = match s.phases {
            Some(list) => p.list_members_of(list)?,
            None => Vec::new(),
        };
        let length = match p.bounds(s.lanes)?.map(Screen::of) {
            Some(b) if p.k > 0.0 => b.cross(dir) / p.k,
            Some(b) => b.cross(dir),
            None => 0.0,
        };
        let whole = match s.frame {
            Some(frame) => p.bounds(frame)?,
            None => p.bounds(s.lanes)?,
        };
        let pool = match s.frame {
            Some(frame) => is_pool(&p, frame)?,
            None => false,
        };
        // The structure's margin, in paper inches: the frame's Settings margin, which reads the reference cell the Margins menu marks.
        let margin = match s.frame {
            Some(frame) => {
                let held = Settings::read(&p, frame)?.margin;
                if p.k > 0.0 { held / p.k } else { held }
            }
            None => 0.0,
        };
        let style = match s.frame {
            Some(frame) if !pool => super::super::swimlane_style::style_of(&p, frame)?.map(|st| st.id),
            _ => None,
        };
        out.push(StructureInfo {
            pool,
            frame: s.frame,
            lane_list: s.lanes,
            phase_list: s.phases,
            dir,
            right_to_left: backwards,
            length,
            margin,
            rect: whole.map(|r| inches(&p, r)),
            lanes: info_of(&p, &lanes, dir, side_of(lane_side(dir)))?,
            phases: info_of(&p, &phases, dir.turned(), side_of(phase_side(dir)))?,
            style,
        });
    }
    Ok(out)
}

/// The structure that each of the shapes `ids` is a part of, as (the shape, the role word, the lane list) for the shapes that are parts: what the window asks, to know what is selected.
pub fn roles_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, &'static str, u32)>, Problem> {
    let p = Page::read(doc, page)?;
    let mut out = Vec::new();
    for id in ids {
        let word = match role(&p, *id)? {
            Role::Frame => "frame",
            Role::Lanes => "lanes",
            Role::Phases => "phases",
            Role::Lane => "lane",
            Role::Phase => "phase",
            Role::Other => continue,
        };
        if let Some(s) = structure_of(&p, *id)? {
            out.push((*id, word, s.lanes));
        }
    }
    Ok(out)
}

/// The lanes and the phases among the shapes `ids`: what a size given to one of them lays out again. A page that holds no container is not read.
pub(crate) fn bands_among(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    if !page_index::ask(|index| index.may_hold_containers(doc, page)) {
        return Ok(Vec::new());
    }
    Ok(roles_of(doc, page, ids)?.into_iter().filter(|(_, word, _)| matches!(*word, "lane" | "phase")).map(|(id, ..)| id).collect())
}

/// What `swimlane.info` tells of each of the lanes or phases `ids`, which lie along `along`; `fresh` is the side of the label of one another program drew (its own cells draw it).
fn info_of(p: &Page<'_>, ids: &[u32], along: Dir, fresh: Side) -> Result<Vec<PartInfo>, Problem> {
    let mut out = Vec::with_capacity(ids.len().min(MAX_LIST_MEMBERS));
    for id in ids.iter().take(MAX_LIST_MEMBERS) {
        let bounds = p.bounds(*id)?;
        let size = bounds.map_or(0.0, |r| Screen::of(r).main(along));
        let text = label_of(p, *id)?;
        out.push(PartInfo {
            id: *id,
            size: if p.k > 0.0 { size / p.k } else { size },
            heading: side_beside(p, *id, fresh)?,
            text,
            rect: bounds.map(|r| inches(p, r)),
        });
    }
    Ok(out)
}

/// A box in paper inches: left, bottom, right, top.
fn inches(p: &Page<'_>, r: Rect) -> [f64; 4] {
    let k = if p.k > 0.0 { p.k } else { 1.0 };
    [r.x0 / k, r.y0 / k, r.x1 / k, r.y1 / k]
}
