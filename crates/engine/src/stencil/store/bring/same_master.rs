//! Which master of a drawing is the one that comes: the one place that says so for a drop from a stencil, a paste between drawings and a part a command brings (
//! `docs/commands/stencils.md`).
//!
//! Two versions of one master are two masters: a `BaseID` is kept by every copy and every change, and only the first three groups of a `UniqueID`, all that the VSDX application keeps of it,
//! say which version it is.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master};

use super::Identity;
use crate::stencil::unique::{is_as_made, is_built_in_form, prefix_key, renewed, same_prefix};

/// Who asks for the master.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// A person's drop of a stencil's master, or another command that names the master.
    Dropped,
    /// A paste of shapes of another drawing. An unchanged copy of a built-in master is then any other unchanged copy of it.
    Pasted,
    /// What is brought for something else, and a copy of a whole stencil: the ids alone say, and a drawing's changed copy serves too.
    ByIds,
}

/// The `UniqueID`s that say a master of `doc` is a copy of the one that comes.
struct Arrivals {
    own: String,
    /// The keys of the ones that copies of it have, which the drawing could not hold under its own.
    given: HashSet<String>,
}

impl Arrivals {
    /// Of the master with the `UniqueID` `own`: those [`unique_id_for`] gives one copy after another, as far as `doc` has them.
    fn of(doc: &Document, own: &str) -> Arrivals {
        let mut given = HashSet::new();
        let next = renewed(own, 1);
        if doc.masters.iter().filter_map(|m| unique_of(m)).any(|held| same_prefix(held, &next)) {
            let held = prefixes(doc);
            given.extend((1..=tries(held.len())).map(|n| prefix_key(&renewed(own, n))).take_while(|key| held.contains(key)));
        }
        Arrivals { own: own.to_owned(), given }
    }

    fn is_own(&self, master: &Master) -> bool {
        unique_of(master).is_some_and(|held| same_prefix(held, &self.own))
    }

    fn is_given(&self, master: &Master) -> bool {
        !self.given.is_empty() && unique_of(master).is_some_and(|held| self.given.contains(&prefix_key(held)))
    }
}

/// A GUID as it is compared: trimmed, in capitals.
pub(crate) fn guid_key(text: &str) -> String {
    text.trim().to_ascii_uppercase()
}

fn same_guid(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// The `UniqueID` of `master`; `None` for a blank one too.
fn unique_of(master: &Master) -> Option<&str> {
    master.unique_id.as_deref().filter(|id| !id.trim().is_empty())
}

/// The `BaseID` of `master`; `None` for a blank one too.
fn base_of(master: &Master) -> Option<&str> {
    master.raw.get("BaseID").filter(|id| !id.trim().is_empty())
}

/// The ids of `master`, as they are counted ([`super::Identities`]).
pub(crate) fn ids_of(master: &Master) -> (Option<&str>, Option<&str>) {
    (unique_of(master), base_of(master))
}

/// Whether the `BaseID`s allow that the two are one master: they are the same, or one has none.
fn bases_agree(a: &Master, b: &Master) -> bool {
    base_of(a).zip(base_of(b)).is_none_or(|(a, b)| same_guid(a, b))
}

/// The first three groups of every `UniqueID` of `doc`.
pub(super) fn prefixes(doc: &Document) -> HashSet<String> {
    doc.masters.iter().filter_map(|m| unique_of(m)).map(prefix_key).collect()
}

/// How many ids are tried where `held` are taken: a few more than that, so that a hostile drawing cannot hold the loop.
pub(super) fn tries(held: usize) -> u64 {
    u64::try_from(held).unwrap_or(u64::MAX).saturating_add(64)
}

/// The `ID` of the master of `doc` that is the one that comes, by its name or its ids, if there is one. `identity` says which ids of `source` tell it apart in its own stencil or drawing.
pub(crate) fn find_same_master(doc: &Document, source: &Master, identity: Identity, way: Way) -> Option<u32> {
    let judged = way != Way::ByIds;
    let named = judged.then(|| by_name(doc, name_of(source)?)).flatten();
    let found = named
        .or_else(|| identity.unique_is_unique.then(|| by_unique_id(doc, source)).flatten())
        .or_else(|| (way == Way::Pasted).then(|| as_made(doc, base_of(source)?, unique_of(source), source.name_u.as_deref())).flatten())
        .or_else(|| identity.base_is_unique.then(|| by_base_id(doc, source, judged && identity.unique_is_unique)).flatten());
    found.map(|master| master.id)
}

/// The master of `doc` that a person ticked Match master by name on drop for, where it has the universal name `wanted`: its ids are not looked at.
pub(crate) fn by_name<'a>(doc: &'a Document, wanted: &str) -> Option<&'a Arc<Master>> {
    let ticked = |master: &&Arc<Master>| master.raw.get("MatchByName").is_some_and(|text| matches!(text.trim(), "1" | "true"));
    let key = wanted.to_lowercase();
    doc.masters.iter().filter(ticked).find(|master| name_of(master).is_some_and(|name| name.to_lowercase() == key))
}

