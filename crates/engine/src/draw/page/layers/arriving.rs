//! A layer that arrives with a shape: what a page's table is asked for.

use std::collections::{HashMap, HashSet};

use super::Layer;

/// A layer that arrives with a shape: one of a page or of a master's table, or a name alone, as a built-in master gives it.
pub(crate) struct Arriving<'a> {
    /// The shown name: the universal name where the layer says none.
    pub(super) name: &'a str,
    /// The universal name, empty where it says none.
    pub(super) universal: &'a str,
    /// Whether the universal name stands on two layers of its own table: then the names decide.
    pub(super) repeated: bool,
    /// The layer it comes from, whose settings a layer made for it takes; `None` for a name alone, which takes a new layer's values.
    pub(super) from: Option<&'a Layer>,
}

impl<'a> Arriving<'a> {
    /// A name alone.
    pub(crate) fn named(name: &'a str) -> Arriving<'a> {
        Arriving { name: name.trim(), universal: "", repeated: false, from: None }
    }

    /// The shown name.
    pub(crate) fn name(&self) -> &str {
        self.name
    }

    /// The layer `layer` of a table whose universal names that stand twice are `repeated` ([`repeated_universals`]).
    pub(crate) fn of(layer: &'a Layer, repeated: &HashSet<String>) -> Arriving<'a> {
        let universal = layer.name_univ.trim();
        let name = Some(layer.name.trim()).filter(|name| !name.is_empty()).unwrap_or(universal);
        Arriving { name, universal, repeated: repeated.contains(&universal.to_ascii_lowercase()), from: Some(layer) }
    }
}

/// The universal names, in lower case, that stand on two or more layers of `table`.
pub(crate) fn repeated_universals(table: &[Layer]) -> HashSet<String> {
    let mut count: HashMap<String, usize> = HashMap::new();
    for layer in table {
        let universal = layer.name_univ.trim();
        if !universal.is_empty() {
            *count.entry(universal.to_ascii_lowercase()).or_insert(0) += 1;
        }
    }
    count.into_iter().filter(|(_, n)| *n > 1).map(|(universal, _)| universal).collect()
}
