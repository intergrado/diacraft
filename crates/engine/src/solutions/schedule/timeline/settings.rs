//! What a timeline is configured with, and the dates that its marks then have.

use jiff::civil::Date;

use super::super::dates;
use super::super::parts::{PageRead, user};
use super::{DateForm, MAX_MARKS, Request, Scale};
use crate::draw::Problem;

/// What a timeline is configured with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Settings {
    pub(super) start: Date,
    pub(super) finish: Date,
    pub(super) scale: Scale,
    /// The first day of the week, 0 Monday to 6 Sunday.
    pub(super) first: u8,
    /// The month the fiscal year starts on, 1 to 12.
    pub(super) fiscal: u32,
    pub(super) form: DateForm,
}

impl Settings {
    /// The settings of the timeline `id`: the call's, else what it holds, else the defaults (the first of today's month to six months on, months, weeks from Monday, the fiscal year from January).
    pub(super) fn read(at: &PageRead<'_>, id: u32, ask: &Request, today: Date) -> Result<Settings, Problem> {
        let held = |row: &str| at.number_of(id, &user(row));
        let held_date = |row: &str| held(row).filter(|n| *n > 1.0).and_then(dates::date_of);
        let start = ask.start.or_else(|| held_date("BeginDate")).unwrap_or_else(|| today.first_of_month());
        // A start given alone keeps the finish held when that is after it.
        let finish = ask
            .finish
            .or_else(|| held_date("EndDate").filter(|held| ask.start.is_none() || *held > start))
            .unwrap_or_else(|| dates::add_months(start, 6).unwrap_or(start));
        if finish <= start {
            return Err(Problem::bad("a timeline's finish must come after its start"));
        }
        let scale = ask.scale.or_else(|| held("TimeScale").and_then(Scale::of_code)).unwrap_or(Scale::Months);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held to 0 to 6 and 1 to 12 at once")]
        let first = ask.first.or_else(|| held("BeginWeek").map(|n| n.clamp(0.0, 6.0) as u8)).unwrap_or(0) % 7;
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held to 1 to 12 at once")]
        let fiscal = ask.fiscal.or_else(|| held("FiscalStart").map(|n| n.clamp(1.0, 12.0) as u32)).unwrap_or(1);
        if !(1..=12).contains(&fiscal) {
            return Err(Problem::bad("the fiscal year starts in a month of 1 to 12"));
        }
        let form = ask.date_format.or_else(|| DateForm::of_picture(&at.text_of(id, &user("DateFormat"))?.0)).unwrap_or_default();
        Ok(Settings { start, finish, scale, first, fiscal, form })
    }

    /// The dates of the marks: both ends and the start of each unit between.
    pub(super) fn mark_dates(&self) -> Result<Vec<Date>, Problem> {
        let next = |date: Date| self.scale.next(date, self.first, self.fiscal).ok_or_else(|| Problem::bad("the timeline runs past the calendar"));
        let mut out = vec![self.start];
        let mut at = next(self.start)?;
        while at < self.finish {
            out.push(at);
            if out.len() + 1 > MAX_MARKS {
                return Err(Problem::bad(format!(
                    "a timeline holds at most {MAX_MARKS} interim marks: choose a larger time scale or a shorter period"
                )));
            }
            at = next(at)?;
        }
        out.push(self.finish);
        Ok(out)
    }
}
