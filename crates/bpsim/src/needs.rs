//! The resources an activity needs: what its roles in a scenario say together with those that Responsible names.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_sim::How;

use crate::error::Problem;
use crate::key::Key;
use crate::limits::{MAX_NEEDS_EACH, MAX_QUANTITY};
use crate::schema::EXPRESSION;
use crate::selection::{Choice, Selection};
use crate::simulation::{Origin, Simulation, selection};
use crate::tree::Element;
use crate::value::{Name, Why};

/// How many elements an entry for one role is: itself, its group, the selection and the expression.
pub(crate) const ROLE: usize = 4;

/// A resource of the drawing, by its number, and how much of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    pub resource: u32,
    pub quantity: u32,
}

/// What an activity needs: all of these at once, or the first of these that is free.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Needs {
    pub how: How,
    /// All of them in the order of their resources, or the alternatives in the order they are tried. One that needs nothing is not in it.
    pub of: Vec<Need>,
}

/// The needs of an activity, and where they come from.
#[derive(Clone, Debug, PartialEq)]
pub struct Needed {
    pub needs: Needs,
    /// Where the entries stand, `None` when Responsible alone says it.
    pub from: Option<Origin>,
    /// Why the entries of the activity do not count, when they do not. The needs are then those of Responsible.
    pub unread: Option<Why>,
}

/// What the roles of one activity ask for, by the resource whose role it is.
type Roles = BTreeMap<u32, (Vec<Need>, Origin)>;

impl Simulation {
    /// What the activity `shape`, a page and a shape on it, needs in a scenario. A resource of `responsible` is needed once, unless an entry of the scenario or of one that it inherits from
    /// says something else of its role.
    pub fn needs(&self, scenario: &str, shape: (u32, u32), responsible: &[u32]) -> Needed {
        let roles = self.find(scenario).map(|at| self.roles(at, shape, true)).unwrap_or_default();
        let from = match roles.values().map(|(_, from)| *from).collect::<Vec<_>>() {
            found if found.is_empty() => None,
            found => Some(if found.contains(&Origin::Own) { Origin::Own } else { Origin::Inherited }),
        };
        let mut asked: BTreeMap<u32, Vec<Need>> = by_responsible(responsible);
        asked.extend(roles.into_iter().map(|(role, (needs, _))| (role, needs)));
        match together(asked.into_values()) {
            Ok(needs) => Needed { needs, from, unread: None },
            Err(why) => {
                let of = by_responsible(responsible).into_values().flatten().collect();
                Needed { needs: Needs { how: How::All, of }, from: None, unread: Some(why) }
            }
        }
    }

    /// Makes the activity `shape` need `needs` in a scenario, or what holds without entries of the scenario with `None`. An entry that would say what holds without it is not written, and a
    /// resource that would be needed without one and is not to be gets one with the quantity 0. → whether that changed anything.
    ///
    /// # Errors
    /// The scenario is not there or holds results, the needs break a rule, or the data would pass a limit.
    pub fn set_needs(&mut self, scenario: &str, shape: (u32, u32), needs: Option<&Needs>, responsible: &[u32]) -> Result<bool, Problem> {
        let at = self.editable(scenario)?;
        let changed = self.write_needs(at, shape, needs, responsible)?;
        if changed {
            self.edited(at);
        }
        Ok(changed)
    }

    /// [`Simulation::set_needs`] in the scenario `at`, which keeps the date of its last change.
    pub(crate) fn write_needs(&mut self, at: usize, shape: (u32, u32), needs: Option<&Needs>, responsible: &[u32]) -> Result<bool, Problem> {
        let wanted = needs.map(|needs| self.entries_for(at, shape, needs, responsible)).transpose()?.unwrap_or_default();
        self.room_for(wanted.len().saturating_mul(ROLE), wanted.len())?;
        let place = Name::Needs.place();
        let mut changed = false;
        for role in self.own_roles(at, shape) {
            if !wanted.iter().any(|(wanted, _)| *wanted == role) {
                changed |= self.take(at, &key(shape, role), place);
            }
        }
        for (role, wanted) in wanted {
            let element = key(shape, role);
            if self.normals(at, &element, place).find_map(selection).as_ref() == Some(&wanted) {
                continue;
            }
            // The names are those of resources and hold no quotes, so the expression can be written.
            let text = |prefix: &str| wanted.write(prefix).unwrap_or_default();
            self.put(at, &element, place, &|prefix| Element::new(prefix, EXPRESSION, &[("value", &text(prefix))]));
            changed = true;
        }
        Ok(changed)
    }

