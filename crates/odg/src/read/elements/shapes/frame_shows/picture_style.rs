//! What the graphic style of a picture frame gives the picture: its mirrors and how much of it can be seen through.

use diacraft_doc::Sheet;

use super::{Cx, FrameShows, flips_of_mirrors, put};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::cells::{self, round9};
use crate::read::values::units;

/// The cells of a picture (a frame that shows a `draw:image`) that its style `graphic` gives: `FlipX` and `FlipY` for its mirrors, and `Transparency` for the `draw:image-opacity` of the frame's own automatic style.
pub(super) fn of_picture(
    r: &mut Reader,
    cx: &Cx<'_>,
    sheet: &mut Sheet,
    (shows, graphic): (Option<&FrameShows<'_>>, Option<usize>),
) -> Result<(), OdgError> {
    let (Some(FrameShows::Image(_)), Some(graphic)) = (shows, graphic) else { return Ok(()) };
    let mirrors = cx.set.mirror_of(r, graphic);
    flips_of_mirrors(r, sheet, mirrors)?;
    // The parent, `standard`, the default style and a common style that the frame names give a picture nothing here.
    let own = cx.set.get(graphic).filter(|style| !style.common && !style.default);
    if let Some(percent) = own.and_then(|style| style.image_opacity.as_deref()).and_then(seen_percent) {
        put(r, sheet, "Transparency", cells::plain(round9(1.0 - percent / 100.0)))?;
    }
    Ok(())
}

/// How many whole percent of a picture that `draw:image-opacity` of this text shows, a half rounded up: a percentage, or a number with no sign; nothing is none of it. `None` for 100 percent or more, less than
/// none, and for a text that is no number: the picture is as if it said nothing.
fn seen_percent(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() {
        return Some(0.0);
    }
    let number = units::number_any(text.strip_suffix('%').unwrap_or(text).trim_end())?;
    (0.0..100.0).contains(&number).then(|| (number + 0.5).floor())
}
