//! What the status line, the status bar and a screen reader say of a run.
//!
//! Counts and times are the run's own: a token is one arrival, and the time is on the run's clock. At the first level every time is 0, so none is told.

use diacraft_engine::simulation::{Ended, Level, Limit, Progress, Ticks, TimeUnit, limits};
use diacraft_i18n::{filled, tl, tn};

use super::running::Running;

/// The units of time from the longest to the shortest.
const UNITS: [TimeUnit; 6] = [TimeUnit::Year, TimeUnit::Day, TimeUnit::Hour, TimeUnit::Minute, TimeUnit::Second, TimeUnit::Millisecond];

/// What stands between two things that the status line tells.
const BETWEEN: &str = " · ";

/// The words of the status line.
pub(super) fn status(run: Option<&Running>) -> String {
    let Some(run) = run else {
        // i18n: The status of the simulation of a process before its first run.
        return tl!("Not run yet.").to_owned();
    };
    end(run).unwrap_or_else(|| going(run))
}

/// How the run ended; none while it goes on.
pub(super) fn end(run: &Running) -> Option<String> {
    let progress = run.run.progress();
    ended(&progress, clock(run, &progress).as_deref())
}

fn ended(progress: &Progress, clock: Option<&str>) -> Option<String> {
    let how = match progress.ended? {
        Ended::Done => return Some(finished(progress, clock)),
        // i18n: A simulation of a process came to the end of the time that it was given.
        Ended::Duration => tl!("The simulation reached the end of its duration.").to_owned(),
        Ended::Stopped => tl!("The simulation was stopped.").to_owned(),
        Ended::Limit(Limit::Tokens) => {
            // i18n: A token stands for one case, such as one order, that goes through the process.
            tl!("The simulation ended after {most} tokens, the most it makes.").replace("{most}", &grouped(limits::MAX_TOKENS))
        }
        Ended::Limit(Limit::Events) => {
            // i18n: A step is one thing that happens in a simulation, such as the start or the end of an activity.
            tl!("The simulation ended after {most} steps, the most it takes.").replace("{most}", &grouped(limits::MAX_EVENTS))
        }
        Ended::Limit(Limit::Time) => tl!("The simulation ended after 100 years, the longest it lasts.").to_owned(),
    };
    Some(format!("{how} {}", came_in(progress, clock)))
}

/// The one sentence of a run that ended because nothing was left to happen.
fn finished(progress: &Progress, clock: Option<&str>) -> String {
    let form = if clock.is_some() {
        tn!(
            progress.created,
            // i18n: The end of a simulation of a process. A token stands for one case, such as one order, that goes through the process. The time is "12.4 days".
            "Simulation finished: {created} token came in and {done} in {time}.",
            "Simulation finished: {created} tokens came in and {done} in {time}."
        )
    } else {
        tn!(
            progress.created,
            // i18n: The end of a simulation of a process. A token stands for one case, such as one order, that goes through the process.
            "Simulation finished: {created} token came in and {done}.",
            "Simulation finished: {created} tokens came in and {done}."
        )
    };
    counted(&form, progress, clock)
}

/// The counts of a run that ended before that, as a sentence after the one that says how.
fn came_in(progress: &Progress, clock: Option<&str>) -> String {
    let form = if clock.is_some() {
        tn!(
            progress.created,
            // i18n: What a simulation of a process did before it ended. A token stands for one case that goes through the process. The time is "12.4 days".
            "{created} token came in and {done} in {time}.",
            "{created} tokens came in and {done} in {time}."
        )
    } else {
        tn!(
            progress.created,
            // i18n: What a simulation of a process did before it ended. A token stands for one case that goes through the process.
            "{created} token came in and {done}.",
            "{created} tokens came in and {done}."
        )
    };
    counted(&form, progress, clock)
}

/// The numbers of a run that goes on or is held, as last told.
fn going(run: &Running) -> String {
    let progress = run.told();
    // i18n: The state of a simulation of a process: it goes on, or a person holds it.
    let state = if run.is_paused() { tl!("Paused") } else { tl!("Running") };
    let counts = tn!(
        progress.created,
        // i18n: The status line of a simulation that goes on. A token stands for one case, such as one order, that goes through the process.
        "{created} token in, {done}",
        "{created} tokens in, {done}"
    );
    // i18n: The time on the clock of a simulation, such as "12.4 days on the clock".
    let clock = clock(run, progress).map(|time| tl!("{time} on the clock").replace("{time}", &time));
    let share = progress.share.filter(|share| share.is_finite()).map(|share| {
        let percent = format!("{:.0}", (share.clamp(0.0, 1.0) * 100.0).floor());
        // i18n: How much of a simulation is done.
        tl!("{percent} % done").replace("{percent}", &percent)
    });
    let parts = [Some(state.to_owned()), Some(counted(&counts, progress, None)), clock, share];
    parts.into_iter().flatten().collect::<Vec<_>>().join(BETWEEN)
}

/// `form` with the run's numbers and time. How many tokens completed is a clause with a count of its own, since a sentence takes the forms of one count only.
fn counted(form: &str, progress: &Progress, clock: Option<&str>) -> String {
    // i18n: A part of a sentence about the tokens of a simulation: how many of them completed, as "3 completed". {count} is the number.
    let done = tn!(progress.completed, "{count} completed", "{count} completed").replace("{count}", &grouped(progress.completed));
    filled(form, &[("created", &grouped(progress.created)), ("done", &done), ("time", clock.unwrap_or_default())])
}

/// The time on the run's clock, or none at the first level.
fn clock(run: &Running, progress: &Progress) -> Option<String> {
    (run.level != Level::Validation).then(|| time(progress.at, run.prepared.scenario.unit))
}

/// `at` in `unit` with one decimal, or in a shorter unit where it is less than one of that.
pub(super) fn time(at: Ticks, unit: TimeUnit) -> String {
    let shorter = UNITS.into_iter().filter(|other| other.ticks() <= unit.ticks());
    let unit = if at == Ticks::ZERO { unit } else { shorter.into_iter().find(|unit| at.0 >= unit.ticks()).unwrap_or(TimeUnit::Millisecond) };
    let number = format!("{:.1}", at.in_unit(unit));
    let (whole, decimal) = number.split_once('.').unwrap_or((&number, "0"));
    let whole: u64 = whole.parse().unwrap_or(u64::MAX);
    if decimal == "0" {
        return of_unit(whole, unit).replace("{time}", &grouped(whole));
    }
    // A number with a decimal takes the form of a number that is not one: 1.5 days.
    of_unit(whole.max(2), unit).replace("{time}", &format!("{}.{decimal}", grouped(whole)))
}

/// The form of so many units of time, with the place `{time}` for the number.
fn of_unit(n: u64, unit: TimeUnit) -> String {
    match unit {
        TimeUnit::Millisecond => tn!(n, "{time} millisecond", "{time} milliseconds"),
        TimeUnit::Second => tn!(n, "{time} second", "{time} seconds"),
        TimeUnit::Minute => tn!(n, "{time} minute", "{time} minutes"),
        TimeUnit::Hour => tn!(n, "{time} hour", "{time} hours"),
        TimeUnit::Day => tn!(n, "{time} day", "{time} days"),
        TimeUnit::Year => tn!(n, "{time} year", "{time} years"),
    }
}

/// `n` with a comma after each three digits: `6,000`.
pub(super) fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut words = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            words.push(',');
        }
        words.push(digit);
    }
    words
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/status_words/tests.rs"]
mod tests;
