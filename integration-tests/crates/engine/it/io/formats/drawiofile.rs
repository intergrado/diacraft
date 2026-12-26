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
    pub(crate) mod edits;
    pub(crate) mod holders;
    pub(crate) mod labels;
    pub(crate) mod messages;
    pub(crate) mod report;
    pub(crate) mod round_trip;
}

/// The fill and the line of a shape that came without them.
pub(crate) mod paint {
    pub(crate) mod fill_after_open;
}

pub(crate) mod save {
    pub(crate) mod control_glue;
    pub(crate) mod direction_round_trip;
    pub(crate) mod drawio_save_hidden;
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
    pub(crate) mod whole_words;
}
