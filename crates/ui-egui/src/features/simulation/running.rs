//! A run of the process while it goes on and after it has ended.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::simulation::{Level, Prepared, Progress, Results, Run, TimeUnit};

use super::counters::Counters;
use super::counters::dots::{self, Dots};
use super::counters::pace::{self, Pace};
use super::portion::Portion;

/// How long the numbers of the status line stand before they are told anew.
const TOLD_FOR: Duration = Duration::from_millis(250);

/// A run of the process. It holds nothing of the drawing, so an edit does not reach it: it is told as old then.
pub(super) struct Running {
    /// What is run, and where in the drawing each part of it stands.
    pub prepared: Arc<Prepared>,
    pub run: Run,
    pub page: u32,
    pub level: Level,
    /// The name of the scenario; none when the values are those of the shapes alone.
    pub scenario: Option<String>,
    /// The id of that scenario, by which a command runs it again.
    pub scenario_id: Option<String>,
    /// The revision of the drawing it was made of.
    pub revision: u64,
    /// What came of it, once it has ended.
    pub results: Option<Arc<Results>>,
    /// The counts of each element, as last read.
    pub counters: Counters,
    /// The tokens that are on their way.
    pub dots: Dots,
    /// How the run is watched, as the person chose it.
    pub pace: Pace,
    /// While it is watched: the run's time that the watching has come to, in seconds, and when by the window's clock the last pass was.
    watched: Option<(f64, Duration)>,
    is_paused: bool,
    /// The numbers that the status line shows, and when they were told by the window's clock.
    told: (Progress, Duration),
}

impl Running {
    /// A run that has not taken a step, told of at `now`.
    pub(super) fn new(prepared: Prepared, run: Run, of: (u32, Level, u64), scenario: Option<String>, now: Duration) -> Running {
        let (page, level, revision) = of;
        let told = (run.progress(), now);
        let mut counters = Counters::default();
        counters.follow(&run, now);
        let (dots, pace) = (Dots::default(), Pace::default());
        Running {
            prepared: Arc::new(prepared),
            run,
            page,
            level,
            scenario,
            scenario_id: None,
            revision,
            results: None,
            counters,
            dots,
            pace,
            watched: None,
            is_paused: false,
            told,
        }
    }

    pub(super) fn has_ended(&self) -> bool {
        self.results.is_some()
    }

    pub(super) fn is_paused(&self) -> bool {
        self.is_paused && !self.has_ended()
    }

    pub(super) fn goes_on(&self) -> bool {
        !self.is_paused && !self.has_ended()
    }

    /// The numbers that the status line shows.
    pub(super) fn told(&self) -> &Progress {
        &self.told.0
    }

    /// Holds the run, or lets it go on.
    pub(super) fn hold(&mut self, is_paused: bool) {
        self.is_paused = is_paused;
        self.told.0 = self.run.progress();
        self.watched = None;
        self.counters.read(&self.run);
    }

    /// Ends the run where it is. Its results stand.
    pub(super) fn stop(&mut self) {
        if !self.has_ended() {
            self.run.stop();
            self.settle();
        }
    }

    /// Works through one portion of the run, until `is_over` says that the time of the pass is over. Watched, it goes no further than the pace has come to.
    /// The status line and the counts follow a few times a second.
    pub(super) fn pass(&mut self, portion: Portion, now: Duration, is_over: impl Fn() -> bool) {
        self.dots.expire(now);
        self.run.keep_moves(if self.pace.moves_dots() { dots::MOST } else { 0 });
        let has_ended = if let Some(rate) = self.pace.rate() {
            self.watch(rate, portion, now, is_over)
        } else {
            self.watched = None;
            self.work(portion, is_over)
        };
        if has_ended {
            self.settle();
            return;
        }
        self.counters.follow(&self.run, now);
        if now.saturating_sub(self.told.1) >= TOLD_FOR {
            self.told = (self.run.progress(), now);
        }
    }

    /// Works as fast as the portion allows, and says whether the run has ended.
    fn work(&mut self, portion: Portion, is_over: impl Fn() -> bool) -> bool {
        for _ in 0..portion.times {
            if self.run.step(portion.events).ended.is_some() {
                return true;
            }
            if is_over() {
                break;
            }
        }
        false
    }

    /// Works one event after another until the run's clock has come up to the watched time, and says whether the run has ended.
    fn watch(&mut self, rate: f64, portion: Portion, now: Duration, is_over: impl Fn() -> bool) -> bool {
        let mut progress = self.run.progress();
        let at = progress.at.in_unit(TimeUnit::Second);
        let (target, last) = self.watched.unwrap_or((at, now));
        let target = pace::came_to(target, rate, now.saturating_sub(last), at);
        self.watched = Some((target, now));
        let mut left = u64::from(portion.events) * u64::from(portion.times);
        while left > 0 && progress.at.in_unit(TimeUnit::Second) <= target {
            let before = progress.events;
            progress = self.run.step(1);
            self.dots.add(self.run.moves(), now);
            if progress.ended.is_some() {
                return true;
            }
            left = left.saturating_sub((progress.events - before).max(1));
            if is_over() {
                break;
            }
        }
        false
    }

    /// Takes the results of a run that has ended.
    fn settle(&mut self) {
        self.told.0 = self.run.progress();
        self.counters.read(&self.run);
        self.results = Some(Arc::new(self.run.results()));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/running/tests.rs"]
mod tests;
