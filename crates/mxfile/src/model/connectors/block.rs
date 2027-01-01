//! A connector that draw.io draws as a wide arrow or as a pair of lines: what a style says of it, the `User` rows that hold it, and the
//! outline along the route.
//!
//! The connector stays one: its first `Geometry` section is its route, which is not drawn, and the second is the outline. Each place of the outline is a formula of the route's own rows
//! and of these `User` rows, so that it follows a new width, a new line weight and a route of the same bends. A route of other bends has other rows: whoever writes the rows of a route
//! makes the outline again with [`Block::drawn`].

mod body;
mod head;
mod kind;
mod route_point;

pub use diacraft_doc::connector_block::{KIND_ROW, OUTLINE_IX};
pub use head::Head;
pub use kind::Kind;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey};

use crate::read::geom::PX_PER_IN;
use crate::style::{Key, Style};
use body::Body;
use route_point::{points_of, trimmed};

/// The `User` row, 1 or 0, that rounds the outer side of each bend.
pub const ROUNDED_ROW: &str = "DiaCraftBlockRounded";

/// The `User` row of the width of the body, or of how far apart the two lines are. The `Controls` row of the handle that changes it has the same name.
pub const WIDTH_ROW: &str = "DiaCraftBlockWidth";

/// The `User` rows of the size and the width of the head at the begin, and of the one at the end.
const HEAD_ROWS: [[&str; 2]; 2] = [["DiaCraftBlockBeginSize", "DiaCraftBlockBeginWidth"], ["DiaCraftBlockEndSize", "DiaCraftBlockEndWidth"]];

/// The width of a wide arrow and of a pair of lines when no style gives one, in px (S-R44).
const ARROW_WIDTH: f64 = 10.0;
const LINK_WIDTH: f64 = 4.0;

/// How near two measures are that are the same, in inches: a tenth of the hundredth of a px that a file holds.
const SAME: f64 = 1.0e-5;

/// A connector that draw.io draws as a wide arrow or as a pair of lines: its measures, in inches of the drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: Kind,
    /// The outer side of each bend is round.
    pub rounded: bool,
    /// `width`: how wide the body is, or how far apart the two lines are.
    pub width: f64,
    /// The heads at the begin and at the end. A head shows while the connector has an arrow there.
    pub heads: [Head; 2],
}

/// What an outline depends on beside the measures: the cells of the connector as they are now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    /// The weight of the line, in inches of the drawing.
    pub line: f64,
    /// Whether the connector has an arrow at its begin and at its end.
    pub arrows: [bool; 2],
    /// The route's section is hidden, and the outline with it.
    pub hidden: bool,
}

