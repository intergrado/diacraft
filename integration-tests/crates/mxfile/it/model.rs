//! The integration tests of `model`.

/// Connectors that draw.io draws as wide arrows and as pairs of lines.
pub(crate) mod connector_blocks {
    pub(crate) mod bends;
    pub(crate) mod cells;
    pub(crate) mod drawn;
    pub(crate) mod straight;
}
pub(crate) mod connector_ends;
pub(crate) mod edge_figures;
pub(crate) mod edge_hostile;
pub(crate) mod edge_looks;
pub(crate) mod edge_vectors;
/// The outlines of the shapes draw.io draws itself.
pub(crate) mod hidden_letters;
pub(crate) mod figures {
    pub(crate) mod corners;
    /// Where the ends of connectors lie on the shapes draw.io draws itself.
    pub(crate) mod ends {
        pub(crate) mod connectors;
        pub(crate) mod loops;
        pub(crate) mod messages;
        pub(crate) mod perimeters;
    }
    pub(crate) mod floor_plan;
    pub(crate) mod holders;
    pub(crate) mod kept;
    pub(crate) mod label_parts;
    pub(crate) mod labels;
    pub(crate) mod lanes;
    pub(crate) mod lengths;
    pub(crate) mod library_params;
    pub(crate) mod line_and_bars;
    pub(crate) mod mockup;
    /// The outline of one shape each.
    pub(crate) mod outlines {
        pub(crate) mod arrows;
        pub(crate) mod bracket;
        pub(crate) mod callout;
        pub(crate) mod cloud;
        pub(crate) mod cube;
        pub(crate) mod cylinder;
        pub(crate) mod folder;
        pub(crate) mod lifeline;
        pub(crate) mod module;
        pub(crate) mod uml_frame;
    }
    pub(crate) mod own_keep;
    pub(crate) mod own_shapes;
    pub(crate) mod report;
    pub(crate) mod rows;
    pub(crate) mod table_fill;
    pub(crate) mod turned;
}
pub(crate) mod group_order;
pub(crate) mod label_ends;
pub(crate) mod label_notice;
pub(crate) mod labels;
pub(crate) mod lane_titles;
pub(crate) mod layer_data;
pub(crate) mod library;
/// What a cell of draw.io looks like: cases read in its own viewer.
pub(crate) mod looks {
    pub(crate) mod folded;
    pub(crate) mod label_opacity;
    pub(crate) mod pen;
    pub(crate) mod sized_by_children;
}
pub(crate) mod mapping_hostile;
pub(crate) mod mapping_vectors;
pub(crate) mod memory_counted;
pub(crate) mod page_fields;
/// The fill and the line of a shape that came without them, and the dark fill of a stand-in.
pub(crate) mod paint {
    pub(crate) mod dark_fill;
    pub(crate) mod fill_marks;
    pub(crate) mod lane_colours;
    pub(crate) mod unpainted;
}
pub(crate) mod picture_looks;
pub(crate) mod picture_vectors;
pub(crate) mod props;
pub(crate) mod table_lines;
pub(crate) mod table_titles;
pub(crate) mod text_hostile;
pub(crate) mod text_vectors;
pub(crate) mod wrapper_data;
