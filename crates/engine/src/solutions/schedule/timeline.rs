//! The timeline commands (`timeline.configure`, S-R7; `docs/commands/diagrams.md`): a timeline's dates and its interim marks by
//! its time scale, a milestone's and an interval's dates and their place on a timeline, and the forms that follow another shape.
//!
//! Configures a timeline (`configure_timeline`). A milestone or an interval dropped on a timeline (its middle within
//! [`NEAR`] of the timeline's line, in a group or not) takes its date from where it lands, rounded to the day, and is tied to that timeline (`User.Timeline`,
//! the timeline's `ID`); one dropped anywhere else takes today's date. The synchronised milestone and interval
//! follow the nearest milestone or interval of their kind (`User.Follows`), and the expanded timeline the nearest timeline; their drop on a page with
//! nothing to follow is **refused in words and changes nothing**. At most [`MAX_MARKS`] interim marks; a time scale that would make
//! more is refused in words and nothing is written. The ticks and the dates of the marks stand clear of each other and of the bar (`follow::dress`), and the caption of a milestone or an
//! interval shows what its menu says (`caption`). Every date of a timeline has the form that the timeline holds (`date_form`). Every place is a number worked out when the command runs, and the edit
//! that moves a timeline writes the places of its marks again (`follow`).

mod caption;
mod date_form;
mod line;
mod role;
mod scale;
mod settings;

pub use date_form::DateForm;
pub use scale::Scale;

pub(super) use caption::Caption;
use diacraft_doc::{Cell, Document, ShapeRef, SheetRef, Value};
use jiff::civil::Date;
use line::Line;
pub(crate) use role::{Role, role_word};
use settings::Settings;

use super::dates;
use super::follow::dress;
use super::parts::{self, Writes, prop, user};
use crate::draw::actions::Handler;
use crate::draw::{self, Problem};

/// The most interim marks one timeline holds.
pub const MAX_MARKS: usize = 100;

/// How far from a timeline's line a dropped milestone's middle may be and still land on it: 12 mm.
pub const NEAR: f64 = 12.0 / 25.4;

pub(crate) const SYNCHRONISE: Handler = Handler { key: "timeline_synchronise", word: "timeline_synchronise", run: synchronise };

/// What a call asks of a timeline, a milestone or an interval: each `None` keeps what the shape holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Request {
    pub start: Option<Date>,
    pub finish: Option<Date>,
    pub scale: Option<Scale>,
    /// The first day of the week, 0 Monday to 6 Sunday.
    pub first: Option<u8>,
    /// The month the fiscal year starts on, 1 to 12.
    pub fiscal: Option<u32>,
    /// The form of the dates of a timeline.
    pub date_format: Option<DateForm>,
    pub description: Option<String>,
}

/// What a command did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub kind: &'static str,
    pub start: String,
    pub finish: String,
    /// The timeline the shape is on, if any.
    pub timeline: Option<u32>,
    pub marks: usize,
}

/// The role of shape `id`, by its master.
fn role_of(doc: &Document, page: u32, id: u32) -> Option<Role> {
    parts::master_id(doc, page, id).and_then(Role::of)
}

fn role_in(at: &parts::PageRead<'_>, id: u32) -> Option<Role> {
    at.master_id(id).and_then(Role::of)
}

/// The line and dates of the timeline `id`, if it is one.
fn line_in(at: &parts::PageRead<'_>, id: u32) -> Option<Line> {
    if !role_in(at, id)?.is_timeline() {
        return None;
    }
    let n = |name: &str| at.frame_number(id, name);
    let start = at.number_of(id, &user("BeginDate")).filter(|n| *n > 1.0)?;
    let finish = at.number_of(id, &user("EndDate")).filter(|n| *n > start)?;
    Some(Line { id, begin: (n("BeginX")?, n("BeginY")?), end: (n("EndX")?, n("EndY")?), start, finish })
}

/// The line of the timeline `id`, if it is one, with its ends in the page's coordinates, through the groups it is in.
fn page_line(at: &parts::PageRead<'_>, id: u32) -> Option<Line> {
    let line = line_in(at, id)?;
    Some(Line { begin: at.to_page(id, line.begin), end: at.to_page(id, line.end), ..line })
}

