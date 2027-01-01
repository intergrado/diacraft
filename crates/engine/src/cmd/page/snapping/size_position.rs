//! What the Size & Position window sends a line guide through `guide.move`: its pin, its angle or its orientation (`docs/commands/page.md`, "Guides").

use diacraft_doc::Document;
use diacraft_units::Unit;
use serde_json::{Value, json};

use super::given;
use crate::Session;
use crate::cmd::params::{known_keys, optional_number, target_page, unit_given, units_per_inch};
use crate::cmd::{required_text, required_u32};
use crate::draw::{self, Length};
use crate::error::{Result, bad};
use crate::snap::guides::{GuideTurn, is_slanted, move_guide_pin, turn_guide};
use crate::undo_label;

const ID: &str = "guide.move";

/// Puts a line guide's pin (`pin`) → `{page, id, moved, locked?, says?}`, or turns it (`orientation` or `angle`) → `{page, id, turned}`.
pub(super) fn pin_or_turn(s: &mut Session, p: &Value) -> Result<Value> {
    let one = ["pin", "orientation", "angle"].iter().filter(|key| given(p, key)).count() == 1;
    if !one || ["ids", "at", "x", "y", "dx", "dy"].iter().any(|key| given(p, key)) {
        return Err(bad(ID, "give one of `pin`, `orientation` and `angle` with `id`, and none of `ids`, `at`, `x`, `y`, `dx` and `dy`"));
    }
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    if given(p, "pin") { move_pin(s, p, page, id) } else { turn(s, p, page, id) }
}

/// The pin typed: an axis left out stays, and a locked axis is not written and is told as `shape.place` tells it.
fn move_pin(s: &mut Session, p: &Value, page: u32, id: u32) -> Result<Value> {
    let Some(pin @ Value::Object(map)) = p.get("pin") else { return Err(bad(ID, "`pin` must be an object {x, y}")) };
    known_keys(map, &["x", "y"], "`pin`", "it takes x and y", ID)?;
    let wanted = (optional_number(pin, "x", ID)?, optional_number(pin, "y", ID)?);
    if wanted == (None, None) {
        return Err(bad(ID, "`pin` needs `x`, `y` or both"));
    }
    let units = units_given(p)?;
    s.edit_if(undo_label::SIZE_POSITION, |doc| {
        let done = move_guide_pin(doc, page, id, wanted).map_err(|problem| problem.into_engine(ID))?;
        crate::cmd::protect::held_whole(ID, done.moved, &done.locked)?;
        let mut out = json!({ "page": page, "id": id, "moved": done.moved });
        crate::cmd::shape::note_move_locks(&done.locked, &mut out);
        crate::cmd::protect::note_guarded(&done.guarded, &mut out);
        let named = give_units(doc, page, id, wanted, units)?;
        Ok((out, done.moved || named))
    })
}

/// The units that X and Y were typed in, `unit`: an object with either of them.
pub(super) fn units_given(p: &Value) -> Result<(Option<Unit>, Option<Unit>)> {
    match p.get("unit") {
        None | Some(Value::Null) => Ok((None, None)),
        Some(Value::Object(map)) => {
            known_keys(map, &["x", "y"], "`unit`", "it takes x and y", ID)?;
            Ok((unit_given(map.get("x"), ID)?, unit_given(map.get("y"), ID)?))
        }
        Some(_) => Err(bad(ID, "`unit` must be an object {x, y}, each the code of a unit of length")),
    }
}

/// Gives the place `at` of the guide `id`, in paper inches, the units it was typed in. → whether either shows in another unit now.
pub(super) fn give_units(
    doc: &mut Document,
    page: u32,
    id: u32,
    at: (Option<f64>, Option<f64>),
    units: (Option<Unit>, Option<Unit>),
) -> Result<bool> {
    let k = units_per_inch(doc, page);
    let mut named = false;
    for (length, place, unit) in [(Length::X, at.0, units.0), (Length::Y, at.1, units.1)] {
        if let (Some(place), Some(unit)) = (place, unit) {
            named |= draw::give_unit(doc, page, &[id], &[(length, place * k)], unit).map_err(|problem| problem.into_engine(ID))?;
        }
    }
    Ok(named)
}

/// The orientation chosen, or the angle typed, in degrees.
fn turn(s: &mut Session, p: &Value, page: u32, id: u32) -> Result<Value> {
    let to = match optional_number(p, "angle", ID)? {
        Some(degrees) => GuideTurn::To(degrees.to_radians()),
        None => match required_text(p, "orientation", ID)? {
            "horizontal" => GuideTurn::Horizontal,
            "vertical" => GuideTurn::Vertical,
            "rotated" => GuideTurn::Rotated,
            _ => return Err(bad(ID, "`orientation` must be `horizontal`, `vertical` or `rotated`")),
        },
    };
    let turned = move |doc: &mut Document| turn_guide(doc, page, id, to).map_err(|problem| problem.into_engine(ID));
    let answer = |turned: bool| json!({ "page": page, "id": id, "turned": turned });
    // Rotated, chosen while the list shows Horizontal or Vertical, changes nothing and is a step all the same. A guide that is rotated already makes none.
    if to == GuideTurn::Rotated && !is_slanted(s.document_or(ID)?, page, id).map_err(|problem| problem.into_engine(ID))? {
        s.edit_always(undo_label::SIZE_POSITION, |doc| turned(doc).map(answer))
    } else {
        s.edit_if(undo_label::SIZE_POSITION, |doc| turned(doc).map(|done| (answer(done), done)))
    }
}
