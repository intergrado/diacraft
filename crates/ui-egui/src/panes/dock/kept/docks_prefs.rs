//! `[interface.docks]`: how a person has arranged the panes and the Shapes window, as the settings keep it.

use std::collections::BTreeMap;

use diacraft_i18n::tn;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use super::outside_prefs::OutsidePrefs;
use crate::panes::Side;
use crate::window::inner_window::Window;

/// The largest place or size that is read, in points: larger than any screen.
pub(super) const MOST: f64 = 20_000.0;

/// `[interface.docks]`: how a person has arranged the panes and the Shapes window. It is one for the program and in no drawing. What a person never touched has no entry, so that a first start
/// shows what it always did. It is read value by value, because a value that does not read would cost the whole of `[interface]` else.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct DocksPrefs {
    /// `[interface.docks.sizes]`: how thick a person made each dock.
    pub sizes: DockSizes,
    /// `[interface.docks.shapes_sizes]`: how thick a person made the Shapes window at each side.
    pub shapes_sizes: DockSizes,
    /// `[interface.docks.panes.<word>]`: each window by the word its commands take.
    pub panes: BTreeMap<String, PanePrefs>,
    /// How many values did not read, until [`DocksPrefs::bring_into_range`] says it.
    #[serde(skip)]
    pub(super) left_out: usize,
}

/// The thickness at each side, in points; 0 where a person gave none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct DockSizes {
    #[serde(skip_serializing_if = "is_first")]
    pub left: f64,
    #[serde(skip_serializing_if = "is_first")]
    pub right: f64,
    #[serde(skip_serializing_if = "is_first")]
    pub top: f64,
    #[serde(skip_serializing_if = "is_first")]
    pub bottom: f64,
}

/// One pane, or the Shapes window. A key that is not there has its first value: no, 0 or nothing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct PanePrefs {
    /// It is open, docked or floating. The Shapes window always is.
    #[serde(skip_serializing_if = "is_first")]
    pub open: bool,
    /// The side at which it docks or docked last: `left`, `right`, `top` or `bottom`.
    #[serde(skip_serializing_if = "is_first")]
    pub side: String,
    /// The space it is docked in: panes with the same number share one, and the spaces of a side stand in the order of their numbers.
    #[serde(skip_serializing_if = "is_first")]
    pub space: u32,
    /// Its place among the tabs of the space.
    #[serde(skip_serializing_if = "is_first")]
    pub tab: u32,
    /// It is the tab on top.
    #[serde(skip_serializing_if = "is_first")]
    pub front: bool,
    /// The share of the space in the length of the dock, an ordinary one's being 1.
    #[serde(skip_serializing_if = "is_first")]
    pub share: f64,
    /// AutoHide is on.
    #[serde(skip_serializing_if = "is_first")]
    pub auto_hide: bool,
    /// AutoFit is on or off, once a person chose it.
    #[serde(skip_serializing_if = "is_first")]
    pub auto_fit: Option<bool>,
    /// It floats, or floated when it was closed.
    #[serde(skip_serializing_if = "is_first")]
    pub floats: bool,
    /// Where it was put when it floated last, in points of the program's window, which may be too small to show it there.
    #[serde(skip_serializing_if = "is_first")]
    pub x: f64,
    #[serde(skip_serializing_if = "is_first")]
    pub y: f64,
    #[serde(skip_serializing_if = "is_first")]
    pub width: f64,
    /// None for a pane with AutoFit, which is as high as its rows.
    #[serde(skip_serializing_if = "is_first")]
    pub height: f64,
    /// Where it stands or stood last outside the program's window, once it was there.
    #[serde(skip_serializing_if = "is_first")]
    pub outside: Option<OutsidePrefs>,
    /// The Shapes window is minimized to its strip.
    #[serde(skip_serializing_if = "is_first")]
    pub minimized: bool,
}

impl DocksPrefs {
    /// Leaves out a window that the program does not know, a side that is none and a number that is no size, and keeps the rest. → one note that says it, or none when nothing was left out.
    pub(crate) fn bring_into_range(&mut self) -> Vec<String> {
        let known = self.panes.len();
        self.panes.retain(|word, _| Window::from_name(word).is_some_and(|window| window.word() == word));
        let mut left_out = std::mem::take(&mut self.left_out) + known - self.panes.len();
        for sizes in [&mut self.sizes, &mut self.shapes_sizes] {
            for size in [&mut sizes.left, &mut sizes.right, &mut sizes.top, &mut sizes.bottom] {
                left_out += usize::from(!bound(size));
            }
        }
        for pane in self.panes.values_mut() {
            if !pane.side.is_empty() && Side::from_word(&pane.side).is_none() {
                pane.side.clear();
                left_out += 1;
            }
            if pane.outside.is_some_and(|outside| !outside.holds()) {
                pane.outside = None;
                left_out += 1;
            }
            for number in [&mut pane.share, &mut pane.x, &mut pane.y, &mut pane.width, &mut pane.height] {
                left_out += usize::from(!bound(number));
            }
        }
        if left_out == 0 {
            return Vec::new();
        }
        // i18n: A note about the settings, after they are read. {n}: how many values were left out.
        vec![tn!(
            u64::try_from(left_out).unwrap_or(u64::MAX),
            "The arrangement of the panes left out {n} value of the settings: unknown or out of range.",
            "The arrangement of the panes left out {n} values of the settings: unknown or out of range."
        )]
    }
}

impl<'de> Deserialize<'de> for DocksPrefs {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<DocksPrefs, D::Error> {
        Value::deserialize(from).map(DocksPrefs::from)
    }
}

impl From<Value> for DocksPrefs {
    /// Reads what `[interface.docks]` holds. What does not read is left out and counted, and the rest holds.
    fn from(kept: Value) -> DocksPrefs {
        let mut left_out = usize::from(!kept.is_object());
        let sizes = kept.get("sizes").map(|table| read(table, &mut left_out)).unwrap_or_default();
        let shapes_sizes = kept.get("shapes_sizes").map(|table| read(table, &mut left_out)).unwrap_or_default();
        let entries: Map<String, Value> = kept.get("panes").map(|table| read(table, &mut left_out)).unwrap_or_default();
        let panes = entries.into_iter().map(|(word, entry)| (word, read(&entry, &mut left_out))).collect();
        DocksPrefs { sizes, shapes_sizes, panes, left_out }
    }
}

/// Reads `table` key by key. A value that does not read is as if its key were not there, and is counted in `left_out`.
fn read<T: Default + DeserializeOwned>(table: &Value, left_out: &mut usize) -> T {
    let Some(table) = table.as_object() else {
        *left_out += 1;
        return T::default();
    };
    let alone = |key: &str, value: &Value| Value::Object(Map::from_iter([(key.to_owned(), value.clone())]));
    let fit: Map<String, Value> =
        table.iter().filter(|(key, value)| T::deserialize(alone(key, value)).is_ok()).map(|(key, value)| (key.clone(), value.clone())).collect();
    *left_out += table.len() - fit.len();
    T::deserialize(Value::Object(fit)).unwrap_or_default()
}

/// Whether `value` is what a key that is not there reads as.
pub(super) fn is_first<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// Makes a number that is no place and no size 0. → whether it was one.
fn bound(number: &mut f64) -> bool {
    let holds = (0.0..=MOST).contains(&*number);
    if !holds {
        *number = 0.0;
    }
    holds
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/panes/dock/kept/docks_prefs/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/ui-egui/src/panes/dock/kept/docks_prefs/kani_proofs.rs"]
mod kani_proofs;
