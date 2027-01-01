//! Reading a drawing's simulation.

use diacraft_doc::{RawElement, RawNode, local_name};

use crate::error::Unreadable;
use crate::names::{DATA, Names, Space, prefix};
use crate::simulation::{Parts, Simulation};
use crate::tree::Builder;

/// What a drawing's data says of its simulation.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    /// There is no `simulation` element, or one with nothing in it.
    Nothing,
    /// The data passes a limit. It stays as it is, and no edit is made to it.
    Unreadable(Unreadable),
    /// The simulation. It has no scenario when the element holds no `BPSimData` of 2.0: what it holds is kept, and the first scenario is put beside it.
    Data(Simulation),
}

/// Reads the simulation out of `data`, the drawing's `Data` element with the declarations of its prefixes. The whole element is walked once at the most, in a list and not by recursion.
pub fn read(data: &RawElement) -> Reading {
    let mut names = Names::of_data(data);
    let Some(element) = simulation_in(data, &mut names) else { return Reading::Nothing };
    names.enter(element);
    if element.children.is_empty() {
        return Reading::Nothing;
    }
    let own = prefix(&data.name);
    let mut found = Vec::new();
    for (at, el) in elements(element) {
        if space_of(&mut names, el) == Space::Bpsim && local_name(&el.name) == DATA {
            found.push((at, el));
        }
    }
    let Some((at, source)) = found.first().copied() else {
        return Reading::Data(Simulation::of(own, (element.children.clone(), Vec::new()), None));
    };
    match Builder::new(&mut names, own).build(source) {
        Err(limit) => Reading::Unreadable(limit),
        Ok(built) => {
            let nodes = |nodes: Option<&[RawNode]>| nodes.unwrap_or_default().to_vec();
            let beside = (nodes(element.children.get(..at)), nodes(element.children.get(at.saturating_add(1)..)));
            Reading::Data(Simulation::of(own, beside, Some(Parts::of(built, found.len() > 1))))
        }
    }
}

/// The first `simulation` element of DiaCraft's namespace in `data`.
fn simulation_in<'a>(data: &'a RawElement, names: &mut Names<'a>) -> Option<&'a RawElement> {
    elements(data).map(|(_, el)| el).find(|el| local_name(&el.name) == "simulation" && space_of(names, el) == Space::Own)
}

/// The elements directly in `el`, each with its place.
fn elements(el: &RawElement) -> impl Iterator<Item = (usize, &RawElement)> {
    el.children.iter().enumerate().filter_map(|(at, node)| match node {
        RawNode::Element(el) => Some((at, el)),
        _ => None,
    })
}

/// The namespace of `el`, whose parent's declarations are in scope.
fn space_of<'a>(names: &mut Names<'a>, el: &'a RawElement) -> Space {
    names.enter(el);
    let space = names.space(prefix(&el.name));
    names.leave(el);
    space
}
