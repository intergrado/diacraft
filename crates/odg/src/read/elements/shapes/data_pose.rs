//! What DiaCraft's data on the style of an element says of the turn and the flips that its markup does not say.

use diacraft_container::xml::El;

use crate::error::OdgError;
use crate::ext::names::Gone;
use crate::read::Reader;
use crate::read::elements::connectors::{Placed, quarter_turns};
use crate::read::elements::shapes::{Affine, Cx, FrameShows, Kindof, Transform, frame_shows, read_transform};
use crate::read::styling::styles::Family;
use crate::read::values::names::{Attrs, Names, Ns};
use crate::write::elements::own::NO_TURN;

/// The turn and the flips DiaCraft's data says, as the page shows them: each `None` where it says nothing of it, and 0 or `false` where it says the cell is gone.
struct Said {
    flips: [Option<bool>; 2],
    angle: Option<f64>,
}

/// **The flips DiaCraft's data on the own style of an element says**, `FlipX` and `FlipY`, each `None` where it says nothing of it and `Some(false)` where it says the cell is gone.
/// `None` for a style that says nothing of either.
pub(super) fn flips_said<'t>(r: &mut Reader, cx: &Cx<'_>, attrs: &Attrs<'t>) -> Result<Option<[Option<bool>; 2]>, OdgError> {
    Ok(pose_said(r, cx, attrs, false)?.map(|said| said.flips))
}

/// **How the standard glue points of an element that says no flips or no turn of its own are named** (the bullet on flips, item 6, and its bullet on objects written again,
/// item 7; [`Placed`]): a caption, a 3-D scene or a frame that shows no picture, whose own style carries flips in DiaCraft's data that are not what its `draw:transform` says, or, for a caption or a
/// scene that stands upright, a turn. `None` for any other element, whose points are named by its markup. The walk has entered `el`.
pub(super) fn placed_by_data<'t>(
    r: &mut Reader,
    cx: &Cx<'_>,
    names: &mut Names<'t>,
    el: &'t El,
    kind: Kindof,
    attrs: &Attrs<'t>,
    terms: &mut usize,
) -> Result<Option<Placed>, OdgError> {
    let frame = match kind {
        Kindof::Object("caption" | "scene_3d") => false,
        Kindof::Frame => true,
        _ => return Ok(None),
    };
    let Some(Said { flips: [x, y], angle }) = pose_said(r, cx, attrs, !frame)? else { return Ok(None) };
    if frame && matches!(frame_shows(r, names, cx, el), FrameShows::Image(_)) {
        return Ok(None);
    }
    let mut read = 0usize;
    let map = attrs.peek(Ns::Draw, "transform").and_then(|text| read_transform(text, &mut read)).map(|t| t.map);
    *terms += read;
    let mirrored = map.is_some_and(|map| map.a * map.d - map.b * map.c < 0.0);
    // The frame of a text box says its turn, and so may a caption another program wrote: its points turn with it.
    let quarters = angle.filter(|_| !map.is_some_and(says_a_turn)).map_or(0, quarter_turns);
    let placed = Placed { beside: frame && mirrored, across: (x.unwrap_or(false), y.unwrap_or(mirrored) != mirrored), quarters };
    Ok((!placed.is_by_the_markup()).then_some(placed))
}

/// What DiaCraft's data on the own style of an element says of its flips and, with `turn`, of its turn. `None` for a style that says nothing of them.
fn pose_said<'t>(r: &mut Reader, cx: &Cx<'_>, attrs: &Attrs<'t>, turn: bool) -> Result<Option<Said>, OdgError> {
    let Some(style) = attrs.peek(Ns::Draw, "style-name").and_then(|name| cx.set.find(r, Family::Graphic, name, cx.file)) else { return Ok(None) };
    let Some(data) = cx.set.get(style).filter(|s| !s.common).map(|s| &s.dia.tier2) else { return Ok(None) };
    let pairs = crate::ext::payload::pose_lists(r, data, turn)?;
    if pairs.is_empty() {
        return Ok(None);
    }
    let said = crate::ext::payload::decode(r, &pairs)?;
    let number = |name: &str| {
        let cell = said.cells.get(name).and_then(|c| c.value.as_ref()?.number());
        cell.or_else(|| said.gone.iter().any(|g| matches!(g, Gone::Cell(gone) if gone == name)).then_some(0.0))
    };
    let flips = ["FlipX", "FlipY"].map(|name| number(name).map(|v| v == 1.0));
    let angle = if turn { number("Angle") } else { None };
    Ok((angle.is_some() || flips.iter().any(Option::is_some)).then_some(Said { flips, angle }))
}

/// Whether DiaCraft's data is what says the turn of a shape: of a callout or a 3-D scene whose element, by its `draw:transform`, stands upright.
pub(super) fn turn_rides_in_data(kind: Kindof, transform: Option<&Transform>) -> bool {
    matches!(kind, Kindof::Object("caption" | "scene_3d")) && !transform.is_some_and(|t| says_a_turn(t.map))
}

/// Whether the map of a `draw:transform` turns the frame, by the angle the reader gives it: such an element says its turn itself.
pub(crate) fn says_a_turn(map: Affine) -> bool {
    (-map.b).atan2(map.a).abs() > NO_TURN
}
