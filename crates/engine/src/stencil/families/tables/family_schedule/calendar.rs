//! The drawings of the calendars and the events of Calendar Shapes (M18 of masters 1 to 8): DiaCraft's own figures, written from the words
//! of the spec. A calendar's master draws the grid of its kind, which a stencil tile shows; a drop builds the calendar's own cells over it (`crate::schedule::calendar`). The 32 day marks are
//! [`super::art`]'s.

use super::build::{Figure, words_member};
use super::spec::Extra;
use crate::stencil::MASTER_SHAPE_ID;
use diacraft_doc::Cell;

use crate::stencil::family_general::figure::{Facts, Member, Path, f, h, w};

/// The frame of a member, as shares of the group's box: its middle and its size.
pub(super) fn share_frame((x, y): (f64, f64), (width, height): (f64, f64)) -> [String; 4] {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let n = crate::stencil::number_text;
    [format!("{g}!Width*{}", n(x)), format!("{g}!Height*{}", n(y)), format!("{g}!Width*{}", n(width)), format!("{g}!Height*{}", n(height))]
}

/// A member over a part of the group's box (shares), drawing its own box, hidden once a calendar is built.
fn built_over(name: &'static str, centre: (f64, f64), size: (f64, f64)) -> Member {
    let member = boxed(name, centre, size);
    Member { paths: member.paths.into_iter().map(until_built).collect(), ..member }
}

/// A member over a part of the group's box (shares), drawing its own box.
pub(super) fn boxed(name: &'static str, centre: (f64, f64), size: (f64, f64)) -> Member {
    Member { frame: Some(share_frame(centre, size)), ..Member::new(name, vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])]) }
}

/// Horizontal lines across the box at the heights `ys` and vertical lines down it at the places `xs`, from `bottom` to `top` (shares).
fn grid(xs: &[f64], ys: &[f64], bottom: f64, top: f64) -> Vec<Path> {
    let mut paths: Vec<Path> = ys.iter().map(|y| Path::from(w(0.0), h(*y)).line(w(1.0), h(*y)).open()).collect();
    paths.extend(xs.iter().map(|x| Path::from(w(*x), h(bottom)).line(w(*x), h(top)).open()));
    paths
}

/// Hidden once the calendar is built (`User.Built` 1): the master's grid shows in its tile and on a drop until the build's cells stand over it, and never under them.
fn until_built(path: Path) -> Path {
    path.hidden_when(format!("Sheet.{MASTER_SHAPE_ID}!User.Built"))
}

/// Shares `1/n` to `(n-1)/n`.
fn steps(n: u32) -> Vec<f64> {
    (1..n).map(|k| f64::from(k) / f64::from(n)).collect()
}

/// Draws the master `facts` names.
pub(super) fn draw(facts: &'static Facts, extra: &'static Extra, fig: &mut Figure) {
    let kind = facts.id.strip_prefix("calendar.").unwrap_or(facts.id);
    match kind {
        "month" => month(fig),
        "week" => week(fig),
        "multiple-week" => multiple_week(fig),
        "thumbnail-month" => thumbnail(fig),
        "year" => year(fig),
        "day" => day(fig),
        "appointment" => appointment(fig),
        "multi-day-event" => event(fig),
        _ => super::art::draw(facts, extra, fig),
    }
}

/// A title band over a grid of seven weekday columns, a row of headings and six week rows (M18).
fn month(fig: &mut Figure) {
    // The title band is the top 0.057 of the box (M6), and the headings the next band (`User.BottomOfHeadings`).
    let (title, headings) = (0.943, 0.9);
    let mut paths = vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])];
    let rows: Vec<f64> = steps(6).into_iter().map(|k| k * headings).collect();
    let mut lines = vec![title, headings];
    lines.extend(rows);
    paths.extend(grid(&steps(7), &lines, 0.0, title));
    fig.pen.member(Member::new("Grid", paths.into_iter().map(until_built).collect()));
    fig.text_member(Member { text_height: Some(14.0 / 72.0), ..built_over("Title", (0.5, (1.0 + title) / 2.0), (1.0, 1.0 - title)) });
}

