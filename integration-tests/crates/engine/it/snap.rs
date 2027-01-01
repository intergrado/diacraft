//! The integration tests of `snap`.

pub(crate) mod grid_look;
pub(crate) mod guides {
    pub(crate) mod any_angle;
    pub(crate) mod background;
    pub(crate) mod crossing_shapes;
    pub(crate) mod hidden;
    pub(crate) mod line_ends;
    pub(crate) mod lock;
    pub(crate) mod pin;
    pub(crate) mod point_ends;
    pub(crate) mod point_shapes;
    pub(crate) mod points;
    pub(crate) mod slanted_ends;
    pub(crate) mod turned;
}
pub(crate) mod lines {
    pub(crate) mod line_end;
}
pub(crate) mod snap;
pub(crate) mod snap_adoption;
pub(crate) mod snap_commands;
pub(crate) mod snap_container;
pub(crate) mod snap_drop_points;
pub(crate) mod snap_extensions;
pub(crate) mod snap_glue;
pub(crate) mod snap_guide_first;
pub(crate) mod snap_guide_point;
pub(crate) mod snap_hand_mutants;
pub(crate) mod snap_kept_reads;
pub(crate) mod snap_library_settings;
pub(crate) mod snap_many_outlines;
pub(crate) mod snap_nudge;
pub(crate) mod snap_page_drop;
pub(crate) mod snap_press;
pub(crate) mod snap_reads;
pub(crate) mod snap_repin;
pub(crate) mod snap_review_fixes;
pub(crate) mod snap_review_mutants;
pub(crate) mod snap_review_turned;
pub(crate) mod snap_review_words;
pub(crate) mod snap_strength;
pub(crate) mod snap_turned_sides;
