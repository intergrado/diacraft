//! The integration tests of `draw::container`.

pub(crate) mod classifier_files;
pub(crate) mod classifier_header;
pub(crate) mod classifier_lists;
mod classifier_resize_cell;
pub(crate) mod container;
pub(crate) mod container_cycles;
pub(crate) mod container_files;
pub(crate) mod container_groups;
pub(crate) mod container_hostile;
pub(crate) mod container_locks;
pub(crate) mod container_more;
pub(crate) mod container_moves;
pub(crate) mod container_one_sided_lists;
pub(crate) mod container_order;
pub(crate) mod container_shared_members;
pub(crate) mod container_turns;
pub(crate) mod cr_containers;
pub(crate) mod crows_foot_lists;
pub(crate) mod document_marks;
pub(crate) mod flow_ties;
pub(crate) mod lane_marks;
pub(crate) mod lanes;
pub(crate) mod list_fixups;
mod list_turns;
pub(crate) mod pool_mark;

/// The sizes of containers, and which edit changes them.
mod sizes {
    mod drawings;
    mod drawio_frames;
    mod every_drawing;
    mod filed_boxes;
    mod moved_whole;
}
