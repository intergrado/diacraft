//! The registry of functions: each name with the arguments it takes, and the code that works it out.
//!
//! A name matches in any letter case. A name not here (a reserved one such as `_SHAPEMIN`, a name a file's extensions declare, or
//! one no batch covers) is [`crate::Value::Unsupported`]: the value is unknown and drawing uses the saved one, as it does when a formula does not parse. The
//! names of the action functions are not here; of the reserved names only `_ELLIPSE_THETA`, `_ELLIPSE_ECC` and `_MARKER` are.
//!
//! **Eager and lazy.** An eager function has every argument worked out left to right before it runs, and gives back the first failure among them unless it
//! `sees_failures` (a function that is handed an error returns it). A lazy one gets the call and works out only the arguments it
//! needs: `IF` and its kin work out the branch they take, and the tests that look for errors read the cell's error state through a bare reference.

use std::cmp::Ordering;
use std::sync::OnceLock;

use crate::eval::values::value::Value;
use crate::eval::{Evaluator, Site};
use diacraft_sort::SharedSort as _;

/// No upper limit on the arguments.
pub(crate) const MANY: u8 = u8::MAX;

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Eager(EagerFn),
    Lazy(LazyFn),
}

/// The spelling of the numbers that become texts while something is worked out (`reading/spelling.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spelling {
    /// The one that holds where the call stands: a function that hands a text on.
    Caller,
    /// With the decimal mark of the drawing's language: a function that looks at a text as it is shown and gives no text.
    Shown,
    /// With the point: a function that reads its texts as numbers, as formulas or as entries of a list.
    Universal,
}

/// One function.
#[derive(Clone, Copy)]
pub(crate) struct FnDef {
    /// The name in capitals.
    pub name: &'static str,
    /// The fewest and most argument slots; a call outside them is `#VALUE!` (the other batches').
    pub min: u8,
    pub max: u8,
    pub kind: Kind,
    /// Whether an eager function is given an argument that is an error or unsupported, instead of the call giving it back.
    pub sees_failures: bool,
    /// How the numbers in its arguments become texts, where it differs from what its batch says ([`all`]).
    pub spelling: Option<Spelling>,
}

/// An eager function's argument slots, an empty one `None`.
pub(crate) type Slots<'a> = &'a [Option<Value>];

/// An eager function: its arguments in slots, an empty one `None`.
pub(crate) type EagerFn = fn(&mut Evaluator<'_, '_>, &Site<'_>, &[Option<Value>]) -> Value;
/// A lazy function: the call itself.
pub(crate) type LazyFn = fn(&mut Evaluator<'_, '_>, &Site<'_>) -> Value;

impl FnDef {
    /// The function with a spelling of its own.
    pub(crate) const fn spelled(self, spelling: Spelling) -> FnDef {
        FnDef { spelling: Some(spelling), ..self }
    }
}

pub(crate) const fn eager(name: &'static str, min: u8, max: u8, f: EagerFn) -> FnDef {
    FnDef { name, min, max, kind: Kind::Eager(f), sees_failures: false, spelling: None }
}

/// An eager function that is handed an argument that is an error or unsupported, and decides what to do with it.
pub(crate) const fn eager_seeing(name: &'static str, min: u8, max: u8, f: EagerFn) -> FnDef {
    FnDef { name, min, max, kind: Kind::Eager(f), sees_failures: true, spelling: None }
}

pub(crate) const fn lazy(name: &'static str, min: u8, max: u8, f: LazyFn) -> FnDef {
    FnDef { name, min, max, kind: Kind::Lazy(f), sees_failures: false, spelling: None }
}

/// Every function of every batch landed, in no order, each with its spelling: its own, or that of its batch. A batch of functions that take numbers alone reads its texts in the universal
/// one.
fn all() -> Vec<FnDef> {
    let mut v: Vec<FnDef> = Vec::new();
    for (batch, spelling) in [
        (crate::functions::ops::DEFS, Spelling::Universal),
        (crate::functions::math::DEFS, Spelling::Universal),
        (crate::functions::logic::DEFS, Spelling::Caller),
        (crate::functions::trig::DEFS, Spelling::Universal),
        (crate::functions::cells::DEFS, Spelling::Caller),
        (crate::functions::color::DEFS, Spelling::Universal),
        (crate::functions::date::DEFS, Spelling::Universal),
        (crate::functions::doc::DEFS, Spelling::Caller),
        (crate::functions::ellipse::DEFS, Spelling::Universal),
        (crate::functions::marker::DEFS, Spelling::Caller),
        (crate::functions::geom::DEFS, Spelling::Universal),
        (crate::functions::lists::DEFS, Spelling::Universal),
        (crate::functions::path::DEFS, Spelling::Universal),
        (crate::functions::text::DEFS, Spelling::Caller),
        (crate::functions::validation::DEFS, Spelling::Caller),
    ] {
        v.extend(batch.iter().map(|def| FnDef { spelling: def.spelling.or(Some(spelling)), ..*def }));
    }
    v
}

/// Compares two names ignoring ASCII letter case, byte by byte.
fn cmp_ignore_case(a: &str, b: &str) -> Ordering {
    let mut x = a.bytes().map(|c| c.to_ascii_uppercase());
    let mut y = b.bytes().map(|c| c.to_ascii_uppercase());
    loop {
        match (x.next(), y.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) => match p.cmp(&q) {
                Ordering::Equal => {}
                other => return other,
            },
        }
    }
}

fn table() -> &'static [FnDef] {
    static TABLE: OnceLock<Vec<FnDef>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut v = all();
        v.shared_sort_by(|a, b| a.name.cmp(b.name));
        v
    })
}

/// The function called `name`, in any letter case.
pub(crate) fn lookup(name: &str) -> Option<&'static FnDef> {
    let t = table();
    t.binary_search_by(|d| cmp_ignore_case(d.name, name)).ok().and_then(|i| t.get(i))
}

/// The names of every function that is evaluated, in capitals and in order: for the report of functions implemented against specified.
pub fn function_names() -> Vec<&'static str> {
    table().iter().map(|d| d.name).collect()
}
