//! The integration tests of `draw::group`.

pub(crate) mod converted_copy;
pub(crate) mod dead_handles;
pub(crate) mod deep_walks;
pub(crate) mod deleted_part;
pub(crate) mod empty_group;
pub(crate) mod group;
pub(crate) mod group_behavior;
pub(crate) mod group_drawn;
pub(crate) mod group_drop;
pub(crate) mod group_flat;
pub(crate) mod group_frame;
pub(crate) mod group_geometry;
pub(crate) mod group_lines;
pub(crate) mod group_members;
pub(crate) mod group_obstacle;
pub(crate) mod group_shared;
pub(crate) mod group_size;
pub(crate) mod group_snap;
pub(crate) mod group_wire;
pub(crate) mod member_list;
pub(crate) mod member_ties;
pub(crate) mod metafile_convert;
pub(crate) mod metafile_convert_fuzzed;
pub(crate) mod metafile_convert_more;
pub(crate) mod stencil_picture;
/// The words of groups.
pub(crate) mod words {
    pub(crate) mod blocks_of_groups;
    pub(crate) mod words_of_groups;
}
/// Ungroup.
pub(crate) mod ungroup {
    pub(crate) mod ungroup_graphic;
    pub(crate) mod ungroup_own;
}
