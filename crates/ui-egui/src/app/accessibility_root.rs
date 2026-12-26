//! What assistive technology is told of the window itself, in every frame: its name, and the panes that opened and closed.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Names the root of the accessibility tree, the window, by the title the desktop was sent, and puts the live region of the panes in the tree. Assistive technology names the
    /// window by that node (on Linux the AT-SPI window's name, which a screen reader says and desktop tools match against the
    /// title bar's), and egui makes it afresh each pass with no name. Does nothing while no assistive technology asked for the tree.
    pub(super) fn tell_assistive_technology(&self, ctx: &egui::Context) {
        if let Some(title) = self.sent_title.as_deref() {
            ctx.accesskit_node_builder(egui::accesskit_root_id(), |node| node.set_label(title));
        }
        self.say_pane_news(ctx);
    }
}
