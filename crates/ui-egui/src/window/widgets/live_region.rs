//! A live region: a node that shows nothing on the screen, whose words a screen reader says when they change.

use egui::accesskit::{Live, Rect, Role};
use egui::{Context, Id, Pos2};

/// Puts the live region `name` in this frame's tree of nodes, of one point in size at `corner`, with the words `said`. A screen reader says them when they are other words than the last
/// frame's, and after what it is saying (`Live::Polite`). With no words it says nothing. Called in every frame: a region that a frame leaves out says its words again when it is back.
///
/// The name is the node's author id, by which a test and a tool find it. Does nothing while no assistive technology asked for the tree.
pub(crate) fn live_region(ctx: &Context, name: &str, corner: Pos2, said: &str) {
    ctx.accesskit_node_builder(Id::unique(("live_region", name)), |node| {
        node.set_role(Role::Status);
        node.set_live(Live::Polite);
        node.set_author_id(name);
        let (x, y) = (f64::from(corner.x), f64::from(corner.y));
        node.set_bounds(Rect { x0: x, y0: y, x1: x + 1.0, y1: y + 1.0 });
        if !said.is_empty() {
            node.set_label(said);
        }
    });
}
