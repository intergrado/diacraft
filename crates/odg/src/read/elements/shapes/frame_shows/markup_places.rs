//! What DiaCraft's data says of a group member's place, size and turn, held against what the markup says: the markup's place stands, and a size or a turn that is the markup's, or that the markup does not say, stays the data's.

use std::sync::Arc;

use diacraft_doc::{FormulaSlot, Sheet, Value};

use super::inherited_frame::InheritedFrame;
use super::shape_state::ShapeRead;
use super::{FrameShows, PLACES, cost, number_of};
use crate::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::data_pose::turn_rides_in_data;
use crate::read::elements::shapes::turned::MastersTurn;
use crate::read::elements::shapes::{Built, Kindof};
use crate::read::values::cells;

/// The turn and the flips of a shape, in the order in which they are told of.
const TURNS: [&str; 3] = ["Angle", "FlipX", "FlipY"];

/// **Which of the turn and the flips of a shape its markup says**, DiaCraft's data being what says the others: none for a callout or a 3-D scene that stands upright (the bullet on
/// objects written again, items 5 and 6), the turn alone for one that does not and for a line or a connector (its markup says its ends) or a frame that shows no picture, and all three for any other.
/// Asked while the sheet is what the markup gave.
pub(super) fn said_by_the_markup(state: &ShapeRead<'_, '_, '_, '_>) -> &'static [&'static str] {
    if turn_rides_in_data(state.kind, state.work.transform.as_ref()) {
        &[]
    } else if flips_ride_in_data(state.kind, state.shows) || state.sheet.cells.has_end("BeginX") {
        &["Angle"]
    } else {
        &["Angle", "FlipX", "FlipY"]
    }
}

/// **A member's place is what the markup gives**: DiaCraft's data carries the formula of a member's pin (the frame its master gives it) with the value the model had, which is in
/// the group's frame, and the group round the member measures what the markup gave on the page from its own corner ([`group_frame`]). So a carried cell of the place takes the value the markup
/// gave it, and is measured with the rest: its formula and everything else it holds stay DiaCraft's. **A member's `Width` and `Height` with a formula take the markup's value too** (the members'
/// bullet), while the value the data holds is the markup's at the read's precision (0.0008 inch on paper or a billionth of the side, whichever is more); otherwise the markup's value stands without the
/// formula (another program moved or resized the member, or a save into the file changed its group), and the names of such cells are returned. A shape of the page's top level (`member` false) keeps
/// what is carried. `said` is what the markup says of the turn and the flips ([`said_by_the_markup`]), and `frame` what the shape has from its master's.
///
/// Beside those names: whether the data holds a turn that is the markup's, and for the turn and each flip that the master's formula gives, that number and whether the markup's stands in place of the data's ([`keep_own_turns`]).
pub(super) fn keep_markup_places(
    (member, said, frame): (bool, &[&str], Option<&InheritedFrame>),
    markup: &Sheet,
    tier2: &mut crate::ext::payload::Tier2,
) -> (Vec<&'static str>, bool, [Option<MastersTurn>; 3]) {
    let mut dropped = Vec::new();
    let held_turn = tier2.cells.get("Angle").and_then(|c| c.value.clone());
    let is_angle_held = tier2.cells.contains_key("Angle");
    if !member {
        return (dropped, is_angle_held, [None; 3]);
    }
    let replaced = keep_markup_turns(markup, tier2, said);
    let is_angle_standing = tier2.cells.get("Angle").is_some_and(|c| c.value == held_turn);
    let mut masters = [None; 3];
    for ((master, name), is_replaced) in masters.iter_mut().zip(TURNS).zip(replaced) {
        *master = frame.and_then(|frame| frame.masters_value(name)).map(|value| MastersTurn { value, is_markups: is_replaced });
    }
    let carried = &mut tier2.cells;
    for name in PLACES {
        let Some(value) = markup.cells.get(name).and_then(|c| c.value.clone()) else { continue };
        if let Some(cell) = carried.get_mut(name) {
            cell.value = Some(value);
        }
    }
    // A line's size is its ends'.
    if markup.cells.has_end("BeginX") {
        return (dropped, is_angle_standing, masters);
    }
    let largest = ["Width", "Height"].iter().filter_map(|name| number_of(markup, name)).fold(0.0, |m: f64, v| m.max(v.abs()));
    for name in ["Width", "Height"] {
        let (Some(now), Some(cell)) = (markup.cells.get(name).and_then(|c| c.value.clone()), carried.get_mut(name)) else { continue };
        if matches!(cell.formula, diacraft_doc::FormulaSlot::Absent) {
            continue;
        }
        let (Some(was), Some(is)) = (cell.value.as_ref().and_then(diacraft_doc::Value::number), now.number()) else { continue };
        // The markup says the length of a side that is below 0, which stays the model's own number.
        if (was.abs() - is).abs() <= crate::write::elements::groups::read_tolerance(largest, false) {
            if was >= 0.0 {
                cell.value = Some(now);
            }
        } else {
            carried.remove(name);
            dropped.push(name);
        }
    }
    (dropped, is_angle_standing, masters)
}

