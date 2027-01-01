//! What a master's tile shows.

use crate::app::DiacraftApp;
use crate::stencils::{Art, MasterInfo, PatternUse, drawn_in_code};

impl DiacraftApp {
    /// What a master's tile shows: its figure in code (a built-in master), the line it makes (a built-in line pattern of dashes and dots), its icon (a master of a
    /// stencil file that has one), its pictures, its own outline (read once), or a box.
    pub(crate) fn art_of(&mut self, ctx: &egui::Context, master: &MasterInfo) -> Art {
        if master.stencil.is_none()
            && let Some(base) = drawn_in_code(&master.id)
        {
            return Art::Icon(base);
        }
        if !self.read_for_tile(master) {
            return Art::Box(master.width, master.height);
        }
        if master.stencil.is_none()
            && master.pattern == Some(PatternUse::Line)
            && let Some(picture) = self.ui.stencils.line_arts.of(&master.id)
        {
            return Art::Line(picture);
        }
        let key = master.key();
        if !self.ui.stencils.icons.contains_key(&key) && (master.icon || self.shows_a_picture(master)) {
            let texture = self.icon_texture(ctx, master, &key).or_else(|| self.picture_texture(ctx, master, &key));
            let bytes = texture.as_ref().map_or(0, |t| t.size().into_iter().fold(4, usize::saturating_mul));
            self.ui.stencils.icons.insert(key.clone(), texture, bytes);
        }
        if let Some(Some(texture)) = self.ui.stencils.icons.get(&key) {
            return Art::Image(texture.id(), texture.size_vec2().into());
        }
        // A figure that cannot be read yet is drawn as a box for this frame, and asked for again in a later one.
        match self.outline_of(master) {
            Some(figure) => Art::Outline(figure),
            None => Art::Box(master.width, master.height),
        }
    }
}
