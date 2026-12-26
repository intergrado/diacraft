//! The second pass: puts each band where the plan says and gives the finished sheets away.

use kurbo::Point;

use super::band::Band;
use super::contents::foot;
use super::lay::Plan;
use super::prose_error::ProseError;
use super::sheet::{Item, Sheet};
use super::style::Style;

/// The sheet being filled, and what it takes to finish it.
pub(super) struct Press<'a> {
    style: &'a Style<'a>,
    /// The title, shown at the foot of a sheet.
    title: &'a str,
    plan: &'a Plan,
    go_on: &'a dyn Fn() -> bool,
    sink: &'a mut dyn FnMut(Sheet) -> Result<(), ProseError>,
    /// The index of the next band, and of the next piece of the plan.
    band: usize,
    piece: usize,
    /// The index of the sheet being filled, and what stands on it.
    sheet: usize,
    items: Vec<Item>,
    /// The header row of the table that the bands are in.
    header: Option<Band>,
}

impl<'a> Press<'a> {
    /// A press for the sheets of `plan`, which go to `sink`.
    pub(super) fn new(
        style: &'a Style<'a>,
        title: &'a str,
        plan: &'a Plan,
        go_on: &'a dyn Fn() -> bool,
        sink: &'a mut dyn FnMut(Sheet) -> Result<(), ProseError>,
    ) -> Press<'a> {
        Press { style, title, plan, go_on, sink, band: 0, piece: 0, sheet: 0, items: Vec::new(), header: None }
    }

    /// Puts the next band of the report on its sheets.
    pub(super) fn put(&mut self, band: Band) -> Result<(), ProseError> {
        let plan = self.plan;
        while let Some(piece) = plan.breaks.pieces.get(self.piece).filter(|piece| piece.band == self.band) {
            self.piece = self.piece.saturating_add(1);
            while self.sheet < piece.sheet {
                self.give()?;
            }
            let turned = self.turned();
            let left = self.style.area(turned).text.x0;
            if let Some(header) = self.header.as_ref().filter(|_| piece.again) {
                header.put(0..header.extent.lines, Point::new(left, self.style.down(turned, 0)), true, &mut self.items);
            }
            band.put(piece.lines.clone(), Point::new(left, self.style.down(turned, piece.y)), false, &mut self.items);
        }
        self.band = self.band.saturating_add(1);
        if band.heads {
            self.header = Some(band);
        }
        Ok(())
    }

    /// Gives away the last sheet.
    pub(super) fn finish(mut self) -> Result<(), ProseError> {
        while self.sheet < self.plan.sheets {
            self.give()?;
        }
        Ok(())
    }

    /// Whether the sheet being filled is turned on its side.
    fn turned(&self) -> bool {
        self.plan.breaks.sheets.get(self.sheet).copied().unwrap_or(false)
    }

    /// Finishes the sheet being filled, gives it away and begins the next.
    fn give(&mut self) -> Result<(), ProseError> {
        if !(self.go_on)() {
            return Err(ProseError::Stopped);
        }
        let turned = self.turned();
        let number = self.sheet.saturating_add(1);
        let mut items = std::mem::take(&mut self.items);
        foot(self.style, self.title, turned, number, self.plan.sheets, &mut items);
        let paper = self.style.area(turned).paper;
        self.sheet = number;
        (self.sink)(Sheet { width: paper.width, height: paper.height, number, items })
    }
}