/// The line of the timeline `t` as the cells of shape `id` tell places: as the line's own do for a shape beside it, in the page's coordinates for a shape of the page; `None` for a shape of
/// another group, which stays where it is.
fn line_for(at: &parts::PageRead<'_>, id: u32, t: u32) -> Option<Line> {
    if at.stand_together(id, t) {
        line_in(at, t)
    } else if at.on_page(id) {
        page_line(at, t)
    } else {
        None
    }
}

/// The shapes on the timeline `id`: those beside it that name it and, for a timeline in a group, those of the page that do, as a milestone dropped on it does.
fn on_timeline(at: &parts::PageRead<'_>, id: u32) -> Vec<u32> {
    let mut found = at.tied("Timeline", id);
    if !at.on_page(id) {
        found.extend(at.tied_on_page("Timeline", id));
    }
    found
}

/// The interim marks the timeline `id` placed.
pub(crate) fn marks_of(at: &parts::PageRead<'_>, id: u32) -> Vec<u32> {
    on_timeline(at, id).into_iter().filter(|mark| at.master_id(*mark) == Some("timeline.interim")).collect()
}

/// The timelines of the page that hold dates, those in groups too, their lines in the page's coordinates. A drop reads the page once and looks in it as often as it needs
/// ([`parts::PageRead`]), so its work grows with the shapes of the page.
fn timelines(read: &parts::PageRead<'_>, not: u32) -> Vec<Line> {
    read.every().into_iter().filter(|id| *id != not).filter_map(|id| page_line(read, id)).collect()
}

/// The timeline whose line passes within [`NEAR`] of `at`, the nearest: the line and the share `at` falls at.
fn timeline_under(read: &parts::PageRead<'_>, at: (f64, f64), not: u32) -> Option<(Line, f64)> {
    let k = read.units_per_inch();
    timelines(read, not)
        .into_iter()
        .map(|line| {
            let (f, d) = line.project(at);
            (line, f, d)
        })
        .filter(|(_, f, d)| (-0.001..=1.001).contains(f) && *d <= NEAR * k)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(line, f, _)| (line, f.clamp(0.0, 1.0)))
}

/// The pin of shape `id` in the page's coordinates.
fn page_pin(read: &parts::PageRead<'_>, id: u32) -> Option<(f64, f64)> {
    Some(read.to_page(id, (read.frame_number(id, "PinX")?, read.frame_number(id, "PinY")?)))
}

