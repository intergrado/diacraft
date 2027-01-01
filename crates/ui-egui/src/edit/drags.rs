//! A drag with the pointer or a finger, from the press to the release, and what it works with: where it lands by the engine's snap, along extension
//! lines and on guides; the net or loop of a selection by region; what a finger takes hold of; the members of a group and the shapes of a set it
//! moves.

pub mod snapping;

pub(crate) mod event_attach;
pub(super) mod extend;
pub(super) mod finger;
pub(super) mod gesture;
pub(super) mod group_drag;
pub(super) mod group_stretch;
pub(super) mod guides;
pub(crate) mod join_master;
pub(super) mod live_ends;
pub(super) mod look;
pub(super) mod marker_press;
pub(crate) mod moving_box;
pub(crate) mod phase_line;
pub(super) mod region;
pub(super) mod ruler_drag;
pub(super) mod ruler_zero;
pub(super) mod set_stretch;
pub(super) mod slanted_guides;
pub(crate) mod together;
