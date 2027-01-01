//! The session's clock and zone: the time a save writes into a file, and the time its fields and schedules tell. And its source of new sketch seeds, which reads the clock too.

mod sketch_seeds;

pub(crate) use sketch_seeds::SketchSeeds;

use diacraft_doc::splitmix64;
use jiff::tz::TimeZone;

use super::Session;
use crate::local_time::{self, Now};

/// What a test pins of a session's clock and zone, where `None` reads the computer's, and the state of its sketch seeds. No part of the document: an undo and a failed command leave it alone.
#[derive(Default)]
pub(super) struct SessionClock {
    /// Seconds since 1970 (UTC).
    now: Option<i64>,
    zone: Option<TimeZone>,
    /// What the next source of sketch seeds starts from, where a test pins it ([`Session::pin_sketch_seeds`]).
    pinned_seeds: Option<u64>,
    /// How many sources of seeds the session has made: part of what a source that is not pinned starts from.
    seed_sources: u64,
    /// Whether this is the copy a preview is drawn from, which gives no shape a new seed.
    keeps_seeds: bool,
}

impl Session {
    /// The new sketch seeds of one command, so that an Undo and a second try give another seed.
    pub(crate) fn sketch_seeds(&mut self) -> SketchSeeds {
        if self.clock.keeps_seeds {
            return SketchSeeds::keeping();
        }
        self.clock.seed_sources = self.clock.seed_sources.wrapping_add(1);
        let state = match self.clock.pinned_seeds {
            Some(pinned) => {
                // A pinned source moves on with each command, so that a second try gives another seed there too.
                self.clock.pinned_seeds = Some(splitmix64(pinned));
                pinned
            }
            None => sketch_seeds::chance(self.clock.seed_sources),
        };
        SketchSeeds::from_state(state)
    }

    /// Pins what the sketch seeds of the next command start from, for a test; `None` draws them at random again.
    pub fn pin_sketch_seeds(&mut self, state: Option<u64>) {
        self.clock.pinned_seeds = state;
    }

    /// Makes this a copy whose commands give no shape a new seed: the copy a preview is drawn from keeps each shape's wobble.
    pub(super) fn keep_sketch_seeds(&mut self) {
        self.clock.keeps_seeds = true;
    }

    /// Pins the clock every save reads the time from to `now`, in seconds since 1970 (`None` leaves the system's clock to be read again). The VSDX writer's modified time comes from the
    /// caller, so a test that compares two saves byte for byte pins it (NP12).
    pub fn pin_clock(&mut self, now: Option<i64>) {
        self.clock.now = now;
    }

    /// Pins the zone the session's fields and schedules tell their time in (`None` leaves it to [`Session::zone`]'s own choice).
    pub fn pin_zone(&mut self, zone: Option<TimeZone>) {
        self.clock.zone = zone;
    }

    /// The time a save writes into a file that has one: the pinned clock's ([`Session::pin_clock`]), else the system's, in seconds since 1970. `None` if the system's clock is before 1970 or too
    /// far on.
    pub fn now(&self) -> Option<i64> {
        self.clock.now.or_else(|| {
            let elapsed = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).ok()?;
            i64::try_from(elapsed.as_secs()).ok()
        })
    }

    /// The zone the session's fields and schedules tell their time in: the pinned one ([`Session::pin_zone`]), else UTC for a pinned clock, so that a test's bytes do not depend on the
    /// machine, else the computer's ([`crate::local_time::zone`]).
    pub fn zone(&self) -> TimeZone {
        match (&self.clock.zone, self.clock.now) {
            (Some(zone), _) => zone.clone(),
            (None, Some(_)) => TimeZone::UTC,
            (None, None) => crate::local_time::zone(),
        }
    }

    /// The session's moment with the offset of its zone at that moment; `None` with no clock.
    pub fn local_now(&self) -> Option<Now> {
        let unix = self.now()?;
        let zone = self.zone();
        Some(Now { unix, utc_offset: local_time::offset_at(&zone, unix), zone })
    }

    /// Gives this working copy the time of `of`, held still, and its zone: what the copy's fields are worked out by.
    pub(crate) fn pin_clock_of(&mut self, of: &Session) {
        self.clock = SessionClock { now: of.now(), zone: Some(of.zone()), ..SessionClock::default() };
    }
}
