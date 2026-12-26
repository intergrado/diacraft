//! Which shapes a format command takes of the shapes named.

/// Which shapes a walk takes of the shapes named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Reach {
    /// Every shape without members, to any depth ([`targets`](super::targets)).
    Leaves,
    /// The shapes without members, and every group that draws a figure of its own ([`targets_reached`](super::targets_reached)).
    Figures,
    /// The shapes without members, every group that draws a figure of its own, and every other visible group that holds an effect cell of its own ([`quick_targets`](super::quick_targets)).
    Quick,
    /// The shapes without members, and every group that shows words of its own ([`text_targets`](super::text_targets)).
    WithWords,
    /// **Every shape**, groups and shapes with no words among them ([`tab_targets`](super::tab_targets)).
    Every,
}
