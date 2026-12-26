//! A band across the sheet: texts side by side or a picture, with what lies behind them.

use std::ops::Range;

use diacraft_report::Anchor;
use diacraft_text::Rgba;
use kurbo::{Point, Rect, Vec2};

use super::breaks::{Extent, height};
use super::flow::Words;
use super::sheet::{Item, LinkTo, Part, Tag};
use super::style::inches;

/// What stands between two breaks, laid out. Its places across are in inches from the left of the room for text.
pub(super) struct Band {
    /// The heights, for the breaks. The lines of every column are as tall as it says.
    pub(super) extent: Extent,
    pub(super) columns: Vec<Column>,
    /// What lies behind the texts of each piece, drawn in this order.
    pub(super) behind: Vec<Shade>,
    pub(super) picture: Option<Framed>,
    /// The name a link goes to.
    pub(super) anchor: Option<Anchor>,
    /// Where a click anywhere on the band goes, over the width given.
    pub(super) link: Option<(LinkTo, f64)>,
    /// Whether the band is the header row that is shown again above the rows that follow.
    pub(super) heads: bool,
}

/// A text of a band.
pub(super) struct Column {
    /// The left side of the frame of the layout.
    pub(super) x: f64,
    pub(super) words: Words,
    pub(super) tag: Tag,
}

/// A rectangle as tall as a piece of its band.
pub(super) struct Shade {
    pub(super) across: Range<f64>,
    pub(super) color: Rgba,
    /// The width of its outline; none when it is filled.
    pub(super) outline: Option<f64>,
}

/// A picture of a band.
pub(super) struct Framed {
    pub(super) slot: u32,
    pub(super) x: f64,
    pub(super) width: f64,
    pub(super) height: f64,
    pub(super) tag: Tag,
}

impl Band {
    /// A band of the heights `extent` with nothing in it.
    pub(super) fn new(extent: Extent) -> Band {
        Band { extent, columns: Vec::new(), behind: Vec::new(), picture: None, anchor: None, link: None, heads: false }
    }

    /// Puts the lines `lines` of the band on a sheet, their upper left corner at `corner`. A band that is shown `again` is decoration, and nothing in it is followed.
    pub(super) fn put(&self, lines: Range<u32>, corner: Point, again: bool, items: &mut Vec<Item>) {
        let of_column = lines.start as usize..lines.end as usize;
        let tall = inches(height(&self.extent, lines.end.saturating_sub(lines.start)));
        if let Some(anchor) = self.anchor.as_ref().filter(|_| lines.start == 0 && !again) {
            items.push(Item::Destination { anchor: anchor.clone(), y: corner.y });
        }
        for shade in &self.behind {
            let rect = Rect::new(shade.across.start, 0.0, shade.across.end, tall) + corner.to_vec2();
            items.push(match shade.outline {
                Some(width) => Item::Stroke { rect, color: shade.color, width },
                None => Item::Fill { rect, color: shade.color },
            });
        }
        if let Some(picture) = self.picture.as_ref().filter(|_| lines.start == 0) {
            let rect = Rect::new(picture.x, 0.0, picture.x + picture.width, picture.height) + corner.to_vec2();
            items.push(Item::Picture { slot: picture.slot, rect, tag: picture.tag });
        }
        let first_line = corner + Vec2::new(0.0, inches(self.extent.around) / 2.0);
        for column in &self.columns {
            put_column(column, of_column.clone(), first_line, again, items);
        }
        if let Some((to, width)) = self.link.as_ref().filter(|_| !again) {
            items.push(Item::Link { rects: vec![Rect::new(0.0, 0.0, *width, tall) + corner.to_vec2()], to: to.clone() });
        }
    }
}

/// Puts the lines `lines` of `column` on a sheet, the first of them under `corner`, with their links.
fn put_column(column: &Column, lines: Range<usize>, corner: Point, again: bool, items: &mut Vec<Item>) {
    let Some(laid) = column.words.part(lines) else { return };
    let Some(top) = laid.lines.first().map(|line| line.top) else { return };
    let at = Point::new(corner.x + column.x, corner.y + top);
    let links = if again { Vec::new() } else { column.words.links(&laid) };
    let tag = if again { Tag { part: Part::Decoration, ..column.tag } } else { column.tag };
    items.push(Item::Text { laid, source: column.words.source.clone(), at, tag });
    for (to, rects) in links {
        let on_sheet = |rect: Rect| Rect::new(at.x + rect.x0, at.y - rect.y1, at.x + rect.x1, at.y - rect.y0);
        items.push(Item::Link { rects: rects.into_iter().map(on_sheet).collect(), to });
    }
}