/// The rows that draw an outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    /// The rows of the `Scratch` section: two of measures, then one for each point of the route.
    pub scratch: Vec<Arc<Row>>,
    /// The rows of the outline's `Geometry` section.
    pub outline: Vec<Arc<Row>>,
    /// The section's `NoShow`.
    pub no_show: Cell,
    /// The cells of the place of the handle that changes the width, on the left side of the first leg, a quarter of the way along it: `X` and `Y`, and `XDyn` and `YDyn`, which are the same
    /// place.
    pub handle: [(&'static str, Cell); 4],
}

impl Block {
    /// What draw.io draws of a connector of `style`; `None` for one it draws as a line, or as a shape this crate does not draw.
    pub(in crate::model) fn of_style(style: &Style) -> Option<Block> {
        let name = style.text(Key::Shape)?;
        let kind = match name {
            "flexArrow" | "arrowConnector" => Kind::Arrow,
            "link" => Kind::Link,
            "arrow" => Kind::Straight,
            _ => return None,
        };
        let width = match name {
            "flexArrow" => style.num(Key::Width).unwrap_or(ARROW_WIDTH),
            "link" => style.num(Key::Width).unwrap_or(LINK_WIDTH),
            _ => ARROW_WIDTH,
        };
        let heads = [true, false].map(|begin| Head::of_style(style, name, kind, begin));
        Some(Block { kind, rounded: kind != Kind::Straight && style.flag(Key::Rounded), width: inches(width), heads })
    }

    /// The block that the `User` rows of a connector hold: `text` and `number` give a cell of its sheet. `None` for a connector with no such rows, and for one whose rows hold what no
    /// writer of them writes.
    pub fn from_cells(text: impl Fn(&CellAddr) -> Option<String>, number: impl Fn(&CellAddr) -> Option<f64>) -> Option<Block> {
        let kind = Kind::of_word(&text(&user(KIND_ROW))?)?;
        let length = |name: &str| number(&user(name)).filter(|n| n.is_finite()).map(|n| n.max(0.0));
        let head = |[size, width]: [&str; 2]| Some(Head { size: length(size)?, width: length(width)? });
        let [begin, end] = HEAD_ROWS;
        Some(Block {
            kind,
            rounded: number(&user(ROUNDED_ROW)).is_some_and(|n| n != 0.0),
            width: length(WIDTH_ROW)?,
            heads: [head(begin)?, head(end)?],
        })
    }

    /// The `User` rows that hold the block, each with its value.
    pub(in crate::model) fn rows(&self) -> Vec<(&'static str, Cell)> {
        let mut rows = vec![
            (KIND_ROW, Cell::text_constant(self.kind.word())),
            (ROUNDED_ROW, Cell::number(if self.rounded { 1.0 } else { 0.0 })),
            (WIDTH_ROW, Cell::inches(self.width)),
        ];
        for ([size, width], head) in HEAD_ROWS.into_iter().zip(self.heads) {
            rows.push((size, Cell::inches(head.size)));
            rows.push((width, Cell::inches(head.width)));
        }
        rows
    }

    /// The outline along the route whose section holds the rows `route`; `make` makes a cell of a formula, the number it gives and its unit. `None` for a route that has no outline: one
    /// that cannot be read, or that has too many points.
    pub fn drawn<E>(&self, route: &[Arc<Row>], now: Now, make: impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>) -> Result<Option<Drawn>, E> {
        let Some((mut points, curved)) = points_of(route) else { return Ok(None) };
        if self.kind == Kind::Straight {
            let last = points.len().saturating_sub(1);
            points = points.into_iter().enumerate().filter(|(at, _)| *at == 0 || *at == last).map(|(_, point)| point).collect();
        } else if curved && self.kind == Kind::Arrow {
            let line = self.line(now);
            let ends = [true, false].into_iter().zip(self.heads).zip(now.arrows);
            for (begin, head) in ends.filter(|(_, shown)| *shown).map(|(end, _)| end) {
                // Half the line clear of the end, then the head, which is a line's weight longer than its size says.
                points = trimmed(points, line / 2.0 + head.size * 3.0 + line, begin);
            }
        }
        Body::new(self, &points, now, self.rounded && !curved).map(|body| body.drawn(make)).transpose()
    }

    /// The weight of the line that the outline grows with: none for a plain `arrow`.
    fn line(&self, now: Now) -> f64 {
        if self.kind == Kind::Straight || !now.line.is_finite() { 0.0 } else { now.line.max(0.0) }
    }

    /// Whether a save writes a straight arrow as a wide arrow, whose outline follows the route's points.
    pub fn follows_points(&self, name: &str, arrows: [bool; 2]) -> bool {
        self.kind == Kind::Straight && self.written(name, arrows).0 == "flexArrow"
    }

    /// What a save writes of the block, for a connector that draw.io drew as `name` and that has arrows where `arrows` says: the name of the shape, and the keys of its measures with
    /// their px. The two shapes whose measures draw.io reads from no key go back to their name while they have those measures.
    pub fn written(&self, name: &str, arrows: [bool; 2]) -> (&'static str, Vec<(&'static str, f64)>) {
        let px = |inches: f64| inches * PX_PER_IN;
        if self.kind == Kind::Link {
            return ("link", vec![("width", px(self.width))]);
        }
        let near = |a: f64, b: f64| (a - b).abs() < SAME;
        let usual = |head: &Head, size: f64| near(head.width, inches(20.0)) && near(head.size, inches(size));
        let [begin, end] = &self.heads;
        if near(self.width, inches(ARROW_WIDTH)) {
            if name == "arrow" && self.kind == Kind::Straight && arrows == [false, true] && usual(end, 10.0) {
                return ("arrow", Vec::new());
            }
            if name == "arrowConnector" && [begin, end].into_iter().all(|head| near(head.width, inches(20.0))) {
                return ("arrowConnector", vec![("startSize", px(begin.size)), ("endSize", px(end.size))]);
            }
        }
        let mut keys = vec![("width", px(self.width))];
        for (head, [size, width]) in [(begin, ["startSize", "startWidth"]), (end, ["endSize", "endWidth"])] {
            keys.extend([(size, px(head.size)), (width, px(head.width))]);
        }
        ("flexArrow", keys)
    }
}

/// The address of the `Value` of the `User` row `name`.
fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// A length of the drawing of `px`, which is 0 at the least, in inches.
fn inches(px: f64) -> f64 {
    px.max(0.0) / PX_PER_IN
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/block/tests.rs"]
mod tests;
