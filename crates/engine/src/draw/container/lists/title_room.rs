//! Where the first phase of a structure begins: where the titles of its lanes end.

use super::super::page::Page;
use super::super::settings::Settings;
use super::{Dir, MAX_LIST_MEMBERS, Screen, Structure, own_role};
use crate::draw::Problem;
use crate::stencil::container::Side;

/// The side of a lane of lanes that lie `dir` on which its title is at the start of the lane: the left of a lane that lies (the right, seen in a mirror) and the top of one that stands.
pub(in crate::draw::container) fn start_side(dir: Dir, mirror: bool) -> Side {
    match dir {
        Dir::Down if mirror => Side::Right,
        Dir::Down => Side::Left,
        Dir::Across => Side::Top,
    }
}

/// Where the box `b` begins along the way the phases of lanes that lie `lanes` run: its left edge beside lanes that lie, its top edge beside lanes that stand.
pub(in crate::draw::container) fn near_edge(b: Screen, lanes: Dir) -> f64 {
    match lanes {
        Dir::Down => b.l,
        Dir::Across => b.t,
    }
}

/// Where the first phase begins, after the lanes' edge, when the titles end `titles` after it and the line of the first phase is `line` after it: where the titles end, but **no nearer to
/// its line than `least`**, and never before the lanes' edge (a file's first phase may begin before it, and keeps that).
pub(in crate::draw::container) fn first_start(titles: f64, line: f64, least: f64) -> f64 {
    titles.min(line - least).max(titles.min(0.0))
}

/// How far after the lanes' edge the phases of `structure` begin: the deepest strip among the lanes whose title is at their start, 0 where no lane has one there. In a structure with a lane
/// of another program's, whose title is drawn by its own cells, the first phase keeps the distance it has, whoever made that phase. The lanes lie `dir`, and `mirror`
/// says that the structure runs from right to left. The reads are charged.
pub(in crate::draw::container) fn title_room(page: &Page<'_>, structure: &Structure, dir: Dir, mirror: bool) -> Result<f64, Problem> {
    let start = start_side(dir, mirror);
    let mut deepest = 0.0_f64;
    for id in page.list_members_of(structure.lanes)?.iter().take(MAX_LIST_MEMBERS) {
        if own_role(page, *id)?.is_none() {
            return kept(page, structure, dir, mirror);
        }
        let settings = Settings::read(page, *id)?;
        if settings.heading == start && settings.band.is_finite() {
            deepest = deepest.max(settings.band);
        }
    }
    Ok(deepest)
}

/// How far after the lanes' edge the phases begin now: where their list begins, which is the box of its phases, so that the first one's place is known when it was sized, moved or deleted. 0 for a
/// structure with no phase, or a box that is none.
fn kept(page: &Page<'_>, structure: &Structure, dir: Dir, mirror: bool) -> Result<f64, Problem> {
    let Some(list) = structure.phases else { return Ok(0.0) };
    if page.list_members_of(list)?.is_empty() {
        return Ok(0.0);
    }
    let (Some(lanes), Some(phases)) = (page.bounds(structure.lanes)?, page.bounds(list)?) else { return Ok(0.0) };
    let seen = |b| if mirror { Screen::of(b).mirrored() } else { Screen::of(b) };
    Ok(near_edge(seen(phases), dir) - near_edge(seen(lanes), dir))
}
