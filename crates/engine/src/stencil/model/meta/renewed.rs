//! The masters that write a new identity: a master changed under its identity writes the next free ordinal of
//! its series, in its `BaseID` and its `UniqueID` ([`MasterSpec::written_identity`](super::MasterSpec::written_identity)), and keeps none of the old
//! one.
//!
//! Each table is `(master id, new ordinal)` **in the order of the ids**, and [`ordinal_of`] searches them. A descriptor keeps declaring its first
//! ordinal: it is the key the family's catalogue, extras and finisher tables are written under, so none of them moves. A drawing that holds a master
//! under its old identity keeps it, and a drop adds the new master beside it. An ordinal listed here is taken: no master may declare it (a test holds
//! this, and the whole list against the spec's). An identity of 0.2.8 or 0.3.0 that a row replaces goes to `former_identities.tsv`.

mod bpmn;
mod connector_words;
mod directions;
mod drawn;
mod edges;
mod figures;
mod filled;
mod filled_symbols;
mod menus;
mod no_objtype;
mod older;
mod on_paper;
mod redrawn;
mod resized;
mod resized_sites;
mod timelines;
mod words;

use bpmn::BPMN;
use connector_words::CONNECTOR_WORDS;
use directions::DIRECTIONS;
use drawn::DRAWN;
use edges::EDGES;
use figures::FIGURES;
use filled::FILLED;
use filled_symbols::FILLED_SYMBOLS;
use menus::MENUS;
use no_objtype::NO_OBJTYPE;
use older::OLDER;
use on_paper::ON_PAPER;
use redrawn::REDRAWN;
use resized::RESIZED;
use resized_sites::RESIZED_SITES;
use timelines::TIMELINES;
use words::WORDS;

/// The masters that changed under their identities, and the masters whose text block, sign fill or word colour changed: UML Activity's
/// Initial, Fork, Join and Final node, UML State's Initial and Final state, the TQM marks Fabrication, Move, Store and Inspection, Value Stream's
/// Sequenced pull ball, Transportation Shapes' Arrow sign, Information and Route number 1 and 2, Process Steps' two coloured chevrons, IDEF0's Node
/// and Decorative's three faces. `(master id, the ordinal of its series it writes)`.
const RENEWED: [(&str, u16); 126] = [
    ("arrows.bent", 36),
    ("arrows.down", 40),
    ("arrows.four-way", 43),
    ("arrows.left", 38),
    ("arrows.left-right", 41),
    ("arrows.right", 37),
    ("arrows.up", 39),
    ("arrows.up-down", 42),
    ("c4.boundary", 19),
    ("c4.component", 16),
    ("c4.container", 15),
    ("c4.database-container", 17),
    ("c4.deployment-node", 20),
    ("c4.infrastructure-node", 21),
    ("c4.key", 23),
    ("c4.person", 13),
    ("c4.queue-container", 18),
    ("c4.relationship", 24),
    ("c4.software-system", 14),
    ("c4.title", 22),
    ("chen.associative-entity", 17),
    ("chen.attribute", 14),
    ("chen.derived-attribute", 20),
    ("chen.entity", 12),
    ("chen.identifying-relationship", 18),
    ("chen.key-attribute", 15),
    ("chen.link", 21),
    ("chen.multivalued-attribute", 19),
    ("chen.relationship", 13),
    ("chen.total-participation", 22),
    ("chen.weak-entity", 16),
    ("computers.storage", 41),
    ("crows-foot.entity", 13),
    ("crows-foot.entity-with-keys", 15),
    ("crows-foot.many-to-many", 19),
    ("crows-foot.note", 16),
    ("crows-foot.note-link", 20),
    ("crows-foot.one-to-many", 18),
    ("crows-foot.one-to-one", 17),
    ("crows-foot.relationship", 14),
    ("data", 25),
    ("database", 30),
    ("decorative.burst", 28),
    ("decorative.frowning-face", 31),
    ("decorative.neutral-face", 30),
    ("decorative.smiling-face", 29),
    ("decorative.star-8", 27),
    ("delay", 36),
    ("display", 37),
    ("document", 26),
    ("gane-sarson.data-flow", 8),
    ("gane-sarson.data-store", 7),
    ("gane-sarson.interface", 5),
    ("gane-sarson.process", 6),
    ("idef0.node", 9),
    ("internal_storage", 35),
    ("manual_input", 32),
    ("manual_operation", 33),
    ("multiple_documents", 31),
    ("network.cloud", 39),
    ("network.comm-link", 38),
    ("network.internet", 41),
    ("network.link", 42),
    ("network.load-balancer", 40),
    ("network.modem", 37),
    ("off_page_reference", 29),
    ("on_page_reference", 28),
    ("or", 39),
    ("predefined_process", 27),
    ("preparation", 34),
    ("process-steps.chevron-step-colored", 32),
    ("process-steps.vertical-chevron-colored", 33),
    ("summing_junction", 38),
    ("terminator", 24),
    ("tqm.fabrication", 53),
    ("tqm.inspection", 56),
    ("tqm.move", 54),
    ("tqm.store", 55),
    ("transportation-shapes.arrow-sign", 30),
    ("transportation-shapes.information", 31),
    ("transportation-shapes.route-number-1", 32),
    ("transportation-shapes.route-number-2", 33),
    ("uml-activity.final-node", 19),
    ("uml-activity.fork-node", 17),
    ("uml-activity.initial-node", 16),
    ("uml-activity.join-node", 18),
    ("uml-class.aggregation", 27),
    ("uml-class.association", 25),
    ("uml-class.composition", 28),
    ("uml-class.data-type", 32),
    ("uml-class.dependency", 31),
    ("uml-class.directed-association", 26),
    ("uml-class.generalization", 29),
    ("uml-class.note", 24),
    ("uml-class.note-link", 34),
    ("uml-class.object", 33),
    ("uml-class.package", 23),
    ("uml-class.realization", 30),
    ("uml-sequence.activation", 22),
    ("uml-sequence.actor-lifeline", 21),
    ("uml-sequence.async-message", 24),
    ("uml-sequence.create-message", 32),
    ("uml-sequence.destruction", 28),
    ("uml-sequence.fragment", 27),
    ("uml-sequence.interaction-use", 30),
    ("uml-sequence.lifeline", 20),
    ("uml-sequence.message", 23),
    ("uml-sequence.note", 31),
    ("uml-sequence.note-link", 33),
    ("uml-sequence.operand-separator", 29),
    ("uml-sequence.reply-message", 25),
    ("uml-sequence.self-message", 26),
    ("uml-state.final-state", 10),
    ("uml-state.initial-state", 9),
    ("uml-usecase.actor", 11),
    ("uml-usecase.association", 14),
    ("uml-usecase.extend", 16),
    ("uml-usecase.generalization", 17),
    ("uml-usecase.include", 15),
    ("uml-usecase.note", 18),
    ("uml-usecase.note-link", 19),
    ("uml-usecase.subject", 13),
    ("uml-usecase.use-case", 12),
    ("value-stream.sequenced-pull-ball", 31),
    ("xfunc.separator", 9),
    ("xfunc.swimlane", 8),
];

