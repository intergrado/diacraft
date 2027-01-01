//! The front of a report, which ends with the contents, and the line at the foot of a sheet.

use diacraft_report::{Align, Entry, Run};
use diacraft_text::cut_to;
use kurbo::Point;

use super::band::{Band, Column};
use super::breaks::Extent;
use super::flow::{Setting, lay, one_line};
use super::pieces::{PIECE_CHARS, Pieces};
use super::prose_error::ProseError;
use super::sheet::{Item, LinkTo, Part, Tag};
use super::stand::Stand;
use super::style::{Role, Style, inches, line};
use super::walk::Walk;

/// How wide the names of the lines under the title are, in inches.
const FACT_NAMES: f64 = 1.5;

/// The most characters of the name of a line under the title: a name is a word or two.
const MOST_IN_NAME: usize = 200;

/// How far an entry stands in from one of the level above, in inches.
const STEP: f64 = 0.2;

/// The room kept at the right of the contents for the number of a sheet, in inches: five figures and a gap.
const NUMBER_ROOM: f64 = 0.6;

/// The room above a line under the title and above an entry of the contents, in thousandths of a point.
const ABOVE_LINE: u32 = 3_000;

/// The room above the first line under the title, in thousandths of a point.
const ABOVE_FACTS: u32 = 12_000;

/// The bands before the first block: the title, the subtitle, the lines under them and, when a heading is listed and the report asks for them, the contents.
pub(super) fn front(walk: &mut Walk<'_>) -> Result<(), ProseError> {
    let report = walk.report;
    let mut block = report.blocks().len();
    let mut next = |part: Part| {
        let tag = Tag { block, part };
        block = block.saturating_add(1);
        tag
    };
    if !report.title.is_empty() {
        walk.words(&report.title, &[], Stand::new(next(Part::Title), Role::Title, 0))?;
    }
    if !report.subtitle.is_empty() {
        walk.words(&report.subtitle, &[], Stand::new(next(Part::Subtitle), Role::Subtitle, 4_000))?;
    }
    for (at, (name, value)) in report.facts.iter().enumerate() {
        fact(walk, next(Part::Paragraph), (name, value), if at == 0 { ABOVE_FACTS } else { ABOVE_LINE })?;
    }
    if report.without_contents || walk.outline.entries().is_empty() {
        return Ok(());
    }
    if !report.contents_title.is_empty() {
        let tag = next(Part::Heading(1));
        walk.words(&report.contents_title, &[], Stand::heading(tag.block, 1))?;
    }
    let entries = walk.outline.entries().to_vec();
    entries.iter().try_for_each(|listed| entry(walk, next(Part::ContentsEntry), listed))
}

/// What stands at the foot of the sheet `number` of `of`: the title at the left and the numbers at the right. The first sheet, which shows the title, has nothing there.
pub(super) fn foot(style: &Style<'_>, title: &str, turned: bool, number: usize, of: usize, items: &mut Vec<Item>) {
    if number <= 1 {
        return;
    }
    let area = style.area(turned);
    let numbers = one_line(style, &format!("{number} / {of}"), Role::Foot, area.text.width());
    let room = area.text.width() - numbers.width() - STEP;
    let title = one_line(style, title, Role::Foot, room);
    // The middle of what is left under the text.
    let top = (area.text.y1 + area.paper.height - inches(line(Role::Foot))) / 2.0;
    let mut band = Band::new(Extent { line: line(Role::Foot), lines: 1, ..Extent::default() });
    let tag = Tag { block: usize::MAX, part: Part::Decoration };
    let right = area.text.width() - numbers.width();
    if !title.source.is_empty() {
        band.columns.push(Column { x: 0.0, words: title, tag });
    }
    band.columns.push(Column { x: right, words: numbers, tag });
    band.put(0..1, Point::new(area.text.x0, top), false, items);
}

/// The band of a line under the title: its name, then its value beside it.
fn fact(walk: &mut Walk<'_>, tag: Tag, (name, value): (&str, &str), before: u32) -> Result<(), ProseError> {
    let runs = [Run::plain(cut_to(name, MOST_IN_NAME))];
    let spans = Pieces::new("", &runs, PIECE_CHARS).next().unwrap_or_default();
    let setting = Setting { role: Role::Head, align: Align::Left, leftward: false };
    let words = lay(walk.style, &spans, setting, Some(FACT_NAMES - STEP));
    let mark = Some(Column { x: 0.0, words, tag });
    walk.words(value, &[], Stand { indent: FACT_NAMES, mark, ..Stand::new(tag, Role::Body, before) })
}

/// The band of an entry of the contents, one line: the number and the heading, cut when they are too long, and the number of the heading's sheet once it is known.
fn entry(walk: &mut Walk<'_>, tag: Tag, entry: &Entry) -> Result<(), ProseError> {
    let width = walk.width(false);
    let x = STEP * f64::from(entry.level.saturating_sub(1));
    let heading = one_line(walk.style, &format!("{}  {}", entry.number, entry.text), Role::Body, width - x - NUMBER_ROOM);
    let place = walk.places.and_then(|places| places.get(&entry.anchor));
    let number = one_line(walk.style, &place.map(|place| place.sheet.to_string()).unwrap_or_default(), Role::Body, NUMBER_ROOM);
    let mut band = Band::new(Extent { before: ABOVE_LINE, line: line(Role::Body), lines: 1, ..Extent::default() });
    let right = width - number.width();
    band.columns.push(Column { x, words: heading, tag });
    band.columns.push(Column { x: right, words: number, tag });
    band.link = Some((LinkTo::Anchor(entry.anchor.clone()), width));
    walk.emit(band)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/contents/tests.rs"]
mod tests;
