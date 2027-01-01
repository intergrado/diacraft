//! What a reader tells the person it did not keep: the classes, each with a count and the first cases.

pub use notes::{CASES_KEPT, Noted};

use diacraft_container::notes;

/// The classes, in the order their tables have them.
pub mod class {
    pub const SUBGRAPHS_UNFRAMED: &str = "mermaid_subgraphs_unframed";
    pub const LINK_TO_SUBGRAPH_DROPPED: &str = "mermaid_link_to_subgraph_dropped";
    pub const SHAPE_APPROXIMATED: &str = "mermaid_shape_approximated";
    pub const ARROW_APPROXIMATED: &str = "mermaid_arrow_approximated";
    pub const STYLE_UNSUPPORTED: &str = "mermaid_style_unsupported";
    pub const COLOUR_UNKNOWN: &str = "mermaid_colour_unknown";
    pub const LABEL_MARKUP_AS_TEXT: &str = "mermaid_label_markup_as_text";
    pub const LABEL_FORMAT_DROPPED: &str = "mermaid_label_format_dropped";
    pub const ICON_AS_TEXT: &str = "mermaid_icon_as_text";
    pub const ENTITY_UNKNOWN: &str = "mermaid_entity_unknown";
    pub const LABEL_CUT: &str = "mermaid_label_cut";
    pub const METADATA_IGNORED: &str = "mermaid_metadata_ignored";
    pub const EDGE_OPTION_IGNORED: &str = "mermaid_edge_option_ignored";
    pub const DIRECTION_IGNORED: &str = "mermaid_direction_ignored";
    pub const CLICK_IGNORED: &str = "mermaid_click_ignored";
    pub const EXTERNAL_IGNORED: &str = "mermaid_external_ignored";
    pub const CONFIG_IGNORED: &str = "mermaid_config_ignored";
    pub const DIRECTIVE_IGNORED: &str = "mermaid_directive_ignored";
    pub const LAYOUT_REFUSED: &str = "mermaid_layout_refused";

    pub const PARTICIPANT_TYPE_IGNORED: &str = "mermaid_participant_type_ignored";
    pub const WRAP_IGNORED: &str = "mermaid_wrap_ignored";
    pub const ACTIVATION_IGNORED: &str = "mermaid_activation_ignored";
    pub const END_NOT_GLUED: &str = "mermaid_end_not_glued";
    pub const LIFETIME_IGNORED: &str = "mermaid_lifetime_ignored";
    pub const BOX_UNDRAWN: &str = "mermaid_box_undrawn";
    pub const HIGHLIGHT_UNDRAWN: &str = "mermaid_highlight_undrawn";
    pub const USED_AFTER_DESTROY: &str = "mermaid_used_after_destroy";

    pub const LABEL_NOT_TIED: &str = "mermaid_label_not_tied";
    pub const LOLLIPOP_APPROXIMATED: &str = "mermaid_lollipop_approximated";
    pub const NAMESPACES_UNFRAMED: &str = "mermaid_namespaces_unframed";
    pub const NOTE_IGNORED: &str = "mermaid_note_ignored";

    /// The classes a flowchart counts, in the order the card says them.
    pub const ALL: [&str; 19] = [
        SUBGRAPHS_UNFRAMED,
        LINK_TO_SUBGRAPH_DROPPED,
        SHAPE_APPROXIMATED,
        ARROW_APPROXIMATED,
        STYLE_UNSUPPORTED,
        COLOUR_UNKNOWN,
        LABEL_MARKUP_AS_TEXT,
        LABEL_FORMAT_DROPPED,
        ICON_AS_TEXT,
        ENTITY_UNKNOWN,
        LABEL_CUT,
        METADATA_IGNORED,
        EDGE_OPTION_IGNORED,
        DIRECTION_IGNORED,
        CLICK_IGNORED,
        EXTERNAL_IGNORED,
        CONFIG_IGNORED,
        DIRECTIVE_IGNORED,
        LAYOUT_REFUSED,
    ];

    /// The classes a sequence diagram adds to those, in the order the card says them.
    pub const SEQUENCE: [&str; 8] = [
        PARTICIPANT_TYPE_IGNORED,
        WRAP_IGNORED,
        ACTIVATION_IGNORED,
        END_NOT_GLUED,
        LIFETIME_IGNORED,
        BOX_UNDRAWN,
        HIGHLIGHT_UNDRAWN,
        USED_AFTER_DESTROY,
    ];

    /// The classes a class diagram adds to those of a flowchart, in the order the card says them.
    pub const CLASS_DIAGRAM: [&str; 4] = [LABEL_NOT_TIED, LOLLIPOP_APPROXIMATED, NAMESPACES_UNFRAMED, NOTE_IGNORED];
}

/// Every class of every diagram: those of the flowchart, then those the others add.
const EVERY: [&str; class::ALL.len() + class::SEQUENCE.len() + class::CLASS_DIAGRAM.len()] = {
    let mut all = [""; class::ALL.len() + class::SEQUENCE.len() + class::CLASS_DIAGRAM.len()];
    let mut at = 0;
    while at < all.len() {
        all[at] = if at < class::ALL.len() {
            class::ALL[at]
        } else if at < class::ALL.len() + class::SEQUENCE.len() {
            class::SEQUENCE[at - class::ALL.len()]
        } else {
            class::CLASS_DIAGRAM[at - class::ALL.len() - class::SEQUENCE.len()]
        };
        at += 1;
    }
    all
};

/// The classes of a Mermaid diagram, as the notes list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes;

/// What was not kept of a diagram.
pub type Notes = notes::Notes<Classes>;

impl notes::Classes for Classes {
    const ALL: &'static [&'static str] = &EVERY;
    const INVALID: &'static str = class::STYLE_UNSUPPORTED;
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/notes/tests.rs"]
mod tests;
