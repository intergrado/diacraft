//! The one `BPSimData` that the data of a file becomes.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{RawAttrs, RawElement, RawNode};

use crate::error::Unreadable;
use crate::names::{BPSIM_URN, DATA, Names, PREFIX, declared, prefixed};
use crate::simulation::{Parts, Simulation};
use crate::tree::Builder;

/// Most bytes of declarations that are written again on the children of data, because its prefixes mean something else than those of the data before it.
const MAX_CLASHES: usize = 1 << 20;

/// What such a declaration takes beside its text, in bytes.
const CLASH_BYTES: usize = 64;

/// The element so far.
pub(super) struct Joined {
    data: RawElement,
    /// The attributes of the element by their names, so that a look-up is one step however many the data have.
    held: HashMap<String, String>,
    /// How many bytes of declarations are written again.
    clashes: usize,
}

impl Joined {
    /// One with nothing in it, which declares the prefix of BPSim.
    pub(super) fn new() -> Joined {
        let declaration = prefixed("xmlns", PREFIX);
        let attrs = RawAttrs::from_pairs([(&declaration, BPSIM_URN)]);
        let data = RawElement { name: prefixed(PREFIX, DATA).into(), attrs, children: Vec::new() };
        Joined { data, held: HashMap::from([(declaration, BPSIM_URN.to_owned())]), clashes: 0 }
    }

    /// Adds what `data` holds after what is here. A declaration on it stands on the joined element, or on each child of `data` when that one gives its prefix another meaning.
    /// A default namespace always stands on the children, for those of the other data may have none.
    ///
    /// # Errors
    /// There are too many such children. Nothing is added then.
    pub(super) fn add(&mut self, data: RawElement) -> Result<(), Unreadable> {
        let is_other = |name: &str, value: &str| {
            declared(name).is_some_and(|prefix| prefix.is_empty() || self.held.get(name).is_some_and(|known| known != value))
        };
        let clashes: Vec<(&str, &str)> = data.attrs.iter().filter(|(name, value)| is_other(name, value)).collect();
        let children = data.children.iter().filter(|node| matches!(node, RawNode::Element(_))).count();
        let bytes = clashes.iter().map(|(name, value)| name.len().saturating_add(value.len()).saturating_add(CLASH_BYTES));
        let sum = self.clashes.saturating_add(bytes.fold(0, usize::saturating_add).saturating_mul(children));
        if sum > MAX_CLASHES {
            return Err(Unreadable::Namespaces);
        }
        self.clashes = sum;
        // Of two attributes with one name the first stays, as a second cannot stand beside it.
        for (name, value) in data.attrs.iter() {
            if declared(name) != Some("") && !self.held.contains_key(name) {
                self.held.insert(name.to_owned(), value.to_owned());
                self.data.attrs.push(name, value);
            }
        }
        for mut node in data.children {
            if let RawNode::Element(el) = &mut node {
                declare(el, &clashes);
            }
            self.data.children.push(node);
        }
        Ok(())
    }

    /// The simulation it is, in a drawing in which `own` is DiaCraft's prefix.
    ///
    /// # Errors
    /// The limit it passes.
    pub(super) fn into_simulation(self, own: &str) -> Result<Simulation, Unreadable> {
        let mut names = Names::of_own(own);
        let built = Builder::new(&mut names, own).build(&self.data)?;
        Ok(Simulation::of(own, (Vec::new(), Vec::new()), Some(Parts::of(built, false))))
    }
}

/// Gives `el` those of `declarations` whose prefix it does not declare itself.
fn declare(el: &mut RawElement, declarations: &[(&str, &str)]) {
    if declarations.is_empty() {
        return;
    }
    let own: HashSet<String> = el.attrs.iter().map(|(name, _)| name).filter(|name| declared(name).is_some()).map(str::to_owned).collect();
    for (name, value) in declarations.iter().filter(|(name, _)| !own.contains(*name)) {
        el.attrs.push(name, value);
    }
}
