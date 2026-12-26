//! The running instances of a run and the tokens that live in them.

use std::num::NonZeroU32;

use super::boundary::Stay;
use super::scope::Scope;
use super::slots::{Place, Slots, Turn};
use super::token::{Doing, Token};
use crate::ids::{FlowId, NodeId, ProcessId};
use crate::time::Ticks;

/// Instances and tokens, joined by links: each token names its instance, and each instance the first of its tokens.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Instances {
    scopes: Slots<Scope>,
    tokens: Slots<Token>,
    /// What some tokens keep at the activity that they are in.
    stays: Slots<Stay>,
    /// How many instances began.
    begun: u32,
}

impl Instances {
    /// Begins an instance of `process` for `case` at `now`, in which no token lives yet. `outer` waits outside for its end.
    pub(super) fn begin(&mut self, process: ProcessId, case: u32, now: Ticks, outer: Option<Place>) -> Option<Place> {
        // Each instance takes a token, and a run has far fewer of those than this counts.
        self.begun = self.begun.checked_add(1)?;
        let number = NonZeroU32::new(self.begun)?;
        self.scopes.put(Scope { process, case, began: now, outer, first: None, number })
    }

    /// Makes a token in the instance `scope`, on its way to `node`.
    pub(super) fn make(&mut self, scope: Place, node: NodeId) -> Option<Place> {
        let after = self.scopes.get(scope)?.first;
        let token = Token { node, scope, came: Ticks::ZERO, number: 0, doing: Doing::Comes(None), stay: None, before: None, after };
        let place = self.tokens.put(token)?;
        if let Some(next) = after.and_then(|after| self.tokens.get_mut(after)) {
            next.before = Some(place);
        }
        self.scopes.get_mut(scope)?.first = Some(place);
        Some(place)
    }

    /// Ends the token at `place`. When it was the last of its instance, that is complete and comes back.
    pub(super) fn end(&mut self, place: Place) -> Option<Scope> {
        self.drop_stay(place);
        let token = self.tokens.take(place)?;
        if let Some(after) = token.after.and_then(|after| self.tokens.get_mut(after)) {
            after.before = token.before;
        }
        if let Some(before) = token.before {
            self.tokens.get_mut(before)?.after = token.after;
            return None;
        }
        self.scopes.get_mut(token.scope)?.first = token.after;
        if token.after.is_none() { self.scopes.take(token.scope) } else { None }
    }

    /// Sends the token at `place` on its way to `node`, along `flow` if it goes by one. That begins a new visit, which comes back.
    pub(super) fn send(&mut self, place: Place, node: NodeId, flow: Option<FlowId>) -> Option<Turn> {
        let token = self.tokens.get_mut(place)?;
        token.node = node;
        token.doing = Doing::Comes(flow);
        self.tokens.renew(place);
        self.tokens.turn(place)
    }

    /// The visit that the token at `place` is on.
    pub(super) fn visit(&self, place: Place) -> Option<Turn> {
        self.tokens.turn(place)
    }

    /// Whether the token of `visit` is still on it, and has neither gone on nor ended.
    pub(super) fn is_on(&self, visit: Turn) -> bool {
        self.tokens.turn(visit.place) == Some(visit)
    }

    pub(super) fn token(&self, place: Place) -> Option<&Token> {
        self.tokens.get(place)
    }

    pub(super) fn token_mut(&mut self, place: Place) -> Option<&mut Token> {
        self.tokens.get_mut(place)
    }

    pub(super) fn scope(&self, place: Place) -> Option<&Scope> {
        self.scopes.get(place)
    }

    /// The case that the token at `place` belongs to.
    pub(super) fn case_of(&self, place: Place) -> Option<u32> {
        self.scopes.get(self.tokens.get(place)?.scope).map(|scope| scope.case)
    }

    /// What the token at `place` keeps at its activity, if it keeps anything.
    pub(super) fn stay(&self, place: Place) -> Option<&Stay> {
        self.stays.get(self.tokens.get(place)?.stay?)
    }

    /// The same, to be changed. It is made when there is none.
    pub(super) fn stay_mut(&mut self, place: Place) -> Option<&mut Stay> {
        let token = self.tokens.get_mut(place)?;
        if token.stay.is_none() {
            token.stay = self.stays.put(Stay::default());
        }
        self.stays.get_mut(token.stay?)
    }

    /// The token at `place` leaves its activity and keeps nothing.
    pub(super) fn drop_stay(&mut self, place: Place) {
        if let Some(stay) = self.tokens.get_mut(place).and_then(|token| token.stay.take()) {
            self.stays.take(stay);
        }
    }

    /// Every token that lives.
    pub(super) fn tokens(&self) -> impl Iterator<Item = &Token> {
        self.tokens.each()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/instances/tests.rs"]
mod tests;
