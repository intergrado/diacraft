//! The actions that set, cut and move the clip. A clip that comes out empty lets nothing be drawn.

use std::rc::Rc;

use crate::clip::{self, Clip, ClipSet, RPart};
use crate::geom::{self, Op};
use crate::model::ClipPart;
use crate::nest;
use crate::xf::Xf;

use super::cursor::Cursor;
use super::player::Player;
use super::region::{self, Region};
use super::shapes::normalized;

/// Plays a clip action; `None` for a broken one.
pub(super) fn draw(p: &mut Player, kind: u16, c: &mut Cursor) -> Option<()> {
    match kind {
        128 => {
            let region = region::read(c)?;
            p.state.clip = if c.flag()? { clip_of(p, region) } else { clip::unbounded() };
        }
        129 => {
            let rect = c.rect()?;
            let cut = clip_of(p, Region::Rects(vec![rect]));
            meet(p, &cut);
        }
        130 => {
            let region = region::read(c)?;
            let cut = clip_of(p, region);
            meet(p, &cut);
        }
        131 => {
            let by = c.point()?;
            shift(p, by);
        }
        _ => {}
    }
    Some(())
}

/// The clip a region makes under the map mode of this moment.
fn clip_of(p: &mut Player, region: Region) -> Clip {
    let made = match region {
        Region::Everything => Some(clip::unbounded()),
        Region::Empty => Some(clip::nothing()),
        Region::Rects(rects) => {
            let rects: Vec<[f64; 4]> = rects.into_iter().filter_map(normalized).collect();
            if p.cv.budget.work(rects.len() as u64) { clip::region_of_rects(&rects, &p.to_frame()) } else { None }
        }
        Region::Outline(polygons) => {
            let ops: Vec<Op> = polygons.iter().flat_map(|points| geom::poly(points, true)).collect();
            if p.cv.budget.work(geom::point_count(&ops)) {
                clip::part_of(&geom::transformed(&ops, &p.to_frame()), true).map(clip::single)
            } else {
                None
            }
        }
    };
    made.unwrap_or_else(|| {
        p.cv.budget.note_cap("clip size");
        clip::nothing()
    })
}

/// Cuts the clip to what it shares with `cut`.
pub(super) fn meet(p: &mut Player, cut: &Clip) {
    if !p.cv.budget.work(p.state.clip.points().saturating_add(cut.points())) {
        p.state.clip = clip::nothing();
        return;
    }
    let both = clip::intersect(&p.state.clip, cut);
    p.state.clip = clip::capped(p.cv, both).unwrap_or_else(|_| clip::nothing());
}

/// Moves the clip by a vector in the units of the map mode of this moment.
fn shift(p: &mut Player, by: [f64; 2]) {
    if p.state.clip.is_unbounded() || !p.cv.budget.work(p.state.clip.points()) {
        return;
    }
    let [x, y] = p.to_frame().apply_vector(by);
    let xf = Xf::translate(x, y);
    let parts = p
        .state
        .clip
        .parts
        .iter()
        .map(|of| {
            let path = nest::path(&xf, &of.part.path);
            let rect = of.rect.map(|[l, t, r, b]| [l + x, t + y, r + x, b + y]);
            RPart { part: ClipPart { path, even_odd: of.part.even_odd }, rect }
        })
        .collect();
    p.state.clip = Rc::new(ClipSet { parts });
}
