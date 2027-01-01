//! What the reader tells the person it did not keep: the classes, each with a count and the first cases.

pub use notes::{CASES_KEPT, Noted};

use diacraft_container::notes;

/// The classes, in the order its table has them, and after them those of the technical details and.
pub mod class {
    pub const NOT_DEPICTED: &str = "bpmn_not_depicted";
    pub const DI_UNRESOLVED: &str = "bpmn_di_unresolved";
    pub const DEPICTED_TWICE: &str = "bpmn_depicted_twice";
    pub const BOUNDS_INVALID: &str = "bpmn_bounds_invalid";
    /// The bounds of a name that cannot be meant, which the name is not put at.
    pub const LABEL_PLACE_LEFT: &str = "bpmn_label_place_left";
    pub const EDGE_PATH_INVALID: &str = "bpmn_edge_path_invalid";
    pub const UNITS_USED: &str = "bpmn_units_used";
    pub const RESOLUTION_IGNORED: &str = "bpmn_resolution_ignored";
    pub const DIAGRAMS_DROPPED: &str = "bpmn_diagrams_dropped";
    pub const LAYOUT_MADE: &str = "bpmn_layout_made";
    pub const LAYOUT_REFUSED: &str = "bpmn_layout_refused";
    pub const SUBPROCESS_CONTENT_HIDDEN: &str = "bpmn_subprocess_content_hidden";
    pub const BOUNDARY_UNATTACHED: &str = "bpmn_boundary_unattached";
    pub const EVENT_DEFINITION_UNSUPPORTED: &str = "bpmn_event_definition_unsupported";
    pub const LANE_NESTING_FLATTENED: &str = "bpmn_lane_nesting_flattened";
    pub const LANE_SETS_EXTRA: &str = "bpmn_lane_sets_extra";
    pub const POOL_ADDED: &str = "bpmn_pool_added";
    pub const EXPRESSION_NOT_KEPT: &str = "bpmn_expression_not_kept";
    pub const MESSAGE_DECORATOR_DROPPED: &str = "bpmn_message_decorator_dropped";
    pub const DATA_ASSOCIATION_EXTRA_SOURCES: &str = "bpmn_data_association_extra_sources";
    pub const END_UNGLUED: &str = "bpmn_end_unglued";
    pub const REFERENCE_UNRESOLVED: &str = "bpmn_reference_unresolved";
    pub const ID_REPEATED: &str = "bpmn_id_repeated";
    pub const IMPORT_IGNORED: &str = "bpmn_import_ignored";
    pub const EXTENSION_IGNORED: &str = "bpmn_extension_ignored";
    pub const SETTINGS_KEPT: &str = "bpmn_settings_kept";
    pub const SETTINGS_TOO_LARGE: &str = "bpmn_settings_too_large";
    pub const SETTINGS_NAMES: &str = "bpmn_settings_names";
    pub const ELEMENT_UNSUPPORTED: &str = "bpmn_element_unsupported";
    pub const NOT_CARRIED: &str = "bpmn_not_carried";
    pub const TEXT_CUT: &str = "bpmn_text_cut";
    pub const DETAILS_LEFT_OUT: &str = "bpmn_details_left_out";
    /// The scenarios of a simulation that the drawing has from the file, by their names. The reader counts none of this class and the next two: what it reads is put into the
    /// drawing by its caller.
    pub const SCENARIOS_READ: &str = "bpsim_scenarios_read";
    pub const SIMULATION_NOT_CARRIED: &str = "bpsim_not_carried";
    pub const SIMULATION_UNREAD: &str = "bpsim_kept_unread";
    /// The `BPSimData` that are not taken, by the reason.
    pub const SIMULATION_REFUSED: &str = "bpsim_refused";
    pub const DETAILS_KEPT: &str = "bpmn_details_kept";

    /// Every class, in the order the card says them. The details that are kept are no loss, and most files have some, so they stand last.
    pub const ALL: [&str; 37] = [
        NOT_DEPICTED,
        DI_UNRESOLVED,
        DEPICTED_TWICE,
        BOUNDS_INVALID,
        LABEL_PLACE_LEFT,
        EDGE_PATH_INVALID,
        UNITS_USED,
        RESOLUTION_IGNORED,
        DIAGRAMS_DROPPED,
        LAYOUT_MADE,
        LAYOUT_REFUSED,
        SUBPROCESS_CONTENT_HIDDEN,
        BOUNDARY_UNATTACHED,
        EVENT_DEFINITION_UNSUPPORTED,
        LANE_NESTING_FLATTENED,
        LANE_SETS_EXTRA,
        POOL_ADDED,
        EXPRESSION_NOT_KEPT,
        MESSAGE_DECORATOR_DROPPED,
        DATA_ASSOCIATION_EXTRA_SOURCES,
        END_UNGLUED,
        REFERENCE_UNRESOLVED,
        ID_REPEATED,
        IMPORT_IGNORED,
        EXTENSION_IGNORED,
        SETTINGS_KEPT,
        SETTINGS_TOO_LARGE,
        SETTINGS_NAMES,
        ELEMENT_UNSUPPORTED,
        NOT_CARRIED,
        TEXT_CUT,
        DETAILS_LEFT_OUT,
        SCENARIOS_READ,
        SIMULATION_NOT_CARRIED,
        SIMULATION_UNREAD,
        SIMULATION_REFUSED,
        DETAILS_KEPT,
    ];
}

