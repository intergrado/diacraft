//! The routes of a process, which are its gateways.

use super::front::Front;
use super::ids::{Home, Named};
use super::part::Part;
use super::steps::restriction;
use crate::error::Error;
use crate::model::{Gateway, Kind};
use crate::notes::{case, class};
use crate::raw::Origin;

/// The words of `GatewayType`, and of the `Type` of a `Split` or a `Join`.
const KINDS: [(&str, Gateway); 7] = [
    ("Exclusive", Gateway::Exclusive),
    ("XOR", Gateway::Exclusive),
    ("Parallel", Gateway::Parallel),
    ("AND", Gateway::Parallel),
    ("Inclusive", Gateway::Inclusive),
    ("OR", Gateway::Inclusive),
    ("Complex", Gateway::Complex),
];

/// The `Type` of a `Split` that waits for one of several events.
const BY_EVENT: &str = "XOREVENT";

/// Whether an exclusive gateway waits for an event, and does not decide by data.
const DECIDES: [(&str, bool); 2] = [("Data", false), ("Event", true)];

impl<'a> Front<'a> {
    /// Adds the step `part`, a gateway by its `route`. → its place in the list.
    pub(super) fn gateway(&mut self, part: &Part<'a>, route: &Part<'a>, home: Home) -> Result<usize, Error> {
        let kind = self.gateway_kind(part, route);
        let node = self.node(part, home, (Named::Step, Origin::Step), Kind::Gateway(kind))?;
        if kind == Gateway::Exclusive
            && let Some(node) = self.raw.nodes.get_mut(node)
        {
            node.has_marker = route.flag("MarkerVisible", false);
        }
        let id = part.word("Id").unwrap_or_default();
        for name in ["IncomingCondition", "OutgoingCondition"] {
            if route.word(name).is_some() || route.part(name).is_some_and(Part::says_something) {
                self.raw.notes.add(class::EXPRESSION_NOT_KEPT, &case(id, name));
            }
        }
        Ok(node)
    }

    fn gateway_kind(&mut self, part: &Part<'a>, route: &Part<'a>) -> Gateway {
        let split = restriction(part, "Split");
        let splits_by_event = split.is_some_and(|word| word.eq_ignore_ascii_case(BY_EVENT));
        // A route that names no kind has it from what it does with the flows.
        let kind = match split.or_else(|| restriction(part, "Join")) {
            _ if route.word("GatewayType").is_some() => self.choose(route, "GatewayType", &KINDS),
            Some(word) if !splits_by_event => self.meaning("Type", word, &KINDS),
            _ => None,
        };
        let decides = [self.choose(route, "ExclusiveType", &DECIDES), self.choose(route, "XORType", &DECIDES)];
        let by_event = splits_by_event || decides.contains(&Some(true));
        let starts = route.flag("Instantiate", false);
        match kind.unwrap_or(Gateway::Exclusive) {
            Gateway::Exclusive if by_event && starts => Gateway::ExclusiveEventStart,
            Gateway::Exclusive if by_event => Gateway::EventBased,
            Gateway::Parallel if starts && route.flag("ParallelEventBased", false) => Gateway::ParallelEventStart,
            kind => kind,
        }
    }
}