/// A title band and seven tall day cells side by side, each headed by its weekday and date (M18).
fn week(fig: &mut Figure) {
    let title = 0.86;
    let mut paths = vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])];
    paths.extend(grid(&steps(7), &[title, title - 0.12], 0.0, title));
    fig.pen.member(Member::new("Grid", paths.into_iter().map(until_built).collect()));
    fig.text_member(built_over("Title", (0.5, (1.0 + title) / 2.0), (1.0, 1.0 - title)));
}

/// A title band over a run of weeks: seven columns and two week rows on drop.
fn multiple_week(fig: &mut Figure) {
    let title = 0.86;
    let mut paths = vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])];
    paths.extend(grid(&steps(7), &[title, title - 0.1, (title - 0.1) / 2.0], 0.0, title));
    fig.pen.member(Member::new("Grid", paths.into_iter().map(until_built).collect()));
    fig.text_member(built_over("Title", (0.5, (1.0 + title) / 2.0), (1.0, 1.0 - title)));
}

/// A small grid of day numbers under weekday initials and the month's name (M18).
fn thumbnail(fig: &mut Figure) {
    let title = 0.875;
    let mut paths = vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open()];
    paths.extend(grid(&[], &[title, title - 0.125], 0.0, title));
    fig.pen.member(Member::new("Grid", paths.into_iter().map(until_built).collect()));
    fig.text_member(built_over("Title", (0.5, (1.0 + title) / 2.0), (1.0, 1.0 - title)));
}

/// The year as a title over a grid of twelve thumbnail months, three to a row (M18).
fn year(fig: &mut Figure) {
    let title = 0.914;
    let mut paths = vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open()];
    let rows: Vec<f64> = steps(4).into_iter().map(|k| k * title).collect();
    let mut lines = vec![title];
    lines.extend(rows);
    paths.extend(grid(&steps(3), &lines, 0.0, title));
    fig.pen.member(Member::new("Grid", paths.into_iter().map(until_built).collect()));
    fig.text_member(built_over("Title", (0.5, (1.0 + title) / 2.0), (1.0, 1.0 - title)));
}

/// A tall cell with a heading band that holds the date, and the day's area below (M18). The band is as deep as two lines of the date need.
fn day(fig: &mut Figure) {
    let area = 0.765;
    fig.pen.member(built_over("Day", (0.5, area / 2.0), (1.0, area)));
    let date = built_over("Date", (0.5, (1.0 + area) / 2.0), (1.0, 1.0 - area));
    fig.text_member(date.cell("FillForegnd", Cell::with_formula(&format!("TINT(Sheet.{MASTER_SHAPE_ID}!FillForegnd,40)"), None)));
}

/// A bar over the whole box with the start and end times and the subject in one line in its middle (M18).
fn appointment(fig: &mut Figure) {
    fig.pen.member(boxed("Bar", (0.5, 0.5), (1.0, 1.0)));
    fig.text_member(words_member("Text"));
    fig.alignment = Some(["1", "1"].map(str::to_owned));
}

/// A rounded bar that spans the days of the event, with the subject inside (M18).
fn event(fig: &mut Figure) {
    // Each end is half an ellipse 0.04 of the width across and the height high: the ratio of its axes is the width's 0.04 over half the height.
    let ratio = f("Width*0.08/MAX(Height,0.0001)");
    let bar = Path::from(w(0.04), h(0.0)).line(w(0.96), h(0.0)).arc((w(0.96), h(1.0)), (w(1.0), h(0.5)), ratio.clone()).line(w(0.04), h(1.0)).arc(
        (w(0.04), h(0.0)),
        (w(0.0), h(0.5)),
        ratio,
    );
    fig.pen.member(Member::new("Bar", vec![bar]));
    fig.text_member(words_member("Text"));
}
