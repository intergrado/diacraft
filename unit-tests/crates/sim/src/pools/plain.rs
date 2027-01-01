//! As they are said, one list of all who wait that is walked whole each time. It shares no code with the pools it is held against.

use std::collections::BTreeMap;

use crate::ids::Position;
use crate::pools::Ticket;
use crate::{How, NodeId, Scenario, Ticks};

pub(super) struct Plain<'a> {
    scenario: &'a Scenario,
    /// Who waits, in the order of asking, with what they stand in the queues for.
    waits: Vec<(Ticket, How, Units)>,
    /// Who works, with what they hold and from when on.
    works: BTreeMap<Ticket, (Units, Ticks)>,
    closed: bool,
    /// How long each resource was in use by work that is over, unit by unit.
    busy: Vec<u128>,
    /// How many units of each resource were taken.
    pub(super) uses: Vec<u64>,
}

/// So many units of a resource, by its place in the list.
type Units = Vec<(usize, u32)>;

impl<'a> Plain<'a> {
    pub(super) fn new(scenario: &'a Scenario) -> Self {
        let resources = scenario.resources.len();
        Self { scenario, waits: Vec::new(), works: BTreeMap::new(), closed: false, busy: vec![0; resources], uses: vec![0; resources] }
    }

    pub(super) fn in_use(&self, resource: usize) -> u32 {
        self.works.values().flat_map(|(units, _)| units).filter(|(of, _)| *of == resource).map(|(_, quantity)| quantity).sum()
    }

    fn quantity(&self, resource: usize) -> u32 {
        self.scenario.resources[resource].quantity
    }

    /// The queues that a token at `node` goes into, and for how many units.
    fn queues(&self, node: NodeId) -> Option<(How, Units)> {
        let needs = self.scenario.nodes[node.at()].needs.as_ref()?;
        let named = needs.of.iter().filter(|need| need.quantity > 0).map(|need| (need.resource.at(), need.quantity));
        let mut units: Units = Vec::new();
        for (resource, quantity) in named {
            if !units.iter().any(|(of, _)| *of == resource) {
                units.push((resource, quantity));
            } else if needs.how == How::All {
                units.iter_mut().filter(|(of, _)| *of == resource).for_each(|(_, sum)| *sum += quantity);
            }
        }
        let can: Units = units.iter().copied().filter(|(resource, quantity)| *quantity <= self.quantity(*resource)).collect();
        let units = if needs.how == How::Any && !can.is_empty() { can } else { units };
        (!units.is_empty()).then_some((needs.how, units))
    }

    /// What the one at `place` of those who wait can take now.
    fn can_take(&self, place: usize) -> Option<Units> {
        let (_, how, units) = &self.waits[place];
        let open = |(resource, quantity): &(usize, u32)| {
            let before = self.waits[..place].iter().any(|(.., others)| others.iter().any(|(other, _)| other == resource));
            !before && self.in_use(*resource) + quantity <= self.quantity(*resource)
        };
        match how {
            How::All => units.iter().all(open).then(|| units.clone()),
            How::Any => units.iter().copied().find(open).map(|one| vec![one]),
        }
    }

    /// Starts who asked first of those who can, and looks again, until none can.
    fn settle(&mut self, now: Ticks, starts: &mut Vec<Ticket>) {
        while let Some((place, units)) = (0..self.waits.len()).filter(|_| !self.closed).find_map(|place| Some((place, self.can_take(place)?))) {
            let (ticket, ..) = self.waits.remove(place);
            for (resource, quantity) in &units {
                self.uses[*resource] += u64::from(*quantity);
            }
            self.works.insert(ticket, (units, now));
            starts.push(ticket);
        }
    }

    pub(super) fn ask(&mut self, ticket: Ticket, node: NodeId, now: Ticks) -> bool {
        if self.closed {
            return false;
        }
        let Some((how, units)) = self.queues(node) else { return true };
        self.waits.push((ticket, how, units));
        let mut starts = Vec::new();
        self.settle(now, &mut starts);
        assert!(starts.is_empty() || starts == [ticket], "nobody else can start when one more asks");
        !starts.is_empty()
    }

    /// The token waits or works no more.
    pub(super) fn leave(&mut self, ticket: Ticket, now: Ticks) -> Vec<Ticket> {
        self.waits.retain(|(other, ..)| *other != ticket);
        if let Some((units, from)) = self.works.remove(&ticket) {
            for (resource, quantity) in units {
                self.busy[resource] += u128::from(quantity) * u128::from(now.0 - from.0);
            }
        }
        let mut starts = Vec::new();
        self.settle(now, &mut starts);
        starts
    }

    pub(super) fn close(&mut self) {
        self.closed = true;
    }

    /// How long `resource` was in use until `now`, by work that goes on too.
    pub(super) fn busy(&self, resource: usize, now: Ticks) -> u128 {
        let goes_on = self.works.values().flat_map(|(units, from)| units.iter().map(move |unit| (unit, from)));
        let of = goes_on.filter(|((of, _), _)| *of == resource);
        self.busy[resource] + of.map(|((_, quantity), from)| u128::from(*quantity) * u128::from(now.0 - from.0)).sum::<u128>()
    }
}
