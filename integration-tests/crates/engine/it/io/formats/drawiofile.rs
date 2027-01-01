//! The integration tests of `io::formats::drawiofile`.

pub(crate) mod block_arrows;
pub(crate) mod connector_routes;
pub(crate) mod drawio_below_root;
pub(crate) mod drawio_colour_page;
pub(crate) mod drawio_container_members;
pub(crate) mod drawio_curves;
pub(crate) mod drawio_edge_glue;
pub(crate) mod drawio_embed;
pub(crate) mod drawio_empty_group;
pub(crate) mod drawio_hidden_letters;
pub(crate) mod drawio_label_line;
pub(crate) mod drawio_layer_data;
pub(crate) mod drawio_library;
pub(crate) mod drawio_library_cloud;
pub(crate) mod drawio_library_hidden;
pub(crate) mod drawio_open;
pub(crate) mod drawio_paste;
pub(crate) mod drawio_print_edits;
pub(crate) mod drawio_print_setup;
pub(crate) mod drawio_save_group_1d;
pub(crate) mod drawio_save_labels;
pub(crate) mod drawio_save_route;
pub(crate) mod drawio_save_shapes;
pub(crate) mod drawio_swimlane;
pub(crate) mod drawio_turned;
/// The words of draw.io's BPMN palette, opened and saved.
pub(crate) mod bpmn {
    pub(crate) mod data;
    pub(crate) mod words;
}

/// The shapes draw.io draws itself, opened and saved.
pub(crate) mod figures {
    pub(crate) mod by_name;
    pub(crate) mod connectors;
    pub(crate) mod cylinder;
    pub(crate) mod edits;
    pub(crate) mod floor_plan;
    pub(crate) mod holders;
    pub(crate) mod labels;
    pub(crate) mod line_and_bars;
    pub(crate) mod messages;
    pub(crate) mod mockup;
    pub(crate) mod more_shapes;
    pub(crate) mod report;
    pub(crate) mod round_trip;
}

/// Where connectors cross, opened and saved.
pub(crate) mod crossings {
    pub(crate) mod drawio_jumps;
}

/// The lines of the words of a label.
pub(crate) mod labels {
    mod line_heights;
}

/// The marks at the ends of a connector, opened and saved.
pub(crate) mod line_ends {
    pub(crate) mod drawio_diamond;
}

/// The fill and the line of a shape that came without them, and the dark fill of a stand-in.
pub(crate) mod paint {
    pub(crate) mod dark_fill;
    pub(crate) mod fill_after_open;
    pub(crate) mod table_fill;
}

pub(crate) mod save {
    pub(crate) mod control_glue;
    pub(crate) mod direction_round_trip;
    pub(crate) mod drawio_save_fill_marks;
    pub(crate) mod drawio_save_ground;
    pub(crate) mod drawio_save_hidden;
    pub(crate) mod drawio_save_kept;
    pub(crate) mod drawio_save_layout;
    pub(crate) mod drawio_save_reopen;
    pub(crate) mod drawio_save_tags;
    pub(crate) mod drawio_save_text;
    pub(crate) mod drawio_save_theme;
    pub(crate) mod drawio_write_losses;
    pub(crate) mod gradient_trans;
    pub(crate) mod group_line_glue;
    pub(crate) mod group_modes;
    pub(crate) mod honest_summary;
    pub(crate) mod kept_drawing;
    pub(crate) mod label_places;
    pub(crate) mod label_turned;
    pub(crate) mod library_params;
    pub(crate) mod memory;
    pub(crate) mod pen_strokes;
    pub(crate) mod see_through;
    pub(crate) mod top_align;
    pub(crate) mod whole_words;
}
