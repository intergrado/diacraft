//! What stands on one element already, and what becomes of a detail beside what the writer says itself.

use std::collections::HashSet;

use super::detail::{Detail, What};
use super::fitting::TYPE;
use crate::schema::{Child, element};
use crate::several::is_several;
use crate::write::gateway::direction;
use crate::write::settings::Visit;

const TAKEN: Verdict = Verdict::Take { own: None, says: None };

/// What becomes of a detail beside what the writer says itself.
pub(super) enum Verdict {
    /// The drawing says it, or says what makes it nothing.
    Silent,
    /// It has no place, and its holder is told.
    Out,
    Take {
        /// What the writer says, when the detail is left out if that is something else.
        own: Option<String>,
        /// The word that is written for its value.
        says: Option<&'static str>,
    },
}

/// What stands on one element already, the details that were taken among it.
pub(super) struct Beside<'v> {
    visit: &'v Visit,
    /// The places among its children that are taken by the writer, and those that are taken by a detail.
    own: HashSet<usize>,
    kept: HashSet<usize>,
    flows: (usize, usize),
}

impl<'v> Beside<'v> {
    /// What stands on the element that `visit` is, into which the first of `flows` sequence flows come and from which the second go out.
    pub(super) fn of(visit: &'v Visit, flows: (usize, usize)) -> Beside<'v> {
        let element = element(visit.local());
        let local = |name: &&'static str| name.split_once(':').map_or(*name, |(_, local)| local);
        Beside { visit, own: visit.children.iter().filter_map(|name| Some(element?.child(local(name))?.0)).collect(), kept: HashSet::new(), flows }
    }

    /// What becomes of `detail`, which may stand on such an element.
    pub(super) fn verdict(&mut self, detail: &Detail<'_>) -> Verdict {
        match detail.what {
            What::Attribute { name, value, .. } => self.attribute(name, value),
            What::Child { el, at, place, .. } => self.child(el.local(), at, place),
        }
    }

    fn attribute(&self, name: &'static str, value: &str) -> Verdict {
        let own = |name: &str| self.visit.attributes.iter().find(|(own, _)| *own == name).map(|(_, says)| says);
        if name == "gatewayDirection" {
            let (incoming, outgoing) = self.flows;
            return direction(value, incoming, outgoing).map_or(Verdict::Silent, |word| Verdict::Take { own: None, says: Some(word) });
        }
        // An expression that names its language is a formal one.
        if name == TYPE && own("language").is_some() {
            return Verdict::Out;
        }
        // Of these the file says more than the drawing. What else the writer says is what the drawing does. A pool that got the mark is not of one any more.
        let says_more = matches!(name, "isExecutable" | "name" | TYPE) || name == "maximum" && is_several(value);
        let gives_way = says_more && self.visit.local() != "laneSet";
        match own(name) {
            // The page that the activity leads to says what is called.
            Some(_) if name == "calledElement" => Verdict::Silent,
            Some(says) if !gives_way => Verdict::Take { own: Some(says.clone()), says: None },
            _ => TAKEN,
        }
    }

    fn child(&mut self, name: &str, at: usize, place: &Child) -> Verdict {
        let gives_way = match name {
            // The richer form of what the drawing says stands for the writer's own, and so does the condition that the schema asks for.
            "condition" | "documentation" | "script" | "text" => true,
            // The ends of a data association are looked at together, and what an activity or an event has for its data gets what the writer makes for it.
            "inputSet" | "outputSet" | "sourceRef" | "targetRef" => true,
            "ioSpecification" => self.visit.local() != "process",
            _ => false,
        };
        let is_free = place.is_many || (gives_way || !self.own.contains(&at)) && self.kept.insert(at);
        if is_free { TAKEN } else { Verdict::Out }
    }
}
