//! The open drawings that Import Rules From offers: which of them hold rule sets, and a clone of one drawing's sets as it stands now, with the changes
//! that are not saved. A parked drawing is read where it is and does not come to the front.

use diacraft_engine::doc::RuleSet;
use diacraft_engine::{EngineError, Result, Session};

use super::id::DrawingId;
use crate::app::DiacraftApp;

/// The most open drawings that the menu lists.
const MOST_OFFERED: usize = 50;

/// What a list of the drawings that offer rule sets was read of: the drawing in the window's fields, then each drawing with its generation and revision, in the order of the row.
pub(crate) type RulesStamps = (Option<DrawingId>, Vec<(DrawingId, u64, u64)>);

impl DiacraftApp {
    /// What [`DiacraftApp::drawings_offering_rules`] depends on: a change of any drawing, its place in the row or which one is in the window's fields moves it.
    pub(crate) fn rules_stamps(&self) -> RulesStamps {
        let stamps = self.drawings.order().ids().iter().map(|id| {
            let generation = self.drawings.parked(*id).map_or(self.ui.generation, |parked| parked.ui.generation);
            (*id, generation, self.session_of(*id).revision())
        });
        (self.drawings.held(), stamps.collect())
    }

    /// The open drawings, but the one in the window's fields, that hold a rule set to offer, in the order of the row.
    pub(crate) fn drawings_offering_rules(&self) -> Vec<DrawingId> {
        let others = self.drawings.order().ids().iter().copied().filter(|id| self.drawings.held() != Some(*id));
        others.filter(|id| offers_rules(self.session_of(*id))).take(MOST_OFFERED).collect()
    }

    /// A clone of the rule sets of the open drawing whose number `given` is, as `process.import_rules {from: "drawing:<id>"}` names it. The `Err` says in words why there are none to take.
    pub(crate) fn rule_sets_of_drawing(&self, given: &str) -> Result<Vec<RuleSet>> {
        let refused = |words: String| EngineError::Failed { cmd: "process.import_rules".to_owned(), msg: words };
        let number: u64 = given.parse().map_err(|_| {
            refused("`from` names an open drawing as drawing:<id>, with a number that the window's state lists under drawings".to_owned())
        })?;
        let id = self
            .drawings
            .open_with(number)
            .ok_or_else(|| refused(format!("No drawing {number} is open: the window's state lists them under drawings.")))?;
        if self.drawings.held() == Some(id) {
            return Err(refused(format!("Drawing {number} is the drawing that takes the rules: name another one.")));
        }
        let session = self.session_of(id);
        if session.drawing_is_stencil() {
            return Err(refused(format!("Drawing {number} is a stencil, which is no drawing to take rules from.")));
        }
        session.rule_sets_offered()
    }
}

/// Whether the drawing of `session` has a rule set to offer: a stencil has none, nor a drawing whose rules cannot be read, nor one whose sets are all hidden.
fn offers_rules(session: &Session) -> bool {
    !session.drawing_is_stencil()
        && session.drawing_document().is_some_and(|doc| !doc.holds_unread_rules() && doc.validation.rule_sets.iter().any(|set| !set.hidden()))
}
