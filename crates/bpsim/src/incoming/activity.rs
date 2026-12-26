//! An activity of a file whose data says which resources it needs.

use std::collections::{BTreeMap, BTreeSet};

use crate::needs::{Need, Needs, judge, together};

/// An activity of a file, as the drawing has it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Activity {
    /// Its shapes, each a page and a shape on it.
    pub shapes: Vec<(u32, u32)>,
    /// The resources that Responsible names on them, each once.
    pub responsible: Vec<u32>,
    /// What a selection for it stands on, each with every name that the data has for it.
    pub askers: Vec<(Asker, Vec<String>)>,
}

/// What a selection of a file stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asker {
    /// The activity itself. Its selection stands in place of all that Responsible asks for.
    Activity,
    /// A role of the activity, with the number in the drawing of the resource that it refers to. Its selection stands in place of what Responsible asks of that resource.
    Role(Option<u32>),
}

impl Activity {
    /// What it needs when `asked` is what the selections on its askers say, each by the place of the asker: `None` for a selection that is not read, or for all of them when they ask for a
    /// mixture that a drawing has no form for.
    pub(super) fn needs(&self, asked: &BTreeMap<usize, Option<Vec<Need>>>) -> Option<Needs> {
        let mut all: Vec<Vec<Need>> = asked.values().cloned().collect::<Option<_>>()?;
        let mut told = BTreeSet::new();
        let mut is_told_whole = false;
        for (asker, _) in asked.keys().filter_map(|at| self.askers.get(*at)) {
            match asker {
                Asker::Activity => is_told_whole = true,
                Asker::Role(resource) => told.extend(*resource),
            }
        }
        if !is_told_whole {
            let others = self.responsible.iter().filter(|resource| !told.contains(*resource));
            all.extend(others.map(|resource| vec![Need { resource: *resource, quantity: 1 }]));
        }
        together(all.into_iter()).ok().filter(|needs| judge(needs).is_ok())
    }
}
