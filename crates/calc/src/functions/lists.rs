//! A text cut into a list: `INDEX` and `LOOKUP`.
//!
//! **A fraction joined to a list.** A fraction that becomes a text has the decimal mark of the drawing's language, and a list may be cut at that very mark (`INDEX(1,0.5&","&1.5,",")`). So a
//! list is cut in the universal spelling (`reading/spelling.rs`), in which its fractions have the point. The item `INDEX` gives is the shown text of that place.

use std::ops::Range;
use std::sync::Arc;

use crate::eval::calls::convert::{bad_argument, signed_int};
use crate::eval::calls::registry::{FnDef, Slots, Spelling, eager, eager_seeing};
use crate::eval::reading::spelling::{differ_by_the_mark, with_points};
use crate::eval::values::value::Value;
use crate::eval::{Evaluator, Site};
use crate::functions::picture;
use crate::functions::text::{arg_str, charge, read_str, text_value};

pub(crate) static DEFS: &[FnDef] =
    &[eager_seeing("INDEX", 2, 4, index).spelled(Spelling::Caller), eager("LOOKUP", 2, 3, lookup).spelled(Spelling::Universal)];

fn delimiter(ev: &mut Evaluator<'_, '_>, slots: Slots<'_>, i: usize) -> Result<Arc<str>, Value> {
    match slots.get(i).and_then(Option::as_ref) {
        None => Ok(Arc::from(";")),
        Some(v) => read_str(ev, v),
    }
}

/// The list a call cuts, where that is not the shown one: the list in the universal spelling, for a delimiter that holds the decimal mark of the drawing's language. Its places are those of
/// `shown`, since the two marks are one byte each; a list whose two spellings differ in length is cut as it is shown.
fn list_to_cut(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, shown: &Arc<str>, delim: &str) -> Result<Arc<str>, Value> {
    let Some(mark) = ev.decimal_comma().filter(|mark| delim.contains(*mark) && shown.contains(*mark)) else { return Ok(Arc::clone(shown)) };
    let Some(list) = site.arg(1) else { return Ok(Arc::clone(shown)) };
    let Some(Value::Text(universal)) = ev.eval_again_universal(list, site.env) else { return Ok(Arc::clone(shown)) };
    charge(ev, universal.len())?;
    Ok(if differ_by_the_mark(&universal, shown, mark) { universal } else { Arc::clone(shown) })
}

/// The place of item `position` of `list`, cut at each `delim`.
fn item_at(list: &str, delim: &str, position: usize) -> Option<Range<usize>> {
    if delim.is_empty() {
        return (position == 0).then_some(0..list.len());
    }
    let mut start = 0_usize;
    for (i, item) in list.split(delim).enumerate() {
        let end = start.saturating_add(item.len());
        if i == position {
            return Some(start..end);
        }
        start = end.saturating_add(delim.len());
    }
    None
}

fn index(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    // `errorvalue` may be an error that is the result: so this function sees the failures, and gives back those of the arguments it reads.
    for i in 0..3 {
        if let Some(Some(v)) = slots.get(i)
            && v.is_failure()
        {
            return v.clone();
        }
    }
    let position = match slots.first().and_then(Option::as_ref) {
        Some(v) => match ev.read_double(v, site.env).and_then(signed_int) {
            Ok(n) => n,
            Err(e) => return e,
        },
        None => return bad_argument(),
    };
    let list = match arg_str(ev, slots, 1) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let delim = match delimiter(ev, slots, 2) {
        Ok(d) => d,
        Err(e) => return e,
    };
    if let Err(e) = charge(ev, list.len()) {
        return e;
    }
    let cut = match list_to_cut(ev, site, &list, &delim) {
        Ok(t) => t,
        Err(e) => return e,
    };
    // Cuts a non-negative position; one below zero is out of range.
    let item = usize::try_from(position).ok().and_then(|n| item_at(&cut, &delim, n)).and_then(|at| list.get(at));
    match item {
        Some(s) => text_value(s.to_owned()),
        None => match slots.get(3).and_then(Option::as_ref) {
            Some(Value::Error(e)) => Value::Error(*e),
            Some(v @ Value::Unsupported(_)) => v.clone(),
            Some(v) => match read_str(ev, v) {
                Ok(t) => Value::Text(t),
                Err(e) => e,
            },
            None => text_value(String::new()),
        },
    }
}

#[expect(clippy::cast_precision_loss, reason = "a list holds far fewer than 2^53 items")]
fn lookup(ev: &mut Evaluator<'_, '_>, _: &Site<'_>, slots: Slots<'_>) -> Value {
    let key = match arg_str(ev, slots, 0) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let list = match arg_str(ev, slots, 1) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let delim = match delimiter(ev, slots, 2) {
        Ok(d) => d,
        Err(e) => return e,
    };
    if let Err(e) = charge(ev, list.len()) {
        return e;
    }
    // A key holding the delimiter finds nothing. Case is ignored, and so are the spaces around a key or an item.
    if !delim.is_empty() && key.contains(&*delim) {
        return Value::num(-1.0);
    }
    let wanted = picture::to_lower(key.trim());
    let place = |same: &dyn Fn(&str) -> bool| {
        if delim.is_empty() { same(list.trim()).then_some(0) } else { list.split(&*delim).position(|item| same(item.trim())) }
    };
    let mut found = place(&|item| picture::to_lower(item) == wanted);
    // The key or the list is written with the decimal mark of the drawing's language, and the other one with the point: read through once more, and charged again.
    if found.is_none()
        && let Some(mark) = ev.decimal_comma().filter(|mark| wanted.contains(*mark) || list.contains(*mark))
    {
        if let Err(e) = charge(ev, list.len()) {
            return e;
        }
        let wanted = with_points(&wanted, mark);
        found = place(&|item| with_points(&picture::to_lower(item), mark) == wanted);
    }
    Value::num(found.map_or(-1.0, |i| i as f64))
}
