//! What a scenario holds and a run does not use, named so that a person can find it.

use std::collections::BTreeMap;

use super::{AVAILABILITY, Simulation, is_said, is_value, normal};
use crate::key::Key;
use crate::schema::{EXTENSION, PROPERTIES};
use crate::selection::Selection;
use crate::tree::Element;
use crate::value::{Name, Value, Why, truth};

/// A value that is kept unread.
#[derive(Clone, Debug, PartialEq)]
pub struct Unread {
    /// The element its entry names.
    pub element: String,
    /// BPSim's name of the parameter.
    pub parameter: String,
    pub why: Why,
}

/// The roles of one activity that ask for something in a form that is read, and whether one of them has alternatives.
#[derive(Default)]
struct Roles<'a> {
    elements: Vec<&'a str>,
    any: bool,
}

impl Simulation {
    /// The values of the scenario itself that a run does not use, in the order of the data. Requests, properties, calendars and extensions are no values: [`Simulation::kept`] has them.
    pub fn unread(&self, scenario: &str) -> Vec<Unread> {
        let Some(at) = self.find(scenario) else { return Vec::new() };
        let mut found = Vec::new();
        let mut activities: BTreeMap<(u32, u32), Roles<'_>> = BTreeMap::new();
        for (element, entry) in self.scenarios.get(at).into_iter().flat_map(|scenario| scenario.entries()) {
            let role = Key::read(element);
            for group in entry.elements().filter(|group| !group.is(PROPERTIES) && !group.is(EXTENSION)) {
                for parameter in group.elements().filter(|parameter| is_said(parameter)) {
                    let note = |why| Unread { element: element.to_owned(), parameter: parameter.local().to_owned(), why };
                    found.extend(self.unread_in(at, group, parameter, role).into_iter().map(note));
                    if let (Some(Key::Role { page, id, .. }), Some(Name::Needs)) = (role, Name::at(group.local(), parameter.local()))
                        && let Some(selection) = normal(parameter).and_then(selection)
                    {
                        // A role that needs nothing goes with any other.
                        let asked = selection.choices.iter().filter(|choice| choice.quantity > 0).count();
                        if asked > 0 {
                            let roles = activities.entry((page, id)).or_default();
                            roles.elements.push(element);
                            roles.any |= asked > 1;
                        }
                    }
                }
            }
        }
        for roles in activities.into_values().filter(|roles| roles.any && roles.elements.len() > 1) {
            let note = |element: &str| Unread { element: element.to_owned(), parameter: "Selection".to_owned(), why: Why::Mixed };
            found.extend(roles.elements.into_iter().map(note));
        }
        found
    }

    /// Why each value of `parameter` that is not used is not.
    fn unread_in(&self, at: usize, group: &Element, parameter: &Element, role: Option<Key>) -> Vec<Why> {
        let name = Name::at(group.local(), parameter.local());
        let availability = group.is(AVAILABILITY.0) && parameter.is(AVAILABILITY.1);
        let mut first = true;
        let mut found = Vec::new();
        for value in parameter.elements().filter(|value| is_said(value)) {
            let is_used = name.is_some() || availability;
            if value.attr("validFor").is_some() {
                found.push(if is_used { Why::Calendar } else { Why::Unused });
                continue;
            }
            // An element of a kind that is no value of BPSim's, such as one of a later version, is no value that the first one could be taken for.
            if !is_value(value) {
                found.push(if is_used { Why::Kind } else { Why::Unused });
                continue;
            }
            let is_first = std::mem::replace(&mut first, false);
            found.extend(match name {
                None if !availability => Some(Why::Unused),
                _ if !is_first => Some(Why::Second),
                None => truth(value).is_none().then_some(Why::Kind),
                Some(Name::Needs) => unread_selection(value, role),
                Some(name) => Value::read(name, value, self.unit(at)).err(),
            });
        }
        found
    }
}

/// The selection that `value` is, `None` for every other expression.
pub(crate) fn selection(value: &Element) -> Option<Selection> {
    if !value.is(crate::schema::EXPRESSION) || value.unread {
        return None;
    }
    value.attr("value").and_then(Selection::read)
}

/// Why the selection `value` is not read. On a role of a drawing it has to name resources of a drawing.
fn unread_selection(value: &Element, role: Option<Key>) -> Option<Why> {
    let Some(selection) = selection(value) else { return Some(Why::Expression) };
    let strange = matches!(role, Some(Key::Role { .. })) && selection.choices.iter().any(|choice| Key::resource(&choice.name).is_none());
    strange.then_some(Why::Resource)
}
