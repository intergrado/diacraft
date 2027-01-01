//! What the unit tests of a report's layout share: reports made in a line, their sheets, and the words on them.

use diacraft_fonts::FontDb;
use diacraft_report::{Anchor, Block, Report, Run, TextKind};
use diacraft_text::{Laid, Line};

use crate::prose::{Item, Plan, ProseOptions, Sheet, Tag, plan, sheets};

/// A text on a sheet: what it is, its lines in words, and the place of its layout.
pub(crate) struct Text<'s> {
    pub(crate) tag: Tag,
    pub(crate) lines: Vec<String>,
    pub(crate) laid: &'s Laid,
    pub(crate) at: kurbo::Point,
}

impl Text<'_> {
    /// Where the first line begins and how far down its top is, in inches on the sheet.
    pub(crate) fn corner(&self) -> (f64, f64) {
        let first = self.laid.lines.first().unwrap();
        (self.at.x + first.x, self.at.y - first.top)
    }

    /// How far down the sheet the last line ends.
    pub(crate) fn bottom(&self) -> f64 {
        self.at.y - self.laid.lines.last().unwrap().bottom
    }
}

/// A report of `blocks` without a front.
pub(crate) fn report(blocks: Vec<Block>) -> Report {
    let mut report = Report::default();
    for block in blocks {
        report.push(block).unwrap();
    }
    report
}

pub(crate) fn text(kind: TextKind, text: &str) -> Block {
    Block::Text { kind, runs: vec![Run::plain(text)] }
}

pub(crate) fn paragraph(words: &str) -> Block {
    text(TextKind::Paragraph, words)
}

/// A listed heading with the anchor `h-` and `id`.
pub(crate) fn heading(level: u8, words: &str, id: u32) -> Block {
    text(TextKind::Heading { level, anchor: Some(Anchor::new("h", &[id])), listed: true }, words)
}

/// The plan of `report` on `options`, and all its sheets, in the bundled faces.
pub(crate) fn on_paper(report: &Report, options: &ProseOptions) -> (Plan, Vec<Sheet>) {
    let db = FontDb::bundled();
    let plan = plan(report, &db, options, &|| true).unwrap();
    let mut given = Vec::new();
    sheets(report, &db, options, &plan, &|| true, &mut |sheet| {
        given.push(sheet);
        Ok(())
    })
    .unwrap();
    assert_eq!(given.len(), plan.sheets, "a sheet is given for each that is planned");
    (plan, given)
}

/// The texts of `sheet`, in order.
pub(crate) fn texts(sheet: &Sheet) -> Vec<Text<'_>> {
    sheet
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { laid, source, at, tag } => {
                Some(Text { tag: *tag, lines: laid.lines.iter().map(|line| words_of(line, source)).collect(), laid, at: *at })
            }
            _ => None,
        })
        .collect()
}

/// The characters of `source` that `line` holds, without the blanks at its end.
pub(crate) fn words_of(line: &Line, source: &str) -> String {
    let words: String = source.chars().skip(line.chars.start).take(line.chars.len()).collect();
    words.trim_end().to_owned()
}
