//! An id of its own for each scenario and each calendar of the data of a file.

use std::collections::{BTreeMap, BTreeSet};

use crate::schema::CALENDAR;
use crate::simulation::{Simulation, follow, follow_values};
use crate::tree::Element;

/// The ids of all the data that is joined, and how far the search for new ones came.
pub(super) struct Ids {
    /// Every id that some scenario or calendar has, and every new one.
    all: BTreeSet<String>,
    /// Those of the scenarios and calendars that are settled.
    met: BTreeSet<String>,
    /// For each repeated id the number of the last new one, so that all that repeat it cost one search together.
    last: BTreeMap<String, u64>,
}

impl Ids {
    /// The ids of `simulations`, none of which is settled.
    pub(super) fn of<'a>(simulations: impl Iterator<Item = &'a Simulation>) -> Ids {
        let scenarios = simulations.flat_map(|simulation| &simulation.scenarios);
        let ids = scenarios.flat_map(|scenario| scenario.elements().filter(|el| el.is(CALENDAR)).chain([&scenario.shell]).filter_map(id_of));
        Ids { all: ids.collect(), met: BTreeSet::new(), last: BTreeMap::new() }
    }

    /// Gives each scenario and calendar of `simulation` whose id an earlier one has a new id. What names it in `simulation` follows: `inherits` and `result`, and the
    /// `validFor` of the values of a calendar's own scenario. Of two in the same data that have one id, a name from elsewhere means the first.
    pub(super) fn settle(&mut self, simulation: &mut Simulation) {
        let (mut scenarios, mut calendars): (BTreeMap<String, String>, BTreeMap<String, String>) = Default::default();
        let (mut named, mut held): (BTreeSet<String>, BTreeSet<String>) = Default::default();
        let mut inside: Vec<BTreeMap<String, String>> = Vec::new();
        for scenario in &mut simulation.scenarios {
            self.renew(&mut scenario.shell, &mut named, &mut scenarios);
            let mut own = BTreeMap::new();
            for calendar in scenario.elements_mut().filter(|el| el.is(CALENDAR)) {
                if let Some((old, new)) = self.renew(calendar, &mut held, &mut calendars) {
                    own.entry(old).or_insert(new);
                }
            }
            inside.push(own);
        }
        for (scenario, own) in simulation.scenarios.iter_mut().zip(&inside) {
            for name in ["inherits", "result"] {
                follow(&mut scenario.shell, name, &scenarios);
            }
            // No new id is one that is there, so what follows the first list is not in the second.
            for renamed in [own, &calendars].into_iter().filter(|renamed| !renamed.is_empty()) {
                scenario.elements_mut().for_each(|el| follow_values(el, renamed));
            }
        }
        simulation.refresh();
    }

    /// Gives `el` a new id when an earlier one has its own. `named` are the ids of its own data so far, and `first` has the new id for each old one of that data.
    /// → the old id and the new one.
    fn renew(&mut self, el: &mut Element, named: &mut BTreeSet<String>, first: &mut BTreeMap<String, String>) -> Option<(String, String)> {
        let old = id_of(el)?;
        let is_first = named.insert(old.clone());
        if self.met.insert(old.clone()) {
            return None;
        }
        let new = self.free(&old);
        el.set_attr("id", &new);
        if is_first {
            first.insert(old.clone(), new.clone());
        }
        Some((old, new))
    }

    /// The first of `old_1`, `old_2` and so on that nothing has.
    fn free(&mut self, old: &str) -> String {
        let number = self.last.entry(old.to_owned()).or_insert(0);
        loop {
            *number = number.saturating_add(1);
            let id = format!("{old}_{number}");
            if self.all.insert(id.clone()) {
                self.met.insert(id.clone());
                return id;
            }
        }
    }
}

/// The id of `el`. One of no characters is none.
fn id_of(el: &Element) -> Option<String> {
    el.attr("id").filter(|id| !id.is_empty()).map(str::to_owned)
}
