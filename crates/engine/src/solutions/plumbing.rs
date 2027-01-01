//! **Drain, waste and vent parts**: what the program knows of a pipe and its fittings
//! beyond their drawing and data. A shape is a part by the word its `User.DiaCraftPart` row holds, whatever its master.

use std::f64::consts::FRAC_PI_4;

use diacraft_doc::Document;

use crate::draw::actions::Handler;
use crate::draw::{Problem, Turn, turn_shapes};

/// The id of the stencil of the parts.
pub(crate) const STENCIL: &str = "dwv-fittings";

/// The word of a pipe and that of a fitting.
pub(crate) const PIPE_PART: &str = "dwv-pipe";
pub(crate) const FITTING_PART: &str = "dwv-fitting";

/// Turn 45°.
pub(crate) const TURN: Handler = Handler { key: "dwv_turn", word: "turn", run: turn };

/// Turns the fitting by 45 degrees about its pin, counterclockwise. One whose turn is locked is refused in words.
fn turn(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    turn_shapes(doc, page, &[id], Turn::By(FRAC_PI_4), None).map(|_| ())
}