    /// The entries that say `needs`, those of the resources that are needed first.
    fn entries_for(&self, at: usize, shape: (u32, u32), needs: &Needs, responsible: &[u32]) -> Result<Vec<(u32, Selection)>, Problem> {
        judge(needs)?;
        let of: Vec<Need> = needs.of.iter().copied().filter(|need| need.quantity > 0).collect();
        let any = needs.how == How::Any && of.len() > 1;
        // What holds without entries of the scenario itself.
        let mut without = by_responsible(responsible);
        without.extend(self.roles(at, shape, false).into_iter().map(|(role, (needs, _))| (role, needs)));
        let mut entries: Vec<(u32, Vec<Need>)> = match of.first() {
            Some(first) if any => vec![(first.resource, of)],
            _ => of.into_iter().map(|need| (need.resource, vec![need])).collect(),
        };
        let wanted: BTreeSet<u32> = entries.iter().map(|(role, _)| *role).collect();
        let gone = without.iter().filter(|(role, needs)| !needs.is_empty() && !wanted.contains(*role));
        let gone: Vec<(u32, Vec<Need>)> = gone.map(|(role, _)| (*role, Vec::new())).collect();
        entries.retain(|(role, needs)| without.get(role) != Some(needs));
        entries.extend(gone);
        Ok(entries.into_iter().map(|(role, needs)| (role, expressed(role, &needs))).collect())
    }

    /// The resources that have an entry of the scenario `at` itself for their role on `shape`.
    fn own_roles(&self, at: usize, shape: (u32, u32)) -> Vec<u32> {
        let start = format!("{}.r", Key::Shape { page: shape.0, id: shape.1 });
        let names = self.scenarios.get(at).into_iter().flat_map(|scenario| scenario.named_from(&start));
        names
            .filter_map(|name| match Key::read(name)? {
                Key::Role { resource, .. } => Some(resource),
                _ => None,
            })
            .collect()
    }

    /// What the entries of the scenario `at` and of those it inherits from say of the roles on `shape`: for each role the first that is read. `own` says whether its own count.
    fn roles(&self, at: usize, shape: (u32, u32), own: bool) -> Roles {
        let mut roles = Roles::new();
        let read = |value: &Element| numbered(value, &Key::resource);
        for holder in self.chain(at) {
            let from = if holder == at { Origin::Own } else { Origin::Inherited };
            if from == Origin::Own && !own {
                continue;
            }
            for role in self.own_roles(holder, shape) {
                if !roles.contains_key(&role)
                    && let Some(needs) = self.normals(holder, &key(shape, role), Name::Needs.place()).find_map(read)
                {
                    roles.insert(role, (needs, from));
                }
            }
        }
        roles
    }
}

/// The key of a role on `shape`.
fn key(shape: (u32, u32), resource: u32) -> String {
    Key::Role { page: shape.0, id: shape.1, resource }.to_string()
}

/// One of each resource that Responsible names.
fn by_responsible(responsible: &[u32]) -> BTreeMap<u32, Vec<Need>> {
    responsible.iter().map(|resource| (*resource, vec![Need { resource: *resource, quantity: 1 }])).collect()
}

/// The alternatives of the selection `value`, those that need nothing left out. `None` when it is not read or has a name for which `number` has no resource of the drawing.
pub(crate) fn numbered(value: &Element, number: &dyn Fn(&str) -> Option<u32>) -> Option<Vec<Need>> {
    let needs = selection(value)?.choices.into_iter().map(|choice| Some(Need { resource: number(&choice.name)?, quantity: choice.quantity }));
    Some(needs.collect::<Option<Vec<Need>>>()?.into_iter().filter(|need| need.quantity > 0).collect())
}

/// What the roles of an activity need together: all of what each asks for alone, or any one of what a single role asks for.
pub(crate) fn together(roles: impl Iterator<Item = Vec<Need>>) -> Result<Needs, Why> {
    let mut asked: Vec<Vec<Need>> = roles.filter(|needs| !needs.is_empty()).collect();
    if asked.iter().any(|needs| needs.len() > 1) {
        return match (asked.len(), asked.pop()) {
            (1, Some(of)) => Ok(Needs { how: How::Any, of }),
            _ => Err(Why::Mixed),
        };
    }
    let mut all: BTreeMap<u32, u32> = BTreeMap::new();
    for need in asked.into_iter().flatten() {
        let quantity = all.entry(need.resource).or_insert(0);
        *quantity = quantity.saturating_add(need.quantity);
        if *quantity > MAX_QUANTITY {
            return Err(Why::Refused(Problem::Quantity));
        }
    }
    if all.len() > MAX_NEEDS_EACH {
        return Err(Why::Refused(Problem::TooManyNeeds));
    }
    Ok(Needs { how: How::All, of: all.into_iter().map(|(resource, quantity)| Need { resource, quantity }).collect() })
}

/// The selection on the role of `role` that asks for `needs`: for none of the resource when there are none.
fn expressed(role: u32, needs: &[Need]) -> Selection {
    let choice = |need: &Need| Choice { name: Key::Resource(need.resource).to_string(), quantity: need.quantity };
    match needs {
        [] => Selection { choices: vec![choice(&Need { resource: role, quantity: 0 })], any: false },
        needs => Selection { choices: needs.iter().map(choice).collect(), any: needs.len() > 1 },
    }
}

/// Refuses needs that break a rule.
pub(crate) fn judge(needs: &Needs) -> Result<(), Problem> {
    if needs.of.len() > MAX_NEEDS_EACH {
        return Err(Problem::TooManyNeeds);
    }
    let mut met = BTreeSet::new();
    for need in &needs.of {
        if need.quantity > MAX_QUANTITY {
            return Err(Problem::Quantity);
        }
        if !met.insert(need.resource) {
            return Err(Problem::Twice(need.resource));
        }
    }
    Ok(())
}
