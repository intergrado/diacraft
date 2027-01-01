//! What the reader takes from inside the four objects an element may hold, kept beside the typed fields: `roundness`, `strokeOptions`,
//! `arc` and `crop`, and from `autoResize`.

use super::crop_rect::{self, CropRect};
use super::last_keys::LastKeys;
use crate::ImportError;
use std::f64::consts::TAU;

/// How far short of a whole turn a sweep written with few decimals may fall and still be one.
const WHOLE_TURN_SLACK: f64 = 1e-6;

/// What the four objects say, each at its default until its key is read.
#[derive(Default)]
pub(super) struct Inner {
    pub corner: Corner,
    pub constant_width: bool,
    pub arc: EllipseArc,
    pub crop: Option<CropRect>,
    /// `autoResize` is `false`: the text keeps a width of its own.
    pub fixed_width: bool,
}

/// What a `roundness` object says: its `type` and, for the adaptive type, its `value`.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Corner {
    pub kind: Option<f64>,
    pub value: Option<f64>,
}

/// What an ellipse's `arc` says.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) enum EllipseArc {
    /// No arc, or one that goes a whole turn or more.
    #[default]
    Whole,
    /// The wedge between the centre and an arc: where the arc starts and how far it goes, in radians.
    Wedge { start: f64, sweep: f64 },
    /// An `arc` that does not say both, or goes nowhere.
    Unreadable,
}

impl Inner {
    /// Takes in what `value`, the value of `key`, says, and answers whether a key inside it is written twice. Of a key written twice the last counts.
    pub fn read(&mut self, key: &str, value: &[u8]) -> Result<bool, ImportError> {
        Ok(match key {
            "roundness" => {
                let last = inside(&["type", "value"], value)?;
                self.corner = corner(&last, value);
                last.repeated
            }
            "strokeOptions" => {
                let last = inside(&["variability"], value)?;
                self.constant_width = constant_width(&last, value);
                last.repeated
            }
            "arc" => {
                let last = inside(&["start", "sweep"], value)?;
                self.arc = ellipse_arc(&last, value);
                last.repeated
            }
            "crop" => {
                let last = inside(crop_rect::KEYS, value)?;
                self.crop = CropRect::of(&last, value);
                last.repeated
            }
            "autoResize" => {
                self.fixed_width = value == b"false";
                false
            }
            _ => false,
        })
    }
}

/// The last values of `keys` in `value` when it is an object, and none when it is anything else.
fn inside(keys: &'static [&'static str], value: &[u8]) -> Result<LastKeys, ImportError> {
    if value.first() == Some(&b'{') { LastKeys::of(keys, value) } else { Ok(LastKeys::new(keys)) }
}

/// The number that `key` last says in `raw`, when it says one.
pub(super) fn number(last: &LastKeys, raw: &[u8], key: &str) -> Option<f64> {
    last.value(raw, key).and_then(|v| serde_json::from_slice::<f64>(v).ok())
}

/// The fields of a `roundness` object; anything else names neither.
fn corner(last: &LastKeys, raw: &[u8]) -> Corner {
    Corner { kind: number(last, raw, "type"), value: number(last, raw, "value") }
}

/// Whether a freehand stroke's `strokeOptions` asks for one width all along (`variability` `constant`).
fn constant_width(last: &LastKeys, raw: &[u8]) -> bool {
    // The longest spelling of the word, every letter escaped, is 50 bytes: a longer value is another word.
    last.value(raw, "variability").filter(|v| v.len() <= 50).is_some_and(|v| serde_json::from_slice::<String>(v).is_ok_and(|s| s == "constant"))
}

fn ellipse_arc(last: &LastKeys, raw: &[u8]) -> EllipseArc {
    if raw == b"null" {
        return EllipseArc::Whole;
    }
    let finite = |key| number(last, raw, key).filter(|n| n.is_finite());
    match (finite("start"), finite("sweep")) {
        (Some(_), Some(sweep)) if sweep >= TAU - WHOLE_TURN_SLACK => EllipseArc::Whole,
        (Some(start), Some(sweep)) if sweep > 0. => EllipseArc::Wedge { start: start % TAU, sweep },
        _ => EllipseArc::Unreadable,
    }
}
