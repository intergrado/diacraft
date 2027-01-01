//! The routes that the release would give the connectors a drag pulls.

use std::collections::HashMap;
use std::time::Duration;

use diacraft_engine::draw::ConnectorPath;
use egui::Context;

use super::route_work::RouteWork;
use crate::canvas::preview_worker::PreviewWorker;
use crate::edit::geom::P;
use crate::window::clock::Clock;

/// The longest that the routes of one place of the pointer may take by the window's clock: on a thread of their own, where a line that comes later than this lies behind the hand, and on the window's own thread
/// (the web), which stands still meanwhile. Past it the lines of the drag are straight to its end.
const TOO_LONG: Duration = Duration::from_millis(100);
const TOO_LONG_INLINE: Duration = Duration::from_millis(8);

/// The routes that the release would give the connectors a drag pulls, worked out beside the window for the newest place of the pointer. One place is worked out at a time, so that the routes
/// of a drag never queue up.
#[derive(Default)]
pub(in crate::edit) struct Routes {
    worker: Option<PreviewWorker<RouteWork>>,
    /// The place that is being worked out: its serial, how far the pointer had gone, and when it was asked for.
    awaited: Option<(u64, P, Duration)>,
    /// The newest routes, and how far the pointer had gone for them.
    came: Option<(P, HashMap<u32, ConnectorPath>)>,
    are_too_slow: bool,
}

impl Routes {
    /// Takes the answer that has come, and asks for the routes with the pointer gone `by` where the newest are of another place. `inline` says that the window has no thread to give, and
    /// `make` says what is to be worked out.
    pub(super) fn update(&mut self, ctx: &Context, (clock, inline): (&Clock, bool), by: P, make: impl FnOnce() -> Option<RouteWork>) {
        self.take(clock, inline);
        if self.are_too_slow || self.awaited.is_some() || self.came.as_ref().is_some_and(|(of, _)| *of == by) {
            return;
        }
        let Some(work) = make() else { return };
        let worker = self.worker.get_or_insert_with(|| {
            let threaded = if inline { None } else { PreviewWorker::spawn(ctx.clone(), None) };
            threaded.unwrap_or_else(PreviewWorker::inline)
        });
        let asked = clock.now();
        self.awaited = Some((worker.submit(work), by, asked));
        // A worker on this thread has answered already.
        self.take(clock, inline);
    }

    fn take(&mut self, clock: &Clock, inline: bool) {
        let answers = self.worker.as_mut().map(PreviewWorker::poll).unwrap_or_default();
        for answer in answers {
            let Some((_, by, asked)) = self.awaited.take_if(|(serial, ..)| *serial == answer.serial) else { continue };
            match answer.made {
                Ok(routes) => {
                    self.are_too_slow = clock.now().saturating_sub(asked) > if inline { TOO_LONG_INLINE } else { TOO_LONG };
                    self.came = (!self.are_too_slow).then_some((by, routes));
                }
                // The drag goes on without them.
                Err(_) => (self.are_too_slow, self.came) = (true, None),
            }
        }
    }

    /// Whether routes are being worked out.
    pub(in crate::edit) fn are_awaited(&self) -> bool {
        self.awaited.is_some()
    }

    /// The newest route of connector `id`, and how far the pointer had gone for it.
    pub(super) fn of(&self, id: u32) -> Option<(P, &ConnectorPath)> {
        let (by, routes) = self.came.as_ref()?;
        Some((*by, routes.get(&id)?))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drags/look/routes/tests.rs"]
mod tests;