/// The classes that only an XPDL file has, in the order of the table.
pub mod xpdl_class {
    pub const VERSION_READ: &str = "xpdl_version_read";
    pub const UNITS_USED: &str = "xpdl_units_used";
    pub const PLACES_READ: &str = "xpdl_places_read";
    pub const PLACE_MADE: &str = "xpdl_place_made";
    pub const PATH_LEFT_OUT: &str = "xpdl_path_left_out";
    pub const END_BY_PATH: &str = "xpdl_end_by_path";
    pub const NOT_SHOWN: &str = "xpdl_not_shown";
    /// A data input or output without a name at the corner of the page, which the program that wrote it did not draw.
    pub const DATA_NOT_PLACED: &str = "xpdl_data_not_placed";
    /// A line to such a data symbol that has no path of its own.
    pub const LINE_NOT_PLACED: &str = "xpdl_line_not_placed";
    pub const TOOLS_LEFT_OUT: &str = "xpdl_tools_left_out";
    pub const TASK_KIND_UNSUPPORTED: &str = "xpdl_task_kind_unsupported";
    pub const SPLIT_NOT_SHOWN: &str = "xpdl_split_not_shown";
    pub const FLOW_KIND_PLAIN: &str = "xpdl_flow_kind_plain";
    pub const DETAILS_LEFT_OUT: &str = "xpdl_details_left_out";
    pub const EXTENDED_LEFT_OUT: &str = "xpdl_extended_left_out";
    pub const NOTHING_TO_DRAW: &str = "xpdl_nothing_to_draw";

    /// Every class, in the order the card says them, after those of [`class`](super::class).
    pub const ALL: [&str; 16] = [
        VERSION_READ,
        UNITS_USED,
        PLACES_READ,
        PLACE_MADE,
        PATH_LEFT_OUT,
        END_BY_PATH,
        NOT_SHOWN,
        DATA_NOT_PLACED,
        LINE_NOT_PLACED,
        TOOLS_LEFT_OUT,
        TASK_KIND_UNSUPPORTED,
        SPLIT_NOT_SHOWN,
        FLOW_KIND_PLAIN,
        DETAILS_LEFT_OUT,
        EXTENDED_LEFT_OUT,
        NOTHING_TO_DRAW,
    ];
}

/// The classes of a process model, as the notes list them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classes;

/// What was not kept of a process model.
pub type Notes = notes::Notes<Classes>;

impl notes::Classes for Classes {
    const ALL: &'static [&'static str] = &every();
    const INVALID: &'static str = class::BOUNDS_INVALID;

    fn cases_kept(class: &str) -> usize {
        // The kinds of detail are told whole: there are no more than this many.
        if class == xpdl_class::DETAILS_LEFT_OUT { 14 } else { CASES_KEPT }
    }

    fn case_chars(class: &str) -> usize {
        // A namespace is shown in 120 characters, and a reason is a clause.
        let long = [class::EXTENSION_IGNORED, class::SETTINGS_KEPT, class::SETTINGS_TOO_LARGE, class::SIMULATION_REFUSED];
        if long.contains(&class) { 120 } else { notes::CASE_CHARS }
    }
}

/// A case that names an element by its id and what of it is meant: `f2: targetRef`, or the word alone for an element with no id.
pub(crate) fn case(id: &str, word: &str) -> String {
    if id.is_empty() {
        return word.to_owned();
    }
    // No more of the id is kept, and one id may be told of as often as the file has parts of it.
    let end = id.char_indices().nth(notes::CASE_CHARS).map_or(id.len(), |(at, _)| at);
    format!("{}: {word}", id.get(..end).unwrap_or(id))
}

/// The case of a namespace. An empty one is none.
pub(crate) fn space_case(uri: &str) -> &str {
    if uri.is_empty() { "no namespace" } else { uri }
}

/// The classes of both formats, in the order the card says them.
const fn every() -> [&'static str; class::ALL.len() + xpdl_class::ALL.len()] {
    let mut all = [""; class::ALL.len() + xpdl_class::ALL.len()];
    let mut at = 0;
    while at < all.len() {
        all[at] = if at < class::ALL.len() { class::ALL[at] } else { xpdl_class::ALL[at - class::ALL.len()] };
        at += 1;
    }
    all
}
