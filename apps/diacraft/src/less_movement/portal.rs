//! The person's wish for less motion as the desktop portal of Linux tells it: `reduced-motion` of `org.freedesktop.appearance`, 1 for less motion.
//!
//! The question goes to the session bus once, on a thread of its own, when the window is made. The window does not wait for it. The answer is asked for by [`Asked::wish`]: not known for
//! [`PATIENCE`] at the most, and no wish where none has come by then, or where the portal is missing, older than the key, or fails.

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

/// How long an answer is waited for.
const PATIENCE: Duration = Duration::from_secs(2);

/// A question to the portal and what has come of it.
pub(super) struct Asked {
    since: Instant,
    answer: Arc<OnceLock<bool>>,
}

impl Asked {
    /// Asks with `ask` on a thread of its own. Where no thread can be had there is no answer.
    pub(super) fn with(ask: impl FnOnce() -> bool + Send + 'static) -> Asked {
        let answer = Arc::new(OnceLock::new());
        let told = Arc::clone(&answer);
        let started = std::thread::Builder::new().name("diacraft-motion".into()).spawn(move || {
            // Nobody else sets it.
            let _ = told.set(ask());
        });
        if let Err(error) = started {
            log::warn!("the desktop could not be asked about less motion: {error}");
        }
        Asked { since: Instant::now(), answer }
    }

    /// Whether the person wants less motion; `None` while the answer may still come.
    pub(super) fn wish(&self) -> Option<bool> {
        known(self.answer.get().copied(), self.since.elapsed())
    }
}

/// What is known after `waited` with `answer`.
fn known(answer: Option<bool>, waited: Duration) -> Option<bool> {
    answer.or((waited >= PATIENCE).then_some(false))
}

/// Asks the portal, and waits for its answer. An error is no wish: most desktops with an older portal have no such key.
#[cfg(target_os = "linux")]
pub(super) fn wants_less() -> bool {
    zbus::block_on(reduced_motion()).unwrap_or_else(|error| {
        log::debug!("the desktop portal tells nothing of less motion: {error}");
        false
    })
}

#[cfg(target_os = "linux")]
async fn reduced_motion() -> zbus::Result<bool> {
    let bus = zbus::connection::Builder::session().method_timeout(PATIENCE).build().await?;
    let (portal, path, settings) = ("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop", "org.freedesktop.portal.Settings");
    let reply = bus.call_method(Some(portal), path, Some(settings), "ReadOne", &("org.freedesktop.appearance", "reduced-motion")).await?;
    let body = reply.body();
    let value: zbus::wire::OwnedVariant = body.deserialize()?;
    Ok(value.downcast_ref::<u32>().is_ok_and(|motion| motion == 1))
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/less_movement/portal/tests.rs"]
mod tests;