/// The shape of the page, in a group or not, whose role passes `keep` that is nearest to `at`, a point of the page.
fn nearest(read: &parts::PageRead<'_>, at: (f64, f64), not: u32, keep: impl Fn(Role) -> bool) -> Option<u32> {
    read.every()
        .into_iter()
        .filter(|id| *id != not)
        .filter(|id| role_in(read, *id).is_some_and(&keep))
        .filter_map(|id| {
            let (x, y) = page_pin(read, id)?;
            Some((id, (x - at.0).hypot(y - at.1)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// The place of the last member of the group `id`, the one that shows its words; that of the shape itself when it has no members.
fn caption_in(at: &parts::PageRead<'_>, id: u32) -> Option<ShapeRef> {
    let last = at.shape(id)?.children.len().checked_sub(1).and_then(|last| u32::try_from(last).ok());
    let shape = at.place(id)?;
    Some(last.map_or_else(|| shape.clone(), |last| shape.child(last)))
}

/// Puts shape `id` on the line of timeline `line` at the share `f` (its pin, and for an interval its width from the share `f0` to `f1`), and ties it
/// to the timeline (`User.Timeline`).
fn tie(w: &mut Writes, id: u32, line: &Line, f: f64, span: Option<(f64, f64)>) {
    // The places are numbers, worked out from the line now: an `.odg` holds no formula of one shape that reads another. The edit that moves the timeline writes them again.
    let (x, y) = line.at(f);
    w.direct(id, "PinX", parts::length(x));
    w.direct(id, "PinY", parts::length(y));
    if let Some((f0, f1)) = span {
        w.direct(id, "Width", parts::length(line.length() * (f1 - f0).abs()));
    }
    w.put(id, user("Timeline"), parts::number(f64::from(line.id)));
}

// ---- configure a timeline ----------------------------------------------------------------------------------------------------------

/// Configures the timeline `id`: writes its dates (`Prop.Start`, `Prop.Finish`, and their serials in `User.BeginDate` and
/// `User.EndDate`), its time scale, the day weeks start on and the month the fiscal year starts in, and places an Interim mark (the hidden master) at
/// its start, at its finish and at the start of each unit of its time scale between them, each showing its date, in place of the marks it placed
/// before. The milestones and intervals on it are placed again by their dates.
fn configure_timeline(doc: &mut Document, page: u32, id: u32, ask: &Request, today: Date, above: u32) -> Result<Done, Problem> {
    let settings = Settings::read(&parts::PageRead::new(doc, page), id, ask, today)?;
    let marks = settings.mark_dates()?;
    // What stands on the timeline is moved or made again: none of it may be on a locked layer.
    let was = doc.clone();
    let (tied, old) = {
        let at = parts::PageRead::new(doc, page);
        (on_timeline(&at, id), marks_of(&at, id))
    };
    draw::layers::refuse_locked(doc, page, &old)?;
    draw::layers::refuse_locked_in_group(doc, page, &old, "deleted")?;
    let looks = looks_by_date(doc, page, id, &old, today);
    write_settings(doc, page, id, &settings)?;
    let floor = parts::highest(doc, page, above);
    parts::delete(doc, page, &old)?;
    let line = line_in(&parts::PageRead::new(doc, page), id).ok_or_else(|| Problem::failed("the timeline lost its dates"))?;
    let mut placed = Vec::with_capacity(marks.len());
    let mut floor = floor;
    for date in &marks {
        let point = line.at(line.share_of(dates::serial(*date)));
        let mark = parts::drop_part(doc, page, "timeline", "timeline.interim", point, floor)?;
        floor = mark;
        placed.push((mark, *date));
    }
    let mut w = Writes::default();
    let mut words = Vec::with_capacity(placed.len());
    {
        let at = parts::PageRead::new(doc, page);
        for (mark, date) in &placed {
            tie(&mut w, *mark, &line, line.share_of(dates::serial(*date)), None);
            w.direct(*mark, "Angle", Cell::constant(Value::from_text(&draw::angle_text(line.reading()))).with_unit("DEG"));
            words.push((caption_in(&at, *mark), settings.form.words(*date)));
        }
    }
    w.commit(doc, page)?;
    for (caption, text) in words {
        if let Some(at) = caption {
            draw::set_text_at(doc, page, &at, &text)?;
        }
    }
    for (mark, date) in &placed {
        looks.give(doc, page, date, *mark)?;
    }
    // The marks are made on the page, at places told as the timeline's are: a timeline in a group has them join it.
    draw::join_beside(doc, page, id, &placed.iter().map(|(mark, _)| *mark).collect::<Vec<_>>())?;
    dress(doc, page, &[(id, draw::require_shape(doc, page, id)?)])?;
    replace_riders(doc, page, id)?;
    // A milestone or an interval is moved only where the new line puts it elsewhere, which its cells now say.
    draw::layers::refuse_locked_changes(&was, doc, page, &tied)?;
    let (start, finish) = (dates::iso(settings.start), dates::iso(settings.finish));
    Ok(Done { kind: "timeline", start, finish, timeline: Some(id), marks: marks.len() })
}

/// Writes what the timeline `id` is configured with in its rows.
fn write_settings(doc: &mut Document, page: u32, id: u32, settings: &Settings) -> Result<(), Problem> {
    let (start, finish) = (dates::serial(settings.start), dates::serial(settings.finish));
    let mut w = Writes::default();
    w.put(id, prop("Start"), parts::date(start));
    w.put(id, prop("Finish"), parts::date(finish));
    w.put(id, user("BeginDate"), parts::number(start));
    w.put(id, user("EndDate"), parts::number(finish));
    w.put(id, user("TimeScale"), parts::number(f64::from(settings.scale.code())));
    w.put(id, user("BeginWeek"), parts::number(f64::from(settings.first)));
    w.put(id, user("FiscalStart"), parts::number(f64::from(settings.fiscal)));
    w.put(id, user("DateFormat"), parts::string(settings.form.picture()));
    w.commit(doc, page)
}

/// The looks of the marks `old` of the timeline `id`, each under the date that it shows, so that the mark made again for a date takes the look of the one before. Of two dates that show the same words
/// in the form of the timeline, a mark has the one that it stands nearer to.
fn looks_by_date(doc: &Document, page: u32, id: u32, old: &[u32], today: Date) -> parts::Looks<Date> {
    let at = parts::PageRead::new(doc, page);
    let shown: Vec<(String, Date)> = Settings::read(&at, id, &Request::default(), today)
        .and_then(|held| Ok(held.mark_dates()?.into_iter().map(|date| (held.form.words(date), date)).collect()))
        .unwrap_or_default();
    let line = line_in(&at, id);
    let date_of = |mark: u32, words: &str| {
        let stands =
            line.zip(at.frame_number(mark, "PinX").zip(at.frame_number(mark, "PinY"))).map_or(0.0, |(line, pin)| line.day_at(line.project(pin).0));
        let away = |date: &Date| (dates::serial(*date) - stands).abs();
        shown.iter().filter(|(form, _)| form == words).map(|(_, date)| *date).min_by(|a, b| away(a).total_cmp(&away(b)))
    };
    parts::Looks::of(
        doc,
        old.iter().filter_map(|mark| {
            let shape = at.shape(*mark)?;
            Some((date_of(*mark, &parts::caption_words(shape)?)?, &**shape, None))
        }),
    )
}

/// Places again the milestones and intervals on the timeline `t` by their dates.
fn replace_riders(doc: &mut Document, page: u32, t: u32) -> Result<(), Problem> {
    let mut w = Writes::default();
    {
        let at = parts::PageRead::new(doc, page);
        let riders: Vec<(u32, Role)> = on_timeline(&at, t).into_iter().filter_map(|id| role_in(&at, id).map(|r| (id, r))).collect();
        for (id, role) in riders {
            let Some(line) = line_for(&at, id, t) else { continue };
            let start = at.number_of(id, &prop("Start"));
            if role.is_milestone() || role == Role::Today {
                let serial = start.or_else(|| at.number_of(id, &user("Date"))).unwrap_or(line.start);
                tie(&mut w, id, &line, line.share_of(serial), None);
            } else if role.is_interval() {
                let (s, f) = (start.unwrap_or(line.start), at.number_of(id, &prop("Finish")).unwrap_or(line.finish));
                let (f0, f1) = (line.share_of(s), line.share_of(f));
                tie(&mut w, id, &line, (f0 + f1) / 2.0, Some((f0, f1)));
            }
        }
    }
    w.commit(doc, page)
}

// ---- milestones and intervals ------------------------------------------------------------------------------------------------------

/// Dates a milestone or an interval `id` (`start`, and `finish` for an interval), puts it on the timeline `line` at them, and writes its caption.
fn date_rider(
    doc: &mut Document,
    page: u32,
    id: u32,
    role: Role,
    (start, finish): (Date, Date),
    line: Option<&Line>,
    description: Option<&str>,
) -> Result<Done, Problem> {
    let mut w = Writes::default();
    w.put(id, prop("Start"), parts::date(dates::serial(start)));
    let interval = role.is_interval() || role == Role::Elapsed;
    if interval && role != Role::Elapsed {
        w.put(id, prop("Finish"), parts::date(dates::serial(finish)));
    }
    if let Some(text) = description
        && role != Role::Elapsed
        && role != Role::Today
    {
        w.put(id, prop("TaskName"), parts::string(text));
    }
    if let Some(line) = line {
        let (f0, f1) = (line.share_of(dates::serial(start)), line.share_of(dates::serial(finish)));
        if interval {
            tie(&mut w, id, line, (f0 + f1) / 2.0, Some((f0, f1)));
        } else {
            tie(&mut w, id, line, f0, None);
        }
    }
    w.commit(doc, page)?;
    if role != Role::Elapsed && role != Role::Today {
        let at = draw::require_shape(doc, page, id)?;
        let caption = Caption::read(&draw::Reader::new(doc), &SheetRef::Shape(at.clone()), role);
        for (member, words) in doc.shape(&at).map(|shape| caption.blocks(shape)).unwrap_or_default() {
            draw::set_text_at(doc, page, &at.child(member), &words)?;
        }
    }
    let kind = match role {
        Role::Today => "today_marker",
        Role::Elapsed => "elapsed_time",
        r if r.is_interval() => "interval",
        _ => "milestone",
    };
    Ok(Done { kind, start: dates::iso(start), finish: dates::iso(finish), timeline: line.map(|l| l.id), marks: 0 })
}

/// The line of the timeline shape `id` is tied to, as the shape's cells tell places ([`line_for`]), if it still holds dates.
fn tied_line(doc: &Document, page: u32, id: u32) -> Option<Line> {
    let read = parts::PageRead::new(doc, page);
    let t = read.number_of(id, &user("Timeline")).and_then(parts::id_of)?;
    line_for(&read, id, t)
}

/// Configures the milestone or interval `id`: its dates and description, kept on its timeline.
fn configure_rider(doc: &mut Document, page: u32, id: u32, role: Role, ask: &Request, today: Date) -> Result<Done, Problem> {
    let held = |row: &str| parts::number_of(doc, page, id, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let start = ask.start.or_else(|| held("Start")).unwrap_or(today);
    let finish = if role.is_interval() { ask.finish.or_else(|| held("Finish")).unwrap_or(start) } else { start };
    if finish < start {
        return Err(Problem::bad("an interval's finish must not come before its start"));
    }
    let line = tied_line(doc, page, id);
    date_rider(doc, page, id, role, (start, finish), line.as_ref(), ask.description.as_deref())
}

/// Configures the timeline, milestone or interval `id` of `page` (`timeline.configure`).
pub(crate) fn configure(doc: &mut Document, page: u32, id: u32, ask: &Request, today: Date, above: u32) -> Result<Done, Problem> {
    match role_of(doc, page, id) {
        Some(Role::Timeline | Role::Expanded) => configure_timeline(doc, page, id, ask, today, above),
        Some(role @ (Role::Milestone | Role::SyncMilestone | Role::Interval | Role::SyncInterval)) => {
            configure_rider(doc, page, id, role, ask, today)
        }
        _ => Err(Problem::bad(format!("shape {id} is no timeline, milestone or interval of Timeline Shapes"))),
    }
}

/// The params of `timeline.configure` that hold what the timeline, milestone or interval `id` holds now; `None` for a marker, which the command does not configure.
pub(crate) fn settings(doc: &Document, page: u32, id: u32, role: Role, today: Date) -> Option<serde_json::Value> {
    use serde_json::json;
    if role.is_timeline() {
        let at = parts::PageRead::new(doc, page);
        let held = Settings::read(&at, id, &Request::default(), today).ok()?;
        return Some(json!({
            "id": id,
            "page": page,
            "start": dates::iso(held.start),
            "finish": dates::iso(held.finish),
            "scale": held.scale.word(),
            "first_weekday": dates::WEEKDAY_ITEMS.get(usize::from(held.first)).copied().unwrap_or("Monday").to_ascii_lowercase(),
            "fiscal_start": held.fiscal,
            "date_format": held.form.picture(),
        }));
    }
    if !(role.is_milestone() || role.is_interval()) {
        return None;
    }
    let at = parts::PageRead::new(doc, page);
    let held = |row: &str| at.number_of(id, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let start = held("Start").unwrap_or(today);
    let mut out = json!({"id": id, "page": page, "start": dates::iso(start)});
    if role.is_interval() {
        out["finish"] = json!(dates::iso(held("Finish").unwrap_or(start)));
    }
    out["description"] = json!(at.text_of(id, &prop("TaskName")).map(|(t, _)| t).unwrap_or_default());
    Some(out)
}

// ---- drops -------------------------------------------------------------------------------------------------------------------------

/// What a drop of the timeline master `role` does with the shape `id` it made at `at` (drawing units): a timeline is configured with its defaults; a milestone, an interval and a marker take
/// their dates from where they land; a form that follows another refuses a page with nothing to follow.
pub(crate) fn on_drop(doc: &mut Document, page: u32, id: u32, role: Role, at: (f64, f64), today: Date, above: u32) -> Result<Done, Problem> {
    match role {
        Role::Timeline => configure_timeline(doc, page, id, &Request::default(), today, above),
        Role::Expanded => {
            let source = {
                let read = parts::PageRead::new(doc, page);
                let source = nearest(&read, at, id, |r| r == Role::Timeline).and_then(|t| line_in(&read, t));
                source.map(|line| (line, read.text_of(line.id, &user("DateFormat")).and_then(|(form, _)| DateForm::of_picture(&form))))
            };
            let (source, date_format) =
                source.ok_or_else(|| Problem::bad("an expanded timeline zooms into a timeline: put a timeline on the page first"))?;
            let ask = Request { start: dates::date_of(source.start), finish: dates::date_of(source.finish), date_format, ..Request::default() };
            let mut w = Writes::default();
            w.put(id, user("Follows"), parts::number(f64::from(source.id)));
            w.commit(doc, page)?;
            configure_timeline(doc, page, id, &ask, today, above)
        }
        Role::SyncMilestone | Role::SyncInterval => {
            let want_interval = role == Role::SyncInterval;
            let (followed, under) = {
                let read = parts::PageRead::new(doc, page);
                let followed = nearest(&read, at, id, |r| if want_interval { r == Role::Interval } else { r == Role::Milestone });
                (followed, timeline_under(&read, at, id))
            };
            let followed = followed.ok_or_else(|| {
                Problem::bad(if want_interval {
                    "a synchronized interval follows another interval: put a timeline and an interval on the page first"
                } else {
                    "a synchronized milestone follows another milestone: put a timeline and a milestone on the page first"
                })
            })?;
            follow(doc, page, id, role, followed, under.map(|(line, _)| line))
        }
        Role::Milestone | Role::Interval | Role::Today | Role::Elapsed => land(doc, page, id, role, at, today),
    }
}

/// A milestone, an interval or a marker dropped at `at`: its date from the timeline under it, today's elsewhere.
fn land(doc: &mut Document, page: u32, id: u32, role: Role, at: (f64, f64), today: Date) -> Result<Done, Problem> {
    let under = timeline_under(&parts::PageRead::new(doc, page), at, id);
    let Some((line, f)) = under else {
        let finish = if role.is_interval() { dates::add_days(today, 7).unwrap_or(today) } else { today };
        return date_rider(doc, page, id, role, (today, finish), None, None);
    };
    let day = |serial: f64| dates::date_of(serial).ok_or_else(|| Problem::bad("the date is past the calendar"));
    match role {
        Role::Today => date_rider(doc, page, id, role, (today, today), Some(&line), None),
        Role::Elapsed => {
            let start = day(line.start)?;
            date_rider(doc, page, id, role, (start, today.max(start)), Some(&line), None)
        }
        _ if role.is_interval() => {
            let width = parts::frame_number(doc, page, id, "Width").unwrap_or(0.0);
            let long = (line.end.0 - line.begin.0).hypot(line.end.1 - line.begin.1).max(1e-9);
            let half = width / long / 2.0;
            let (f0, f1) = ((f - half).clamp(0.0, 1.0), (f + half).clamp(0.0, 1.0));
            date_rider(doc, page, id, role, (day(line.serial_at(f0))?, day(line.serial_at(f1))?), Some(&line), None)
        }
        _ => {
            let date = day(line.serial_at(f))?;
            date_rider(doc, page, id, role, (date, date), Some(&line), None)
        }
    }
}

/// A synchronised milestone or interval `id` follows `followed`: it takes its dates, and stands at them on the timeline `line`, the one under its drop point, if any.
fn follow(doc: &mut Document, page: u32, id: u32, role: Role, followed: u32, line: Option<Line>) -> Result<Done, Problem> {
    let held = |row: &str| parts::number_of(doc, page, followed, &prop(row)).filter(|n| *n > 1.0).and_then(dates::date_of);
    let start = held("Start").ok_or_else(|| Problem::bad("the shape to follow holds no date"))?;
    let finish = held("Finish").unwrap_or(start);
    let mut w = Writes::default();
    w.put(id, user("Follows"), parts::number(f64::from(followed)));
    w.commit(doc, page)?;
    // It stands on the timeline under where it was dropped, if any; elsewhere it keeps its place and size.
    date_rider(doc, page, id, role, (start, finish), line.as_ref(), None)
}

/// The menu's Synchronize Milestone and Synchronize Interval: the shape follows the nearest one of its kind; refused when there is none.
fn synchronise(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let role = role_of(doc, page, id).ok_or_else(|| Problem::bad("no milestone or interval"))?;
    let interval = role.is_interval();
    let (followed, under) = {
        let read = parts::PageRead::new(doc, page);
        let at = page_pin(&read, id).unwrap_or((0.0, 0.0));
        let under = timeline_under(&read, at, id).and_then(|(line, _)| line_for(&read, id, line.id));
        (nearest(&read, at, id, |r| if interval { r.is_interval() } else { r.is_milestone() }), under)
    };
    let followed = followed.ok_or_else(|| {
        Problem::bad(if interval { "no other interval is on the page to follow" } else { "no other milestone is on the page to follow" })
    })?;
    follow(doc, page, id, role, followed, under).map(|_| ())
}
