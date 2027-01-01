//! Where the title of a frame, a lane or a phase of a flowchart stands in the part, as DiaCraft draws it.

use diacraft_doc::{Cell, Value};

use crate::draw::container::page::Page;
use crate::draw::container::settings::Settings;
use crate::stencil::container::Side;
use crate::stencil::{length, length_formula, plain};

/// Two lengths of a drawing closer than this are the same, and so are two angles: another program rounds what it writes.
const SAME: f64 = 1.0e-6;

/// The room of a part's title: a strip along one side of the part, as deep as DiaCraft draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Title {
    side: Side,
    depth: f64,
    /// The width and the height of the part.
    size: (f64, f64),
}

impl Title {
    /// The title of the part `id` of the page, in the units of the drawing. `None` for one that keeps no room for a title: a frame of an early build is the box of its lists.
    pub(super) fn of(page: &Page<'_>, id: u32) -> Option<Title> {
        let settings = Settings::read(page, id).ok()?;
        let sheet = page.sheet(id)?;
        let size = (page.reader.number(&sheet, "Width"), page.reader.number(&sheet, "Height"));
        let across = if settings.heading.is_vertical() { size.0 } else { size.1 };
        let depth = settings.band.min(across);
        let is_length = |n: f64| n.is_finite() && n > 0.0;
        (is_length(size.0) && is_length(size.1) && is_length(depth)).then_some(Title { side: settings.heading, depth, size })
    }

    /// The edge of the title that what the part holds begins at, in the word other programs use.
    pub(super) fn edge(&self) -> &'static str {
        match self.side {
            Side::Top => "Bottom",
            Side::Right => "Left",
            Side::Bottom => "Top",
            Side::Left => "Right",
        }
    }

    /// The cells of a member of the group `group` that has the box of the title. **Its place and its length are formulas**, never plain numbers: a program that makes
    /// the group longer moves the title with it. A title down a side is turned a quarter, so its width runs along the side and its height is the title's depth.
    pub(super) fn cells(&self, group: u32) -> [(&'static str, Cell); 7] {
        let (width, height) = self.size;
        let half = self.depth / 2.0;
        let of_group = |formula: &str, value: f64| length_formula(&formula.replace('#', &format!("Sheet.{group}!")), value);
        let (long, angle) =
            if self.side.is_vertical() { (of_group("#Height*1", height), std::f64::consts::FRAC_PI_2) } else { (of_group("#Width*1", width), 0.0) };
        let (x, y) = match self.side {
            Side::Top => (of_group("#Width*0.5", width / 2.0), of_group("#Height-Height*0.5", height - half)),
            Side::Bottom => (of_group("#Width*0.5", width / 2.0), length_formula("Height*0.5", half)),
            Side::Left => (length_formula("Height*0.5", half), of_group("#Height*0.5", height / 2.0)),
            Side::Right => (of_group("#Width-Height*0.5", width - half), of_group("#Height*0.5", height / 2.0)),
        };
        let along = if self.side.is_vertical() { height } else { width };
        [
            ("PinX", x),
            ("PinY", y),
            ("Width", long),
            ("Height", length(self.depth)),
            ("LocPinX", length_formula("Width*0.5", along / 2.0)),
            ("LocPinY", length_formula("Height*0.5", half)),
            ("Angle", plain(angle)),
        ]
    }

    /// Whether a member whose cells hold the numbers `number` gives has the box of the title.
    pub(super) fn is_the_box_of(&self, number: impl Fn(&str) -> Option<f64>) -> bool {
        let wanted = |cell: &Cell| cell.value.as_ref().and_then(Value::number);
        let same = |held: Option<f64>, wanted: Option<f64>| matches!((held, wanted), (Some(a), Some(b)) if (a - b).abs() <= SAME * b.abs().max(1.0));
        self.cells(0).iter().all(|(name, cell)| same(number(name), wanted(cell)))
            && ["FlipX", "FlipY"].iter().all(|name| number(name).is_none_or(|n| n == 0.0))
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/draw/container/swimlane/marks/lane_masters/title/tests.rs"]
mod tests;
