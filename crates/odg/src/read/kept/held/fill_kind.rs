//! **Which kind of fill a held value is of**: each property of a fill is that of the nearest style that says it. The reader, the writer and a copy ask here, so that none of them takes a fill another way.

use diacraft_doc::{Held, Sheet};

use super::Value;

/// The kind of a fill whose own style says `own` of `draw:fill`: that, else the one that the styles above say (`above`).
pub(crate) fn fill_kind<'a>(own: Option<&'a str>, above: impl FnOnce() -> Option<&'a str>) -> Option<&'a str> {
    own.or_else(above)
}

/// The value that a fill of the kind `kind` is held as: a hatch says the colour of its ground too.
pub(crate) fn value_of_fill(kind: Option<&str>) -> Value {
    if kind == Some("hatch") { Value::HatchFill } else { Value::FillStyle }
}

/// The kind of the held fill `held` beside the cells `sheet`. A value that says no `draw:fill` of its own has the kind that the styles above say: the reader stamps it as the value of that kind, so the stamp says whether
/// they fill with a hatch.
pub(crate) fn kind_of_held<'a>(held: &'a Held, sheet: &Sheet) -> Option<&'a str> {
    fill_kind(held.attrs.get("draw:fill"), || (held.stamp == Value::HatchFill.stamp(sheet)).then_some("hatch"))
}

/// The value that the held fill `held` is, beside the cells `sheet` ([`kind_of_held`]).
pub(crate) fn value_of_held_fill(held: &Held, sheet: &Sheet) -> Value {
    value_of_fill(kind_of_held(held, sheet))
}
