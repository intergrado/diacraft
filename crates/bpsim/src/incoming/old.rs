//! What version 1.0 says that 2.0 has no place for: the marks `kpi` and `sla` of a parameter, and the currency of a constant.

use super::Dropped;
use crate::names::Space;
use crate::schema::{EXTENSION, PROPERTIES, SCENARIO_PARAMETERS};
use crate::simulation::{Simulation, is_spent, is_value};
use crate::tree::{Element, Node};

/// The marks of a parameter.
const MARKS: [&str; 2] = ["kpi", "sla"];

/// The attribute of a constant that names its currency.
const CURRENCY: &str = "currencyUnit";

/// What was taken out of one entry, or out of the parameters of one scenario.
struct Stripped<'a> {
    /// The currency of the scenario.
    currency: &'a str,
    /// How often each of the two marks went.
    marks: [u64; 2],
    /// How many values of another currency went.
    values: u64,
}

impl<'a> Stripped<'a> {
    fn new(currency: &'a str) -> Stripped<'a> {
        Stripped { currency, marks: [0; 2], values: 0 }
    }

    /// Takes them out of the parameters of `group`. A parameter that holds nothing without a value that went goes too.
    fn group(&mut self, group: &mut Element) {
        group.children.retain_mut(|node| match node {
            Node::Element(parameter) if parameter.space == Space::Bpsim => self.parameter(parameter),
            _ => true,
        });
    }

    /// Takes them out of `parameter`. → whether that stays.
    fn parameter(&mut self, parameter: &mut Element) -> bool {
        for (mark, count) in MARKS.into_iter().zip(&mut self.marks) {
            *count = count.saturating_add(u64::from(parameter.remove_attr(mark)));
        }
        let before = parameter.children.len();
        parameter.children.retain_mut(|node| match node {
            Node::Element(value) if is_value(value) => settle(value, self.currency),
            _ => true,
        });
        let gone = before.saturating_sub(parameter.children.len());
        self.values = self.values.saturating_add(u64::try_from(gone).unwrap_or(u64::MAX));
        gone == 0 || !parameter.is_empty()
    }

    /// Adds what went to `dropped`, as values of `element`.
    fn tell(&self, element: &str, dropped: &mut Vec<Dropped>) {
        let marks = MARKS.into_iter().zip(self.marks);
        for (attribute, count) in marks.chain([(CURRENCY, self.values)]).filter(|(_, count)| *count > 0) {
            dropped.push(Dropped { element: element.to_owned(), attribute, count });
        }
    }
}

/// Takes them out of every scenario of `simulation`. A constant in the currency of its scenario says the same without the name of it, and one in another goes whole, for
/// DiaCraft converts no money. → what went.
pub(super) fn strip(simulation: &mut Simulation) -> Vec<Dropped> {
    let currencies: Vec<String> = (0..simulation.scenarios.len()).map(|at| simulation.currency(at)).collect();
    let mut dropped = Vec::new();
    for (scenario, currency) in simulation.scenarios.iter_mut().zip(&currencies) {
        let mut own = Stripped::new(currency);
        for parameters in scenario.elements_mut().filter(|el| el.is(SCENARIO_PARAMETERS)) {
            parameters.elements_mut().filter(|el| el.is(PROPERTIES)).for_each(|group| own.group(group));
            own.group(parameters);
        }
        own.tell(scenario.id(), &mut dropped);
        scenario.replace_entries(|mut entry| {
            let mut stripped = Stripped::new(currency);
            entry.children.retain_mut(|node| match node {
                Node::Element(group) if group.space == Space::Bpsim && !group.is(EXTENSION) => {
                    let before = stripped.values;
                    stripped.group(group);
                    stripped.values == before || !group.is_empty()
                }
                _ => true,
            });
            stripped.tell(entry.attr("elementRef").unwrap_or_default(), &mut dropped);
            (stripped.values == 0 || !is_spent(&entry)).then_some(entry)
        });
    }
    dropped
}

/// Takes the name of the currency out of `value`, which may be a distribution of constants. → whether it stays: it does not when any constant in it is in another currency than `currency`.
fn settle(value: &mut Element, currency: &str) -> bool {
    let mut open = vec![&*value];
    let mut named = false;
    while let Some(el) = open.pop() {
        if let Some(unit) = el.attr(CURRENCY).filter(|_| el.space == Space::Bpsim) {
            if !unit.is_empty() && unit != currency {
                return false;
            }
            named = true;
        }
        open.extend(el.elements());
    }
    let mut open = vec![value];
    while let Some(el) = open.pop().filter(|_| named) {
        if el.space == Space::Bpsim {
            el.remove_attr(CURRENCY);
        }
        open.extend(el.elements_mut());
    }
    true
}
