//! The person's wish for less movement, as the system keeps it.

use std::sync::Arc;

use crate::app::DiacraftApp;

/// The person's wish for less movement, as the system keeps it. A window whose program asks nothing knows of no wish.
#[derive(Clone, Default)]
pub(crate) struct Wish(Option<Arc<Ask>>);

/// What the program asks its system: whether the person wants less movement. `None` while the system has not answered.
type Ask = dyn Fn() -> Option<bool> + Send + Sync;

impl Wish {
    pub(super) fn asked_with(ask: impl Fn() -> Option<bool> + Send + Sync + 'static) -> Wish {
        Wish(Some(Arc::new(ask)))
    }

    /// Whether the person wants less movement; `None` while that is not known, and then nothing glides.
    pub(super) fn less_movement(&self) -> Option<bool> {
        self.0.as_ref().map_or(Some(false), |ask| ask())
    }
}

impl DiacraftApp {
    /// Asks `ask` whether the person wants less movement, as the system keeps it, whenever something is about to glide: `None` while the system has not answered, and then nothing does.
    /// Without this the window knows of no such wish.
    #[must_use]
    pub fn with_less_movement(mut self, ask: impl Fn() -> Option<bool> + Send + Sync + 'static) -> DiacraftApp {
        self.ui.glide.wish = Wish::asked_with(ask);
        self
    }
}
