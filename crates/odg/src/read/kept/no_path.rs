//! **The record that a connector's element holds no path**, beside the route the caller made for it when the file was opened. The reader gives such a connector the straight line
//! between its ends, by which a writer of a new file knows it and writes no path. A route that takes the place of that line has the record instead: a held value of the shape with the stamp of the rows, as
//! the path of another connector has, and with the ends that were glued. While the stamp matches and the ends and their glue are as they were, a writer says no path, and the file that is written opens
//! with the same route.

use diacraft_doc::{Held, Passthrough, RawAttrs, Shape};

use super::held::Value;

/// The name of the record, one of the model's own data that no writer puts on an element.
const NO_PATH: &str = "diacraft:no-path";

/// What the record says of the ends that were glued, the begin first.
const GLUED: [(&str, [bool; 2]); 4] = [("neither", [false, false]), ("begin", [true, false]), ("end", [false, true]), ("both", [true, true])];

/// Has `shape`, a connector whose element holds no path and that has a route now, say so beside its rows as they are, and which of its ends are `glued`, the begin first. A `draw:line-skew` that the
/// element says stands beside the route from here on.
pub fn hold_no_path(shape: &mut Shape, glued: [bool; 2]) {
    let stamp = Value::Route.stamp(&shape.sheet);
    let held = &mut shape.ext.make_mut().odf.held;
    for skew in held.iter_mut().filter(|held| held.group == Value::Route.group() && held.attrs.get("draw:line-skew").is_some()) {
        skew.stamp = stamp;
    }
    let said = GLUED.iter().find(|(_, ends)| *ends == glued).map_or("neither", |(said, _)| *said);
    held.push(Held { group: Value::Route.group(), stamp, attrs: RawAttrs::from_pairs([(NO_PATH, said)]), kept: Passthrough::new() });
}

/// Whether `shape` is a connector whose element held no path and has the route still that it was opened with ([`hold_no_path`]).
pub fn has_no_path(shape: &Shape) -> bool {
    let Some(ext) = shape.ext.get() else { return false };
    let record = ext.odf.held.iter().find(|held| says_no_path(held));
    record.is_some_and(|record| record.stamp == Value::Route.stamp(&shape.sheet))
}

/// Whether the held value `held` is the record of [`hold_no_path`].
pub fn says_no_path(held: &Held) -> bool {
    held.group == Value::Route.group() && held.attrs.get(NO_PATH).is_some()
}

/// The ends that were glued when the record `held` was made, the begin first; `None` for any other held value.
pub(crate) fn glued_at_the_open(held: &Held) -> Option<[bool; 2]> {
    let said = held.attrs.get(NO_PATH).filter(|_| says_no_path(held))?;
    GLUED.iter().find(|(word, _)| *word == said).map(|(_, ends)| *ends)
}
