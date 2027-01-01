//! The prefixes that the root of a file declares for the settings of other programs.

use std::collections::HashMap;

use crate::limits::MAX_DECLARATIONS_EACH;
use crate::names::XML;
use crate::write::root::SPACES;

/// Most declarations that the writer puts on the root: its own nine, the simulation's counted, and those of [`MOST_KEPT`] and [`MOST_MADE`]. A reader takes more.
const MOST_ON_ROOT: usize = 64;
const _: () = assert!(MOST_ON_ROOT <= MAX_DECLARATIONS_EACH);

/// Most prefixes of settings that the root declares.
const MOST_KEPT: usize = 48;

/// Most prefixes of the form `ns1` that the root declares: what is left of [`MOST_ON_ROOT`] after the writer's own nine, the simulation's counted, and those of
/// [`MOST_KEPT`]. A setting of a file that DiaCraft wrote has such a prefix already. It counts here and not among the others, so that the file is written the same again.
const MOST_MADE: usize = 7;

/// The prefix of the simulation. Its own element declares it, so no setting may count on it.
const SIMULATION: &str = "bpsim";

/// The prefixes in scope at the root.
#[derive(Debug)]
pub(super) struct Prefixes {
    /// What each stands for. One that stands for nothing is not to be declared.
    bound: HashMap<String, String>,
    /// Those that the settings brought, in the order of their first use.
    added: Vec<(String, String)>,
    /// Those that the elements round the place where the plan stands declare for themselves, each with the depth of its element, the innermost last.
    inner: Vec<(usize, String, String)>,
}

/// Who declares a prefix that an attribute of the model's own needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Declared {
    /// It stands for the namespace already, or the root declares it.
    Outside,
    /// Its element does, for the prefix stands for something else outside.
    Here,
}

impl Prefixes {
    pub(super) fn new() -> Prefixes {
        let own = SPACES.iter().copied().chain([("xml", XML), (SIMULATION, "")]);
        Prefixes { bound: own.map(|(prefix, uri)| (prefix.to_owned(), uri.to_owned())).collect(), added: Vec::new(), inner: Vec::new() }
    }

    /// Whether `prefix` stands for `uri` where the plan stands.
    pub(super) fn has(&self, prefix: &str, uri: &str) -> bool {
        match self.inside(prefix) {
            Some(bound) => bound == uri,
            None => !uri.is_empty() && self.bound.get(prefix).is_some_and(|bound| bound == uri),
        }
    }

    /// Takes the plan to the next element in the order of the file, which stands so deep. What the elements declare that it is not in counts no more.
    pub(super) fn enter(&mut self, depth: usize) {
        while self.inner.last().is_some_and(|(declared, ..)| *declared >= depth) {
            self.inner.pop();
        }
    }

    /// Lets `prefix` stand for `uri` on the element where the plan stands, which is so deep: the root declares it, or the element does. `None` for one of the writer's own prefixes, which stands
    /// for one thing in the whole file.
    pub(super) fn declare(&mut self, depth: usize, prefix: &str, uri: &str) -> Option<Declared> {
        // The default namespace is that of the file's own ids, and no value counts on it.
        if !prefix.is_empty() && self.bind(prefix, uri) {
            return Some(Declared::Outside);
        }
        let is_own = prefix.is_empty() || prefix == "xml" || SPACES.iter().any(|(own, _)| *own == prefix);
        let is_here = self.inner.iter().any(|(declared, bound, _)| *declared == depth && bound == prefix);
        if is_own || is_here || uri.is_empty() {
            return None;
        }
        self.inner.push((depth, prefix.to_owned(), uri.to_owned()));
        Some(Declared::Here)
    }

    /// How many the elements round here declare.
    pub(super) fn count_inside(&self) -> usize {
        self.inner.len()
    }

    /// Forgets all but the first `count` that the elements round here declare.
    pub(super) fn back_inside(&mut self, count: usize) {
        self.inner.truncate(count);
    }

    /// What an element round here lets `prefix` stand for.
    fn inside(&self, prefix: &str) -> Option<&str> {
        self.inner.iter().rev().find(|(_, bound, _)| bound == prefix).map(|(.., uri)| uri.as_str())
    }

    /// Lets the root declare `prefix` for `uri`, when it stands for nothing there and there is room. → whether it stands for `uri` now.
    pub(super) fn bind(&mut self, prefix: &str, uri: &str) -> bool {
        if self.bound.contains_key(prefix) || self.inside(prefix).is_some() {
            return self.has(prefix, uri);
        }
        let kept = self.added.iter().filter(|(prefix, _)| !is_made(prefix)).count();
        if uri.is_empty() || (kept >= MOST_KEPT && !is_made(prefix)) {
            return false;
        }
        self.bound.insert(prefix.to_owned(), uri.to_owned());
        self.added.push((prefix.to_owned(), uri.to_owned()));
        true
    }

    /// The prefix that an attribute of the namespace `uri` is written with: its own where the root can declare it, else the first free one of `ns1`, `ns2` and so on, which is the same for all
    /// attributes of that namespace. `None` when no more are free.
    pub(super) fn for_attribute(&mut self, prefix: &str, uri: &str) -> Option<String> {
        if self.bind(prefix, uri) { Some(prefix.to_owned()) } else { self.made(uri) }
    }

    /// The first free prefix of `ns1`, `ns2` and so on for the namespace `uri`, or the one of them that stands for it. `None` when no more are free.
    pub(super) fn made(&mut self, uri: &str) -> Option<String> {
        let made = || (1..=MOST_MADE).map(|number| format!("ns{number}"));
        if let Some(one) = made().find(|one| self.has(one, uri)) {
            return Some(one);
        }
        let free = made().find(|one| !self.bound.contains_key(one))?;
        self.bind(&free, uri).then_some(free)
    }

    /// How many prefixes the settings brought so far.
    pub(super) fn count(&self) -> usize {
        self.added.len()
    }

    /// Those that were brought after the first `count`.
    pub(super) fn since(&self, count: usize) -> &[(String, String)] {
        self.added.get(count..).unwrap_or_default()
    }

    /// Forgets all but the first `count` that the settings brought.
    pub(super) fn back_to(&mut self, count: usize) {
        while self.added.len() > count {
            if let Some((prefix, _)) = self.added.pop() {
                self.bound.remove(&prefix);
            }
        }
    }

    /// The declarations that the root gets for the settings.
    pub(super) fn into_added(self) -> Vec<(String, String)> {
        self.added
    }
}

/// Whether `prefix` is one of those that are made for an attribute.
fn is_made(prefix: &str) -> bool {
    let digit = |byte: &u8| usize::from(byte.wrapping_sub(b'0'));
    prefix.strip_prefix("ns").is_some_and(|number| matches!(number.as_bytes(), [one] if (1..=MOST_MADE).contains(&digit(one))))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/settings/prefixes/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/bpmn/src/write/settings/prefixes/kani_proofs.rs"]
mod kani_proofs;