/// **A turn or a flip that the markup gave anew is the member's own** where the master's formula gives another: the formula goes, or the next reckoning would put the master's number back. Where the two
/// agree it stays. Asked once the group round the member has measured it in its own frame.
pub(super) fn keep_own_turns(members: &mut [Built]) {
    for member in members {
        for (name, masters) in TURNS.into_iter().zip(member.carried.masters_turns) {
            let Some(MastersTurn { value: masters, is_markups: true }) = masters else { continue };
            if let Some(cell) = Arc::make_mut(&mut member.shape.sheet).cells.get_mut(name)
                && cell.formula == FormulaSlot::Inherit
                && cell.value.as_ref().and_then(Value::number).is_some_and(|held| !is_same_turn(name, held, masters))
            {
                cell.formula = FormulaSlot::Absent;
                cell.error = None;
            }
        }
    }
}

/// Whether two numbers of the cell `name`, a turn or a flip, say the same: a turn a whole turn apart or within what LibreOffice's grid rounds it to ([`crate::ext::tier3::TURN_TOLERANCE`]) does.
fn is_same_turn(name: &str, one: f64, other: f64) -> bool {
    if name == "Angle" {
        crate::write::elements::own::wrap_turn(one - other).abs() <= crate::ext::tier3::TURN_TOLERANCE
    } else {
        (one == 1.0) == (other == 1.0)
    }
}

/// Notes the size formulas of a member that [`keep_markup_places`] left out among the stale items of the shape, and says it (`diacraft_stale`).
pub(super) fn stale_sizes(r: &mut Reader, dropped: Vec<&'static str>, stale: &mut Vec<crate::ext::fingerprint::Key>) -> Result<(), OdgError> {
    if dropped.is_empty() {
        return Ok(());
    }
    r.warn_counted("diacraft_stale", dropped.len() as u64, || {
        "a group member's size changed in the drawing; its formula for that size was left out".to_owned()
    });
    for name in dropped {
        r.take_model_bytes(cost::slot(size_of::<crate::ext::fingerprint::Key>()) + cost::held(name.len()))?;
        stale.push(crate::ext::fingerprint::Key::Cell(name.to_owned()));
    }
    Ok(())
}

/// **A member's carried turn or flip that the markup says otherwise takes the markup's**: DiaCraft's data carries them as the page showed them, and a save that turns the group of the file
/// writes the members turned and leaves their data, as another program that turns a member does. A turn that is the markup's ([`is_same_turn`]) stays as it is; the formula stays here either way
/// ([`keep_own_turns`] says later whether it may). **Data that says the markup's turn another way stands whole** ([`says_the_markups_pose`]), and so does what it says of a turn or a flip that is not
/// among `said`, the ones the markup says. Which of [`TURNS`] took the markup's number is given back.
fn keep_markup_turns(markup: &Sheet, tier2: &mut crate::ext::payload::Tier2, said: &[&str]) -> [bool; 3] {
    let mut replaced = [false; 3];
    if says_the_markups_pose(markup, tier2) {
        return replaced;
    }
    let carried = &mut tier2.cells;
    for &name in said {
        let Some(cell) = carried.get_mut(name) else { continue };
        let Some(held) = cell.value.as_ref().and_then(Value::number) else { continue };
        let now = number_of(markup, name).unwrap_or(0.0);
        if !is_same_turn(name, held, now) {
            cell.value = Some(cells::number(now));
            for (is_replaced, turn) in replaced.iter_mut().zip(TURNS) {
                *is_replaced |= turn == name;
            }
        }
    }
    replaced
}

/// Whether the turn and flips DiaCraft's data gives a shape (a cell it carries, 0 for one it says is gone, else the markup's) are the same pose as the markup's: the flips as they are and the
/// same angle, or **both flips the other way and a half turn more**, as the markup of a picture says a `FlipY` (`style:mirror="horizontal"` and the frame turned half a turn).
fn says_the_markups_pose(markup: &Sheet, tier2: &crate::ext::payload::Tier2) -> bool {
    let marked = |name: &str| number_of(markup, name).unwrap_or(0.0);
    let said = |name: &str| {
        if tier2.gone.iter().any(|g| matches!(g, crate::ext::names::Gone::Cell(cell) if cell == name)) {
            return 0.0;
        }
        tier2.cells.get(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| marked(name))
    };
    let toggled = |name: &str| (said(name) == 1.0) != (marked(name) == 1.0);
    let (x, y) = (toggled("FlipX"), toggled("FlipY"));
    let half = if x && y { std::f64::consts::PI } else { 0.0 };
    x == y && crate::write::elements::own::wrap_turn(said("Angle") - marked("Angle") - half).abs() <= crate::ext::tier3::TURN_TOLERANCE
}

/// Whether a shape element says no flips in its markup, so that DiaCraft's data is what says them: a caption, a 3-D scene and a frame that shows no picture (the bullet on
/// flips, item 6).
pub(super) fn flips_ride_in_data(kind: Kindof, shows: Option<FrameShows<'_>>) -> bool {
    matches!(kind, Kindof::Object("caption" | "scene_3d")) || (kind == Kindof::Frame && !matches!(shows, Some(FrameShows::Image(_))))
}
