//! One row of a list of a page or master part: a `Shape` of its `Shapes`, or a `Connect` of its `Connects`.

use std::hash::Hash;

use diacraft_opc::xml::El;
use diacraft_sheetxml::patch::{Items, at_end, patch_list};

use crate::ns::{Scope, VsdxVocabulary};
use crate::write::R;

/// A row of a list of a page or master part: how its element is told, changed and made.
///
/// The patch of a tree ([`patch_rows`]) and the splice of the part's bytes (`splice.rs`) both go by it, so that a row is the same row, and is written the same, in the two.
pub(in crate::write) trait PartRow: PartialEq {
    /// What a row is matched to the file's by, when it is not the very allocation that was read.
    type Key: Hash + Eq;

    /// Whether the reader read `el`, inside which `sc` is the scope, as such a row.
    fn modelled(el: &El, sc: &Scope) -> bool;

    /// What the row is matched by.
    fn key(&self) -> Option<Self::Key>;

    /// Whether `row` was read from `el`.
    fn is_it(el: &El, row: &Self) -> bool;

    /// Changes `el`, inside which `sc` is the scope, from `base` to `now`.
    fn patch(el: &mut El, sc: &Scope, base: &Self, now: &Self) -> R<()>;

    /// The element of a row that is new to the part, its names with `prefix`.
    fn made(&self, prefix: &str) -> R<El>;
}

/// Patches the list `el`, inside which `sc` is the scope, from the rows `base` to the rows `now`.
pub(in crate::write) fn patch_rows<T: PartRow>(el: &mut El, sc: &Scope, base: &[&T], now: &[&T]) -> R<()> {
    let kind: Items<'_, VsdxVocabulary, T, T::Key> = Items { modelled: &T::modelled, key: &T::key, first_at: &at_end, is_it: &T::is_it };
    let prefix = el.prefix().to_owned();
    patch_list(el, sc, &kind, base, now, &mut |e, esc, b, n| T::patch(e, esc, b, n), &mut |row| row.made(&prefix))
}
