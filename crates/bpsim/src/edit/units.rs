//! A scenario counts in another unit of time, and no value means anything else than before.

use diacraft_sim::TimeUnit;

use crate::error::Problem;
use crate::limits::MAX_COST;
use crate::names::prefixed;
use crate::schema::{CONTROL, COSTS, ENUMERATION, FLOATING, NUMERIC, POINT, SCENARIO_PARAMETERS, TIMES};
use crate::simulation::{Simulation, is_value, parameters};
use crate::tree::{Element, Node};
use crate::value::Name;
use crate::{number, unit};

impl Simulation {
    /// Whether every cost for a time unit stays within its bound when the scenario `at` counts in `to`.
    pub(super) fn unit_fits(&self, at: usize, to: TimeUnit) -> Result<(), Problem> {
        for (holder, new) in self.units_with(Some((at, to))).into_iter().enumerate() {
            let old = self.unit(holder);
            let Some(scenario) = self.scenarios.get(holder).filter(|_| old != new) else { continue };
            let costs = scenario.entries().flat_map(|(_, entry)| parameters(entry, Name::UnitCost.place())).flat_map(Element::elements);
            let too_high = |cost: f64| cost <= MAX_COST && unit::cost_for_each(cost, old, new) > MAX_COST;
            if costs.filter_map(constant).any(too_high) {
                return Err(Problem::Cost);
            }
        }
        Ok(())
    }

    /// Makes the scenario `at` count in `to`, and with it those that take their unit from it.
    pub(super) fn set_unit(&mut self, at: usize, to: TimeUnit) {
        let units = self.units_with(Some((at, to)));
        for (holder, new) in units.into_iter().enumerate() {
            let old = self.unit(holder);
            let Some(scenario) = self.scenarios.get_mut(holder).filter(|_| old != new) else { continue };
            let mut changed = false;
            scenario.replace_entries(|mut entry| {
                changed |= keep_meaning(&mut entry, old, new);
                Some(entry)
            });
            if let Some(own) = scenario.elements_mut().find(|el| el.is(SCENARIO_PARAMETERS)) {
                changed |= name_unit(own, old);
            }
            if changed {
                self.edited(holder);
            }
        }
    }
}

/// Gives every time of `entry` that names no unit the unit `old`, and makes every cost for a time unit one for `new`. → whether that changed anything.
pub(super) fn keep_meaning(entry: &mut Element, old: TimeUnit, new: TimeUnit) -> bool {
    let mut changed = false;
    for group in children(entry) {
        if group.is(TIMES) {
            changed |= name_unit(group, old);
        } else if group.is(CONTROL) {
            changed |= children(group).filter(|el| el.is(Name::Interval.place().1)).fold(false, |any, el| any | name_unit_in(el, old));
        } else if group.is(COSTS) {
            changed |= children(group).filter(|el| el.is(Name::UnitCost.place().1)).fold(false, |any, el| any | scale(el, old, new));
        }
    }
    changed
}

/// Gives the times of every parameter of `group` that name no unit the unit `old`.
pub(super) fn name_unit(group: &mut Element, old: TimeUnit) -> bool {
    children(group).fold(false, |any, parameter| any | name_unit_in(parameter, old))
}

/// Gives the times of `parameter` that name no unit the unit `old`, those in a list of values too.
fn name_unit_in(parameter: &mut Element, old: TimeUnit) -> bool {
    let mut changed = false;
    let mut open = vec![parameter];
    while let Some(el) = open.pop() {
        for value in children(el) {
            if value.is(ENUMERATION) {
                open.push(value);
            } else if takes_unit(value) && value.attr("timeUnit").is_none() {
                changed |= value.set_attr("timeUnit", unit::write(old));
            }
        }
    }
    changed
}

/// Makes every constant of `parameter`, a cost for `old`, one for `new`: those in a list and in the points of a distribution too.
fn scale(parameter: &mut Element, old: TimeUnit, new: TimeUnit) -> bool {
    let mut changed = false;
    let mut open = vec![parameter];
    while let Some(el) = open.pop() {
        for value in children(el) {
            let Some(cost) = constant(value) else {
                // Only what a value holds is a number of the cost: another program's element keeps its numbers.
                if is_value(value) || value.is(POINT) {
                    open.push(value);
                }
                continue;
            };
            let scaled = unit::cost_for_each(cost, old, new);
            if scaled != cost && scaled.is_finite() {
                value.name = prefixed(value.prefix(), if number::is_whole(scaled) { NUMERIC } else { FLOATING }).into();
                changed |= value.set_attr("value", &number::write(scaled));
            }
        }
    }
    changed
}

/// The elements directly in `el`, to change them.
fn children(el: &mut Element) -> impl Iterator<Item = &mut Element> {
    el.children.iter_mut().filter_map(|node| match node {
        Node::Element(el) => Some(el),
        Node::Other(_) => None,
    })
}

fn is_constant(value: &Element) -> bool {
    value.is(NUMERIC) || value.is(FLOATING)
}

/// Whether BPSim lets `value` name a unit of time.
fn takes_unit(value: &Element) -> bool {
    is_constant(value) || (is_value(value) && value.local().ends_with("Distribution"))
}

/// The number of a constant.
fn constant(value: &Element) -> Option<f64> {
    if is_constant(value) { value.attr("value").and_then(number::read) } else { None }
}
