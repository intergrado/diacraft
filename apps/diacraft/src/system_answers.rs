//! What the window asks its system while it runs, and nothing else tells it: whether Scroll Lock is on, and whether the person wants less movement.

use diacraft_ui_egui::DiacraftApp;

use crate::{less_movement, scroll_lock};

/// `app` with this machine's answers. With Scroll Lock on, the arrow keys, Page Up and Page Down scroll (`scroll_lock.rs`). Nothing glides for a person whose system says that they want
/// less movement (`less_movement.rs`).
pub fn with_system_answers(app: DiacraftApp) -> DiacraftApp {
    app.with_scroll_lock(scroll_lock::system()).with_less_movement(less_movement::asker())
}
