//! The actions that draw bitmaps, with and without a mask.

use std::sync::Arc;

use crate::dib::Refusal;
use crate::model::{BitmapItem, Detail, Drawn, Image};

use super::bitmap::{self, Bitmap};
use super::cursor::Cursor;
use super::player::Player;

/// The box a bitmap goes into, in frame pixels, and the part of it that is drawn, in its pixels.
struct Placed {
    from: [f64; 2],
    to: [f64; 2],
    part: Option<[f64; 4]>,
}

/// Plays an image action; `None` for a broken one.
pub(super) fn draw(p: &mut Player, kind: u16, c: &mut Cursor) -> Option<()> {
    let read = match kind {
        116..=118 => bitmap::read(c, p.cv.budget),
        119..=121 => bitmap::masked(c, p.cv.budget),
        _ => {
            p.skip("a mask painted in a colour");
            return Some(());
        }
    };
    let bitmap = match read {
        Ok(bitmap) => bitmap,
        Err(why) => {
            report(p, why);
            return Some(());
        }
    };
    if let Some(placed) = place(p, kind, &bitmap, c)? {
        keep(p, bitmap, placed);
    }
    Some(())
}

fn report(p: &mut Player, why: Refusal) {
    match why {
        Refusal::TooBig => p.cv.budget.note_cap("bitmap size"),
        Refusal::Undecodable => p.cv.note(Detail::BitmapUndecodable, || "a bitmap that is broken or of a kind that is not read".to_owned()),
    }
}

/// Where the fields after the bitmap put it; `Some(None)` when it draws nothing.
fn place(p: &Player, kind: u16, bitmap: &Bitmap, c: &mut Cursor) -> Option<Option<Placed>> {
    let at = c.point()?;
    let from = p.to_frame().apply(at);
    let whole = [f64::from(bitmap.width), f64::from(bitmap.height)];
    if matches!(kind, 116 | 119) {
        // One pixel of the bitmap is one pixel of the frame.
        return Some(Some(Placed { from, to: [from[0] + whole[0], from[1] + whole[1]], part: None }));
    }
    let size = c.point()?;
    let to = p.to_frame().apply([at[0] + size[0], at[1] + size[1]]);
    let drawn = size[0] > 0.0 && size[1] > 0.0;
    if matches!(kind, 117 | 120) {
        return Some(drawn.then_some(Placed { from, to, part: None }));
    }
    let [x, y] = c.point()?;
    let [width, height] = c.point()?;
    // The second box is cut at the bitmap.
    let (left, top) = (x.max(0.0), y.max(0.0));
    let (right, bottom) = ((x + width).min(whole[0]), (y + height).min(whole[1]));
    let seen = drawn && right > left && bottom > top;
    Some(seen.then_some(Placed { from, to, part: Some([left, top, right - left, bottom - top]) }))
}

fn keep(p: &mut Player, mut bitmap: Bitmap, placed: Placed) {
    // Under the operation that paints in black, the pixels turn black and keep their opacity.
    match p.ink([255, 255, 255, 255]) {
        None => return,
        Some([0, 0, 0, _]) => bitmap.rgba.as_chunks_mut::<4>().0.iter_mut().for_each(|pixel| pixel[..3].fill(0)),
        Some(_) => {}
    }
    let Placed { from, to, part } = placed;
    let image = Image::Rgba { width: bitmap.width, height: bitmap.height, data: Arc::new(bitmap.rgba) };
    let item = BitmapItem { image, src: part, quad: [from, [to[0], from[1]], [from[0], to[1]]] };
    p.emit(Drawn::Bitmap(Box::new(item)), 4);
}
