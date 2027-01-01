//! The bands of a report, one after another. Both passes of the layout take them from here, so both see the same lines.

use std::collections::BTreeMap;

use diacraft_report::{Align, Anchor, Block, Entry, Outline, Picture, Report, Run, TextKind};

use super::band::{Band, Column, Framed, Shade};
use super::breaks::{Extent, height};
use super::flow::{Setting, lay, reads_leftward};
use super::lay::Place;
use super::pieces::{PIECE_CHARS, Pieces};
use super::prose_error::ProseError;
use super::sheet::{Part, Tag};
use super::stand::{INDENT, Stand, starts_sheet};
use super::style::{LINE, Role, SHADE, Style, inches, line, units};
use super::{contents, table};

/// The mark of a list item without a number.
const BULLET: &str = "\u{2022}";

/// The room between a wide mark and the text of its item, in inches.
const MARK_GAP: f64 = 0.06;

/// The room round code, in inches.
const CODE_PADDING: f64 = 0.08;

/// The width of the line beside a quotation, in inches.
const QUOTE_LINE: f64 = 0.03;

/// The most a picture is drawn larger than its own size.
const MOST_ENLARGED: f64 = 1.5;

/// The room above a picture and above its caption, in thousandths of a point.
const ABOVE_PICTURE: u32 = 8_000;
const ABOVE_CAPTION: u32 = 4_000;

/// The room above a line across the sheet, and its height, in thousandths of a point.
const ABOVE_RULE: u32 = 8_000;
const RULE: u32 = 750;

/// The least room under the front of a report without contents, in thousandths of a point.
const UNDER_FRONT: u32 = 18_000;

/// The way through a report, band by band.
pub(super) struct Walk<'a> {
    pub(super) report: &'a Report,
    pub(super) style: &'a Style<'a>,
    pub(super) outline: Outline,
    /// Where the headings are, once that is known.
    pub(super) places: Option<&'a BTreeMap<Anchor, Place>>,
    go_on: &'a dyn Fn() -> bool,
    visit: &'a mut dyn FnMut(Band) -> Result<(), ProseError>,
    /// For each block, whether it stands on a sheet turned on its side.
    turned: Vec<bool>,
    /// The height of the bands above that stand with the next one, in thousandths of a point.
    leading: u32,
    /// The level of the list item above, and where its text begins.
    item: Option<(u8, f64)>,
    /// The least room above the next band, and whether that band starts a sheet.
    next: (u32, bool),
}