/// UML Class's classifiers and their items take the quick-style cells, so each writes a new identity
/// and keeps none of the old. `(master id, the ordinal of its series it writes)`, **in the order of the ids**. The series' ordinals 35 to 41 are not
/// taken here: they are left to another change of this release. The three classifiers write 48 to 50 since their header grows with a name of several
/// lines; ordinals 42 to 44, which they wrote before, stay taken.
const RESTYLED: [(&str, u16); 5] =
    [("uml-class.class", 48), ("uml-class.enumeration", 49), ("uml-class.interface", 50), ("uml-class.member", 45), ("uml-class.separator", 46)];

/// The ordinal the master `id` writes, if it is one of the renewed masters.
pub(super) fn ordinal_of(id: &str) -> Option<u16> {
    let in_list =
        |list: &[(&str, u16)]| list.binary_search_by_key(&id, |(held, _)| held).ok().and_then(|at| list.get(at)).map(|(_, ordinal)| *ordinal);
    // The words of the routed masters changed last, so their numbers go first.
    in_list(&CONNECTOR_WORDS)
        .or_else(|| in_list(&MENUS))
        .or_else(|| in_list(DRAWN))
        .or_else(|| in_list(&EDGES))
        .or_else(|| in_list(&FIGURES))
        .or_else(|| in_list(&REDRAWN))
        .or_else(|| in_list(&BPMN))
        .or_else(|| in_list(&TIMELINES))
        .or_else(|| in_list(FILLED))
        .or_else(|| in_list(FILLED_SYMBOLS))
        .or_else(|| in_list(&RESTYLED))
        .or_else(|| in_list(&DIRECTIONS))
        .or_else(|| in_list(&NO_OBJTYPE))
        .or_else(|| in_list(&ON_PAPER))
        .or_else(|| in_list(&OLDER))
        .or_else(|| in_list(&RESIZED))
        .or_else(|| in_list(&RESIZED_SITES))
        .or_else(|| in_list(&RENEWED))
        .or_else(|| in_list(&WORDS))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/model/meta/renewed/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/model/meta/renewed/probes.rs"]
pub(crate) mod probes;
