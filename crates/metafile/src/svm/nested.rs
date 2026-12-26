//! A metafile inside another: a transparent one (147), and the stand-in of EPS data (143).

use crate::clip;
use crate::limits::MAX_NESTING;

use super::cursor::Cursor;
use super::dispatch::next_action;
use super::gradient::Gradient;
use super::header::Header;
use super::opacity;
use super::player::Player;
use super::shapes::normalized;

/// Plays a nested metafile; `None` for a broken one.
pub(super) fn draw(p: &mut Player, kind: u16, c: &mut Cursor) -> Option<()> {
    if kind == 143 {
        // The data's kind and length stand in a block, the data outside it.
        let (_, mut link) = c.block()?;
        link.u16()?;
        let data = usize::try_from(link.u32()?).ok()?;
        c.take(data)?;
        let (at, size) = (c.point()?, c.point()?);
        return inner(p, c.rest(), at, size, None);
    }
    let length = length_of(p, *c)?;
    let file = c.take(length)?;
    let (at, size) = (c.point()?, c.point()?);
    let gradient = Gradient::read(c)?;
    inner(p, file, at, size, Some(&gradient))
}

/// The bytes of the metafile that starts at `c`, header and actions.
fn length_of(p: &mut Player, c: Cursor) -> Option<usize> {
    let mut rest = c;
    let header = Header::read(&mut rest).ok()?;
    for _ in 0..header.actions {
        if !p.cv.budget.work(1) {
            return None;
        }
        next_action(&mut rest)?;
    }
    c.left().checked_sub(rest.left())
}

/// Draws the metafile `file` with its frame on the point and size, its opacity laid over the same box.
fn inner(p: &mut Player, file: &[u8], at: [f64; 2], size: [f64; 2], gradient: Option<&Gradient>) -> Option<()> {
    let mut rest = Cursor::new(file);
    let header = Header::read(&mut rest).ok()?;
    if p.depth >= MAX_NESTING {
        p.cv.budget.note_cap("nested metafiles");
        return Some(());
    }
    let xf = p.to_frame();
    let [left, top] = xf.apply(at);
    let [right, bottom] = xf.apply([at[0] + size[0], at[1] + size[1]]);
    let Some(boxed @ [left, top, right, bottom]) = normalized([left, top, right, bottom]).filter(|_| size[0] > 0.0 && size[1] > 0.0) else {
        return Some(());
    };
    let Some(cut) = clip::rect_part(boxed).map(clip::single) else { return Some(()) };
    let around = p.clip();
    let bound = clip::capped(p.cv, clip::intersect(&around, &cut)).unwrap_or_else(|_| clip::nothing());
    let first = p.cv.items.len();
    p.inner(&header, [left, top], [right - left, bottom - top], bound).play(header.actions, rest);
    if let Some(gradient) = gradient {
        opacity::lay(p.cv, first, gradient, boxed);
    }
    Some(())
}
