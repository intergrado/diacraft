//! The boxes of the text dialog that hold a length: each shows it in the unit of its cell and reads a number with no unit in that unit (`docs/commands/shapes.md`).

use diacraft_engine::formatting::{TextLength, TextUnits};
use diacraft_units::Unit;
use serde_json::{Map, Value, json};

use super::numbers::parse_percent;
use super::typed_length::TypedLength;
use crate::panes::measure::{length_text, read_length};
use crate::window::sentence::labelled;

/// The units that the boxes of the lengths show in and are read in.
#[derive(Clone, Copy)]
pub(super) struct Boxes<'a> {
    /// The units that the cells of the shape read last say.
    pub(super) units: &'a TextUnits,
    /// The unit of a length on the paper whose cell says none.
    pub(super) paper: Unit,
}

impl Boxes<'_> {
    /// The unit that the box of `length` shows in.
    fn unit(self, length: TextLength) -> Unit {
        self.units.get(&length).copied().unwrap_or(if length.is_in_points() { Unit::Point } else { self.paper })
    }

    /// The text that the box of `length` shows for `amount`, which is as `text.format` takes it: `4 pt`, `2 mm`. Nothing for shapes that differ.
    pub(super) fn shown(self, length: TextLength, amount: Option<f64>) -> String {
        amount.map(|amount| length_text(amount / per_inch(length), self.unit(length))).unwrap_or_default()
    }

    /// What `text`, typed in the box of `length`, says. `what` names the box in a refusal.
    pub(super) fn read(self, length: TextLength, text: &str, what: &str) -> Result<TypedLength, String> {
        let shown = self.unit(length);
        let (inches, typed) = read_length(text, shown).map_err(|words| labelled(diacraft_i18n::text(what), &words))?;
        Ok(TypedLength { amount: inches * per_inch(length), unit: typed.filter(|unit| *unit != shown) })
    }

    /// Puts into `p` what `text` says in a box that takes a share or a length: a percentage under the key of `share` when it ends with `%`, else the length of `length`. Each comes with
    /// what it was, and a value that stays as it was is left out.
    pub(super) fn put_share_or_length(
        self,
        p: &mut Map<String, Value>,
        text: &str,
        what: &str,
        share: (&str, Option<f64>),
        length: (TextLength, Option<f64>),
    ) -> Result<(), String> {
        if text.trim().ends_with('%') {
            let percent = parse_percent(text, what)?;
            if !share.1.is_some_and(|was| (percent - was).abs() < 1.0e-9) {
                p.insert(share.0.to_owned(), json!(percent));
            }
        } else {
            self.read(length.0, text, what)?.put(p, length.0, length.1);
        }
        Ok(())
    }
}

/// How many of the numbers that `text.format` takes for `length` are an inch.
fn per_inch(length: TextLength) -> f64 {
    if length.is_in_points() { 72.0 } else { 1.0 }
}