impl<'a> Walk<'a> {
    /// The way through `report`: `visit` gets each band, and `go_on` is asked before each. `places` says on which sheets the headings are, for the contents.
    pub(super) fn new(
        report: &'a Report,
        style: &'a Style<'a>,
        places: Option<&'a BTreeMap<Anchor, Place>>,
        go_on: &'a dyn Fn() -> bool,
        visit: &'a mut dyn FnMut(Band) -> Result<(), ProseError>,
    ) -> Walk<'a> {
        let turned = turned(report.blocks());
        Walk { report, style, outline: Outline::of(report), places, go_on, visit, turned, leading: 0, item: None, next: (0, false) }
    }

    /// Goes through the whole report: the front, then every block.
    pub(super) fn run(mut self) -> Result<(), ProseError> {
        contents::front(&mut self)?;
        let outline = std::mem::take(&mut self.outline);
        self.next = (UNDER_FRONT, !outline.entries().is_empty());
        let mut entries = outline.entries().iter().peekable();
        for (at, block) in self.report.blocks().iter().enumerate() {
            let entry = entries.next_if(|entry| entry.block == at);
            match block {
                Block::Text { kind, runs } => self.text(at, kind, runs, entry)?,
                Block::Table(rows) => table::bands(&mut self, at, rows)?,
                Block::Picture(picture) => self.picture(at, picture)?,
                Block::Rule => self.rule()?,
            }
            if !matches!(block, Block::Text { kind: TextKind::ListItem { .. } | TextKind::ListMore { .. }, .. }) {
                self.item = None;
            }
        }
        Ok(())
    }

    /// The width for text on a sheet, in inches.
    pub(super) fn width(&self, turned: bool) -> f64 {
        self.style.area(turned).text.width()
    }

    /// Hands `band` on, unless the caller asks to stop.
    pub(super) fn emit(&mut self, mut band: Band) -> Result<(), ProseError> {
        if !(self.go_on)() {
            return Err(ProseError::Stopped);
        }
        let (before, starts) = std::mem::take(&mut self.next);
        let extent = &mut band.extent;
        extent.before = extent.before.max(before);
        extent.starts |= starts;
        let through = self.leading.saturating_add(extent.before).saturating_add(height(extent, extent.lines));
        self.leading = if extent.leads { through } else { 0 };
        (self.visit)(band)
    }

    /// The bands of the text `runs` after the words `lead`: one, or more for a text of many sheets.
    pub(super) fn words(&mut self, lead: &str, runs: &[Run], mut stand: Stand) -> Result<(), ProseError> {
        let across = self.width(stand.turned);
        let padding = if stand.role == Role::Code { CODE_PADDING } else { 0.0 };
        let align = if stand.role == Role::Caption { Align::Center } else { Align::Left };
        let mut leftward = None;
        for (nth, spans) in Pieces::new(lead, runs, PIECE_CHARS).enumerate() {
            let leftward = *leftward.get_or_insert_with(|| stand.role != Role::Code && reads_leftward(&spans));
            let words = lay(self.style, &spans, Setting { role: stand.role, align, leftward }, Some(across - stand.indent - 2.0 * padding));
            let mut band = Band::new(Extent {
                before: if nth == 0 { stand.before } else { 0 },
                around: units(2.0 * padding),
                line: line(stand.role),
                lines: words.lines().max(stand.mark.as_ref().map_or(0, |mark| mark.words.lines())),
                again: 0,
                starts: stand.starts && nth == 0,
                leads: stand.heading,
                whole: stand.heading,
                turned: stand.turned,
            });
            match stand.role {
                Role::Code => band.behind.push(Shade { across: 0.0..across, color: SHADE, outline: None }),
                Role::Quote => {
                    let x = if leftward { across - QUOTE_LINE } else { 0.0 };
                    band.behind.push(Shade { across: x..x + QUOTE_LINE, color: LINE, outline: None });
                }
                _ => {}
            }
            if let Some(mark) = stand.mark.take() {
                let x = if leftward { across - mark.x - mark.words.width() } else { mark.x };
                band.columns.push(Column { x, ..mark });
            }
            band.columns.push(Column { x: padding + if leftward { 0.0 } else { stand.indent }, words, tag: stand.tag });
            band.anchor = stand.anchor.take();
            self.emit(band)?;
        }
        Ok(())
    }

    /// The bands of a block of text. `entry` is its entry in the contents when it is a listed heading.
    fn text(&mut self, at: usize, kind: &TextKind, runs: &[Run], entry: Option<&Entry>) -> Result<(), ProseError> {
        let mut stand = Stand::of(at, kind);
        let mut lead = String::new();
        match kind {
            TextKind::Heading { .. } => {
                stand.turned = self.turned.get(at).copied().unwrap_or(false);
                stand.starts |= self.starts_turned(at);
                if let Some(entry) = entry {
                    lead = format!("{} ", entry.number);
                    stand.anchor = Some(entry.anchor.clone());
                }
            }
            TextKind::ListItem { level, number } => {
                let text = number.map_or_else(|| BULLET.to_owned(), |number| format!("{number}."));
                let runs = [Run::plain(text)];
                let setting = Setting { role: Role::Body, align: Align::Left, leftward: false };
                let words = lay(self.style, &Pieces::new("", &runs, PIECE_CHARS).next().unwrap_or_default(), setting, None);
                let x = INDENT * f64::from(*level);
                stand.indent = x + INDENT.max(words.width() + MARK_GAP);
                stand.mark = Some(Column { x, words, tag: Tag { block: at, part: Part::ItemMark { level: *level, number: *number } } });
                self.item = Some((*level, stand.indent));
            }
            TextKind::ListMore { level } => {
                if let Some((_, indent)) = self.item.filter(|(above, _)| above == level) {
                    stand.indent = indent;
                }
            }
            TextKind::Paragraph | TextKind::Quote | TextKind::Code => {}
        }
        self.words(&lead, runs, stand)
    }

    /// The band of a picture, made as large as fits, and those of the text under it.
    fn picture(&mut self, at: usize, picture: &Picture) -> Result<(), ProseError> {
        let turned = picture.wide;
        let rooms = self.style.rooms();
        let room = if turned { rooms.turned } else { rooms.upright };
        let width = self.width(turned);
        let captioned = picture.caption.iter().any(|run| !run.text.is_empty());
        let under = if captioned { self.caption_height(&picture.caption, width).min(room / 4) } else { 0 };
        let above = if self.leading > 0 { self.leading.saturating_add(ABOVE_PICTURE).min(room / 2) } else { 0 };
        // The headings above and the text under it stay with the picture, so it takes no more than they leave of a sheet.
        let free = room.saturating_sub(above).saturating_sub(under);
        let scale = MOST_ENLARGED.min(width / picture.width).min(inches(free) / picture.height);
        let (wide, tall) = (picture.width * scale, picture.height * scale);
        let mut band = Band::new(Extent {
            before: ABOVE_PICTURE,
            line: units(tall).min(free),
            lines: 1,
            starts: self.starts_turned(at),
            leads: captioned,
            whole: true,
            turned,
            ..Extent::default()
        });
        let tag = Tag { block: at, part: Part::Figure };
        band.picture = Some(Framed { slot: picture.slot, x: (width - wide) / 2.0, width: wide, height: tall, tag });
        self.emit(band)?;
        if !captioned {
            return Ok(());
        }
        let stand = Stand::new(Tag { block: at, part: Part::Caption }, Role::Caption, ABOVE_CAPTION);
        self.words("", &picture.caption, Stand { turned, ..stand })
    }

    /// The height of the text under a picture with the room above it, in thousandths of a point; of its first piece when it is very long.
    fn caption_height(&self, caption: &[Run], width: f64) -> u32 {
        let spans = Pieces::new("", caption, PIECE_CHARS).next().unwrap_or_default();
        let setting = Setting { role: Role::Caption, align: Align::Center, leftward: false };
        line(Role::Caption).saturating_mul(lay(self.style, &spans, setting, Some(width)).lines()).saturating_add(ABOVE_CAPTION)
    }

    /// The band of a line across the sheet.
    fn rule(&mut self) -> Result<(), ProseError> {
        let mut band = Band::new(Extent { before: ABOVE_RULE, line: RULE, lines: 1, ..Extent::default() });
        band.behind.push(Shade { across: 0.0..self.width(false), color: LINE, outline: None });
        self.emit(band)
    }

    /// Whether the block at `at` is the first of those that stand together on a sheet turned on its side.
    fn starts_turned(&self, at: usize) -> bool {
        let led = at.checked_sub(1).filter(|above| self.turned.get(*above) == Some(&true)).and_then(|above| self.report.blocks().get(above));
        self.turned.get(at) == Some(&true) && !matches!(led, Some(Block::Text { .. }))
    }
}

/// For each of `blocks`, whether it stands on a sheet turned on its side: a picture that asks for it, and the headings right above such a picture.
fn turned(blocks: &[Block]) -> Vec<bool> {
    let mut turned = vec![false; blocks.len()];
    // Whether the block below stands so and takes a heading above it along.
    let mut takes_along = false;
    for (block, turned) in blocks.iter().zip(&mut turned).rev() {
        *turned = match block {
            Block::Picture(picture) => picture.wide,
            Block::Text { kind: TextKind::Heading { .. }, .. } => takes_along,
            _ => false,
        };
        takes_along = *turned && !matches!(block, Block::Text { kind, .. } if starts_sheet(kind));
    }
    turned
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/walk/tests.rs"]
mod tests;
