//! One `BPSimData` of a file, read as a simulation of its own.

use diacraft_doc::{RawAttrs, RawElement, RawNode};

use super::tally::Tally;
use super::{Dropped, old, prefixes};
use crate::error::Unreadable;
use crate::names::{BPSIM_URN, Names, declared, prefix, prefixed};
use crate::simulation::{Parts, Simulation};
use crate::tree::Builder;

/// The namespace of BPSim 1.0.
const OLD_URN: &str = "http://www.bpsim.org/schemas/1.0";

/// One data, whose elements are of BPSim 2.0 now and have its prefix.
pub(super) struct Part {
    pub(super) simulation: Simulation,
    pub(super) tally: Tally,
    /// Whether it was of version 1.0.
    is_old: bool,
}

impl Part {
    /// Reads `data`, for a drawing in which `own` is DiaCraft's prefix.
    ///
    /// # Errors
    /// The limit that it passes.
    pub(super) fn read(own: &str, mut data: RawElement) -> Result<Part, Unreadable> {
        let own_prefix = prefix(&data.name);
        let declaration = if own_prefix.is_empty() { "xmlns".to_owned() } else { prefixed("xmlns", own_prefix) };
        let is_old = data.attrs.get(&declaration) == Some(OLD_URN);
        renew(&mut data);
        let mut names = Names::of_own(own);
        let mut built = Builder::new(&mut names, own).build(&data)?;
        prefixes::settle(&mut built.data);
        let parts = Parts::of(built, false);
        let tally = Tally::of(&parts);
        Ok(Part { simulation: Simulation::of(own, (Vec::new(), Vec::new()), Some(parts)), tally, is_old })
    }

    /// Takes out what version 2.0 has no place for, when the data was of 1.0. → what that was.
    pub(super) fn strip(&mut self) -> Vec<Dropped> {
        if self.is_old { old::strip(&mut self.simulation) } else { Vec::new() }
    }
}

/// Makes each declaration in `data` of the namespace of 1.0 one of that of 2.0. The elements that are open stand in a list, so the depth of the data is no depth of calls.
fn renew(data: &mut RawElement) {
    let mut open = vec![data];
    while let Some(el) = open.pop() {
        let is_old = |name: &str, uri: &str| uri == OLD_URN && declared(name).is_some();
        if el.attrs.iter().any(|(name, uri)| is_old(name, uri)) {
            let renewed = el.attrs.iter().map(|(name, uri)| (name, if is_old(name, uri) { BPSIM_URN } else { uri }));
            el.attrs = RawAttrs::from_pairs(renewed);
        }
        open.extend(el.children.iter_mut().filter_map(|node| if let RawNode::Element(el) = node { Some(el) } else { None }));
    }
}
