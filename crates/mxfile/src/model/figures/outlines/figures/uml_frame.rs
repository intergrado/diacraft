//! The outline of a `umlFrame`: the line of a box with a filled tab in its top left corner.

use super::super::Path;
use super::{px_of, through};
use crate::model::figures::lengths::Len;
use crate::style::{Key, Style};

/// What the `width` and the `height` of a `umlFrame`'s tab are when the style says nothing, in px.
pub(in crate::model::figures::outlines) const TAB: (f64, f64) = (60.0, 30.0);

/// How much of a `umlFrame`'s tab its cut corner takes, across and up, in px: the least the tab is.
const CUT: (f64, f64) = (10.0, 15.0);

/// The paths of a `umlFrame` in a frame of `w` by `h`: its tab, `width` by `height` px with the bottom right corner cut, and the line of the rest of the box, with no fill, so that what
/// the frame holds shows. `body_filled` adds the body, filled and with no line: draw.io fills it with `swimlaneFillColor`, and a shape here has one fill. It goes round the tab,
/// since two fills of one shape that lie over each other leave a hole.
///
/// Adapted from draw.io's `UmlFrame.prototype.paintBackground` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn frame(style: &Style, (w, h): &(Len, Len), body_filled: bool) -> Vec<Path> {
    let zero = &Len::ZERO;
    let wide = &Len::px(px_of(style, Key::Width, TAB.0).max(CUT.0)).min(w);
    let high = &Len::px(px_of(style, Key::Height, TAB.1).max(CUT.1)).min(h);
    let (across, up) = (&wide.minus(&Len::px(CUT.0)).max(zero), &high.minus(&Len::px(CUT.1)).max(zero));
    let tab = through(&[(zero, zero), (wide, zero), (wide, up), (across, high), (zero, high), (zero, zero)]);
    let rest = through(&[(wide, zero), (w, zero), (w, h), (zero, h), (zero, high)]);
    let mut paths = Vec::new();
    if body_filled {
        let body = through(&[(wide, zero), (w, zero), (w, h), (zero, h), (zero, high), (across, high), (wide, up), (wide, zero)]);
        paths.push(Path::new(true, false, body));
    }
    paths.extend([Path::new(true, true, tab), Path::new(false, true, rest)]);
    paths
}
