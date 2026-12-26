//! The shapes of two masters paired, and a formula read through the pairs: a save may give the shapes of a master other numbers, which is no change of the master.

use std::borrow::Cow;
use std::collections::HashMap;

use diacraft_formula::{may_name_a_sheet, qualifier_chains, sheet_id};

/// The shapes of two masters paired: each old `ID` with the new `ID`s its shapes stand for, in the order they were paired.
pub(in crate::diff) type ShapePairs = HashMap<u32, Vec<u32>>;

/// `source` as the newer drawing of a master writes it, with each `Sheet.<id>!` that names a shape of the older drawing naming its paired shape; borrowed when no number changes.
pub(super) fn formula_as_new<'a>(source: &'a str, pairs: Option<&ShapePairs>) -> Cow<'a, str> {
    match pairs.and_then(|pairs| formula_through(source, pairs)) {
        Some(text) => Cow::Owned(text),
        None => Cow::Borrowed(source),
    }
}

/// `source` with each `Sheet.<id>!` that names a paired shape of the older drawing naming the new number, and every other byte kept; `None` when no number changes.
fn formula_through(source: &str, pairs: &ShapePairs) -> Option<String> {
    if !may_name_a_sheet(source) {
        return None;
    }
    let mut out = String::with_capacity(source.len());
    let mut copied = 0_usize;
    // Only the first qualifier of a chain names a shape of this master: one after another qualifier is read on the sheet that one names.
    for chain in qualifier_chains(source).ok()? {
        let Some((start, end, id)) = chain.first().and_then(Option::as_ref).and_then(|first| sheet_id(source, first)) else { continue };
        let Some(new) = pairs.get(&id).and_then(|new| new.first()).copied().filter(|new| *new != id && start >= copied) else { continue };
        out.push_str(source.get(copied..start)?);
        out.push_str(&new.to_string());
        copied = end;
    }
    if copied == 0 {
        return None;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}
