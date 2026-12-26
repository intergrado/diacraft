//! Everything that a drawing says of its process, by the ids that a file has.

use std::collections::{BTreeMap, BTreeSet};

use super::exception::is_free;
use super::reading::Reading;
use super::thing::Thing;
use crate::io::formats::bpmnfile::write::elements::Drawing;

#[derive(Clone, Debug)]
pub(super) struct Told {
    things: BTreeMap<String, Thing>,
}

impl Told {
    /// What the drawing `d`, which a person made or changed, says.
    pub(super) fn of(d: &mut Drawing) -> Told {
        Told { things: Reading::of(d, false).all() }
    }

    /// What the drawing of a file says that was opened.
    pub(super) fn of_opened(d: &mut Drawing) -> Told {
        Told { things: Reading::of(d, true).all() }
    }

    /// How `other`, the drawing of the file, differs from this one, which was saved, each by the name of the thing. What the exceptions let differ is not among them.
    pub(super) fn differences(&self, other: &Told) -> Vec<String> {
        let ids: BTreeSet<&String> = self.things.keys().chain(other.things.keys()).collect();
        let mut found = Vec::new();
        for id in ids {
            match (self.things.get(id), other.things.get(id)) {
                (Some(one), Some(other)) => {
                    found.extend(one.differences(other).into_iter().map(|(fact, said)| format!("{} ({id}): {fact} {said}", one.called())))
                }
                (one, other) => found.extend(only_one(one, other).map(|(thing, word)| format!("{} ({id}) {word}", thing.called()))),
            }
        }
        found
    }

    /// The same differences without a word of either drawing: how many things of each kind differ in what.
    pub(super) fn counted_differences(&self, other: &Told) -> Vec<String> {
        let ids: BTreeSet<&String> = self.things.keys().chain(other.things.keys()).collect();
        let mut counted: BTreeMap<String, usize> = BTreeMap::new();
        for id in ids {
            let said: Vec<String> = match (self.things.get(id), other.things.get(id)) {
                (Some(one), Some(other)) => {
                    // The name of a row is a person's own.
                    let facts = one
                        .differences(other)
                        .into_iter()
                        .map(|(fact, _)| if fact.starts_with("row ") { "a row of its Shape Data".to_owned() } else { fact });
                    facts.map(|fact| format!("{}: {fact} differs", one.what)).collect()
                }
                (one, other) => only_one(one, other).map(|(thing, word)| format!("{} {word}", thing.what)).into_iter().collect(),
            };
            for said in said {
                *counted.entry(said).or_default() += 1;
            }
        }
        counted.into_iter().map(|(said, count)| format!("{said}: {count}")).collect()
    }

    /// Whether a lane stands in no pool.
    pub(super) fn has_a_loose_lane(&self) -> bool {
        self.things.values().any(|thing| thing.what == "lane" && !thing.facts.contains_key("pool"))
    }

    /// How many things there are.
    pub(super) fn count(&self) -> usize {
        self.things.len()
    }
}

/// The thing that is in one of the two drawings alone, and what has become of it, unless an exception lets it be there.
fn only_one<'t>(one: Option<&'t Thing>, other: Option<&'t Thing>) -> Option<(&'t Thing, &'static str)> {
    let there = |thing: Option<&'t Thing>| thing.and_then(|thing| thing.facts.get("there"));
    let word = if one.is_some() { "is gone" } else { "is new" };
    one.or(other).filter(|_| !is_free("there", there(one), there(other))).map(|thing| (thing, word))
}
