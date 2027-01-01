//! One thing of a drawing: an element, a pool, a lane, a flow, a page, a resource or the drawing itself.

use std::collections::{BTreeMap, BTreeSet};

use super::exception::is_free;
use super::said::Said;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Thing {
    /// What kind of thing it is, in a word of this comparison: nothing of the drawing's own is in it.
    pub(super) what: String,
    /// What a person calls it.
    name: String,
    /// What the drawing says of it, by the respect.
    pub(super) facts: BTreeMap<String, Said>,
}

impl Thing {
    /// The `what` that a person calls `name`, of which nothing is said but that it is there.
    pub(super) fn new(what: &str, name: impl Into<String>) -> Thing {
        let mut thing = Thing { what: what.to_owned(), name: name.into(), facts: BTreeMap::new() };
        thing.say("there", "yes");
        thing
    }

    /// Says `words` of `fact`. Empty words say nothing.
    pub(super) fn say(&mut self, fact: &str, words: impl Into<String>) {
        let words = words.into();
        if !words.is_empty() {
            self.facts.insert(fact.to_owned(), Said::Words(words));
        }
    }

    /// Says `said` of `fact`, or nothing.
    pub(super) fn hold(&mut self, fact: &str, said: Option<Said>) {
        self.facts.extend(said.map(|said| (fact.to_owned(), said)));
    }

    pub(super) fn measure(&mut self, fact: &str, numbers: Vec<f64>) {
        self.facts.insert(fact.to_owned(), Said::Numbers(numbers));
    }

    /// The kind of thing and its name.
    pub(super) fn called(&self) -> String {
        format!("{} {}", self.what, self.name).trim().to_owned()
    }

    /// In what this thing of the drawing that was saved and `other` of the opened one differ, but for what the exceptions let differ: each fact with what the two say of it.
    pub(super) fn differences(&self, other: &Thing) -> Vec<(String, String)> {
        let facts: BTreeSet<&String> = self.facts.keys().chain(other.facts.keys()).collect();
        let pairs = facts.into_iter().map(|fact| (fact, self.facts.get(fact), other.facts.get(fact)));
        let differ = pairs.filter(|(fact, one, other)| !Said::are_same(*one, *other) && !is_free(fact, *one, *other));
        let word = |said: Option<&Said>| said.map_or_else(|| "nothing".to_owned(), Said::to_string);
        differ.map(|(fact, one, other)| (fact.clone(), format!("was {} and is {}", word(one), word(other)))).collect()
    }

    /// Says the id `kept` of `fact`, or, where the drawing keeps none, the one that a file gives.
    pub(super) fn name(&mut self, fact: &str, kept: Option<String>, made: impl Into<String>) {
        self.facts.insert(fact.to_owned(), kept.map_or_else(|| Said::Made(made.into()), Said::Words));
    }
}