/// The name a drop matches a master by: its universal name, or its name where it has none.
pub(super) fn name_of(master: &Master) -> Option<&str> {
    [&master.name_u, &master.name].into_iter().flatten().map(|name| name.trim()).find(|name| !name.is_empty())
}

/// The master of `doc` with the `UniqueID` of `source`. Where another master has that id, a copy of `source` was given one made from it on its arrival, and that one says the same.
fn by_unique_id<'a>(doc: &'a Document, source: &Master) -> Option<&'a Arc<Master>> {
    let arrivals = Arrivals::of(doc, unique_of(source)?);
    let mut taken = false;
    let own = doc.masters.iter().filter(|m| arrivals.is_own(m)).inspect(|_| taken = true).find(|m| bases_agree(m, source));
    // A copy made in a stencil beside its original has the same id as one that was given it here, and it is a master of its own.
    own.or_else(|| taken.then(|| doc.masters.iter().find(|m| arrivals.is_given(m) && bases_agree(m, source))).flatten())
}

/// The master of `doc` with the `BaseID` `base` of a built-in master that nobody changed, where the one that comes, of the `UniqueID` `unique`, is unchanged too: the one of the universal name
/// `name`, else the first. Two builds make a master with one `BaseID` and two `UniqueID`s for a difference that nobody sees.
pub(crate) fn as_made<'a>(doc: &'a Document, base: &str, unique: Option<&str>, name: Option<&str>) -> Option<&'a Arc<Master>> {
    if !is_built_in_form(base) || !is_as_made(unique) {
        return None;
    }
    named_or_first(doc, name, |m| base_of(m).is_some_and(|held| same_guid(held, base)) && is_as_made(unique_of(m)))
}

/// The master of `doc` with the `BaseID` of `source`: any one, or with `told` one that has no `UniqueID` to say that it is another version of `source`.
fn by_base_id<'a>(doc: &'a Document, source: &Master, told: bool) -> Option<&'a Arc<Master>> {
    let base = base_of(source)?;
    named_or_first(doc, source.name_u.as_deref(), |m| base_of(m).is_some_and(|held| same_guid(held, base)) && (!told || unique_of(m).is_none()))
}

/// Of the masters of `doc` that are `wanted`, the one of the universal name `name`, else the first.
fn named_or_first<'a>(doc: &'a Document, name: Option<&str>, wanted: impl Fn(&Master) -> bool) -> Option<&'a Arc<Master>> {
    let mut first = None;
    for master in doc.masters.iter().filter(|m| wanted(m)) {
        if name.is_some() && master.name_u.as_deref() == name {
            return Some(master);
        }
        first.get_or_insert(master);
    }
    first
}

/// Whether masters of a drawing share an id with `source`, one that does not tell it apart in its own stencil: its `UniqueID`, one that a copy of it was given in `doc`, or its `BaseID`.
pub(super) fn shares_an_id(doc: &Document, source: &Master) -> impl Fn(&Master) -> bool {
    let arrivals = unique_of(source).map(|own| Arrivals::of(doc, own));
    let base = base_of(source).map(guid_key);
    move |master| {
        arrivals.as_ref().is_some_and(|arrivals| arrivals.is_own(master) || arrivals.is_given(master))
            || base.as_deref().zip(base_of(master)).is_some_and(|(base, held)| same_guid(base, held))
    }
}

/// Whether `master` has no id at all.
pub(super) fn has_no_id(master: &Master) -> bool {
    ids_of(master) == (None, None)
}

/// The `UniqueID` of the copy: the source's if the target holds none like it, else one of ours that it does not. **"Like it" is the first three groups**: the VSDX
/// application keeps no more of a `UniqueID`, so a master whose `UniqueID` starts as the copy's is the same master there, and the copy gets one of its own then (a hash of the source's,
/// whose first three groups no master of the target has). A text that is no GUID of five groups is held whole.
pub(crate) fn unique_id_for(doc: &Document, source: Option<&str>) -> Option<Arc<str>> {
    let source = source?;
    let taken = prefixes(doc);
    if !taken.contains(&prefix_key(source)) {
        return Some(Arc::from(source));
    }
    (1..=tries(taken.len())).map(|n| renewed(source, n)).find(|id| !taken.contains(&prefix_key(id))).map(|id| Arc::from(id.as_str()))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/same_master/tests.rs"]
mod tests;
