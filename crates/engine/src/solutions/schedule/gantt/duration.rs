//! A task's duration: what a chart writes for it, and what a person may type in its Shape Data, a number of days, or a number and `h`, `d`, `w` or `m` (hours of a working day,
//! days, weeks and months of the calendar). A duration typed since the last build sets the finish from the start; when the finish was changed too, the finish counts.

use std::collections::HashMap;

use jiff::Span;
use jiff::civil::Date;

use super::super::dates;
use super::super::parts::{PageRead, prop, user};
use super::{Options, Task, Unit, date_cell, days_between, looks};
use crate::draw::Problem;
use crate::draw::text_edit::displayed;

/// The most characters a typed duration holds.
const MAX_CHARS: usize = 32;
/// The most days a task lasts: those of a century.
const MAX_DAYS: f64 = 36_525.0;

/// The duration of a task in the chart's unit: `3d`, `1w`, `0d` for a milestone.
#[expect(clippy::cast_precision_loss, reason = "a date span is within jiff's years, exact in f64")]
pub(super) fn words(task: &Task, unit: Unit) -> String {
    let days = if task.milestone { 0 } else { days_between(task.start, task.finish) + 1 };
    match unit {
        Unit::Weeks => format!("{}w", crate::stencil::number_text((days as f64 / 7.0 * 100.0).round() / 100.0)),
        _ => format!("{days}d"),
    }
}

/// Whether the bar `id`'s `Prop.Duration` says no time at all (`0`, `0d`, `0 w`).
pub(super) fn is_none(at: &PageRead<'_>, id: u32) -> bool {
    at.text_of(id, &prop("Duration")).is_some_and(|(text, _)| {
        let figure: String = text.trim().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        figure.parse::<f64>().is_ok_and(|n| n == 0.0)
    })
}

/// What the last build wrote in the text entries of the chart: by the task's number and the column.
pub(super) fn written(at: &PageRead<'_>, parts: &[(u32, &'static str)]) -> HashMap<(u32, String), String> {
    parts
        .iter()
        .filter(|(_, master)| *master == "gantt.text-entry")
        .filter_map(|(id, _)| {
            let task = looks::task_number(at, *id, &user("Task"))?;
            let (column, _) = at.text_of(*id, &user("Field"))?;
            let text = at.shape(*id)?.text.as_ref().map_or_else(String::new, |t| displayed(&t.parts));
            Some(((task, column), text))
        })
        .collect()
}

/// The days of a task from `start` that `text` says, or `None` where it cannot be read.
fn days_of(text: &str, start: Date, options: &Options) -> Option<i64> {
    if text.len() > MAX_CHARS {
        return None;
    }
    let figure: String = text.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    let n: f64 = figure.parse().ok().filter(|n: &f64| n.is_finite() && *n <= MAX_DAYS)?;
    let days = match text.get(figure.len()..)?.trim().to_ascii_lowercase().as_str() {
        "" | "d" | "day" | "days" => n,
        "h" | "hour" | "hours" => {
            let hours = options.day_end - options.day_start;
            if hours <= 0.0 {
                return None;
            }
            n / hours
        }
        "w" | "week" | "weeks" => n * 7.0,
        "m" | "month" | "months" => {
            #[expect(clippy::cast_possible_truncation, reason = "a number of months is held to MAX_DAYS above")]
            let whole = n.trunc() as i64;
            let end = start.checked_add(Span::new().try_months(whole).ok()?).ok()?;
            #[expect(clippy::cast_precision_loss, reason = "a date span is within jiff's years, exact in f64")]
            let days = days_between(start, end) as f64;
            days + n.fract() * 30.0
        }
        _ => return None,
    };
    if !(0.0..=MAX_DAYS).contains(&days) {
        return None;
    }
    if days == 0.0 {
        return Some(0);
    }
    // A part of a day takes the whole day; a figure written rounded in weeks (`0.43w`) takes no day more.
    #[expect(clippy::cast_possible_truncation, reason = "the days are held to MAX_DAYS just above")]
    let whole = (days - 0.05).ceil() as i64;
    Some(whole.max(1))
}

/// Gives `task`, read from the bar `id`, the finish its duration says, where a person typed another one since the last build (`written`): the finish follows from the start, and
/// 0 makes a milestone. Where the finish was changed too, it counts and the task says so. A duration that cannot be read is refused in words.
pub(super) fn typed(at: &PageRead<'_>, id: u32, task: &mut Task, written: &HashMap<(u32, String), String>, options: &Options) -> Result<(), Problem> {
    let Some(number) = task.was else { return Ok(()) };
    let held = |column: &str| written.get(&(number, column.to_owned()));
    let text = at.text_of(id, &prop("Duration")).map(|(t, _)| t.trim().to_owned()).unwrap_or_default();
    let Some(was) = held("Duration") else { return Ok(()) };
    if text.is_empty() || text == *was {
        return Ok(());
    }
    let days = days_of(&text, task.start, options).ok_or_else(|| {
        let said = crate::error::shown(&text);
        Problem::bad(format!("task {number}: the duration {said} cannot be read: give a number of days, or 1h, 1d, 1w or 1m"))
    })?;
    let finish = date_cell(at, id, &prop("EndDate")).map(dates::date_words);
    if held("Finish").is_some_and(|was| finish.as_ref() != Some(was)) {
        task.both_changed = true;
        task.milestone = task.milestone && task.finish == task.start;
        return Ok(());
    }
    task.milestone = days == 0;
    task.finish = if days == 0 { task.start } else { dates::add_days(task.start, days - 1).unwrap_or(task.start) };
    Ok(())
}
