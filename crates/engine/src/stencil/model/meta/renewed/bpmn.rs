//! BPMN's masters that write a new identity since 0.3.1.

/// **The BPMN masters renewed for 0.3.1**: the twelve whose rows follow their Shape Data (every menu row that says a kind
/// holds its tick as a formula, and two `User` rows of an activity follow its kind), and the Pool, whose name strip is half an inch wide. Each writes a new identity, and
/// none of before is kept. The Lane, which draws its multi-instance mark, is the fourteenth, and the Text Annotation, which points at a shape with a leader of its own
/// (M4), the fifteenth. The Data Object, whose name takes the theme's face and colour, is the sixteenth. `(master id, the ordinal of its series it writes)`, **in the order of the
/// ids**; the ordinals go in the stencil's order, those of the Pool, the Lane, the Text Annotation and the Data Object last.
///
/// **One identity for the whole of 0.3.1**: a later change of 0.3.1 to one of these masters keeps the identity given here, so that a drawing sees one change from 0.3.0. A master of the stencil
/// that is not listed takes one new ordinal, here, in the first change of 0.3.1 that touches it. The ordinals 1 to 75 of the series have been written, whether a list still names them or not, so
/// the next free one is 76.
pub(super) const BPMN: [(&str, u16); 16] = [
    ("bpmn.association", 70),
    ("bpmn.call-activity", 67),
    ("bpmn.data-association", 71),
    ("bpmn.data-object", 75),
    ("bpmn.end-event", 63),
    ("bpmn.expanded-sub-process", 66),
    ("bpmn.gateway", 61),
    ("bpmn.intermediate-event", 64),
    ("bpmn.lane", 73),
    ("bpmn.message-flow", 69),
    ("bpmn.pool", 72),
    ("bpmn.sequence-flow", 68),
    ("bpmn.start-event", 62),
    ("bpmn.sub-process", 65),
    ("bpmn.task", 60),
    ("bpmn.text-annotation", 74),
];
