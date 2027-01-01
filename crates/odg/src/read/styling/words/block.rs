//! The block of the words of one shape, as its markup says it.

use std::sync::Arc;

use super::{Area, DOWN_CELLS, Down, Fit, Holder, Place, WordsSaid, down_block};
use diacraft_doc::block_pin::laid_local_pin;

/// The cells of a text block that say whether its words stay on one line and where the line stands.
pub(crate) const BLOCK_CELLS: [&str; 3] = ["TxtWidth", "TxtPinX", "TxtLocPinX"];

/// The width of the words set on one line, with the two margins.
const WORDS: &str = "TEXTWIDTH(TheText)";

/// How wide the box round a connector's path is.
const ACROSS: &str = "ABS(EndX-BeginX)";

/// The block of the words of one shape, as its markup says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WordBlock {
    holder: Holder,
    said: WordsSaid,
    area: Option<Arc<Area>>,
    /// The alignments of words that run down, whose cells are those along the columns.
    down: Option<Down>,
}

/// The formulas of [`WordBlock::names`], in their order: `None` for a cell there is none of.
pub(crate) type Formulas = [Option<String>; 3];

impl WordBlock {
    /// The block of a shape whose element is a `holder` and whose chain of styles says `said`.
    pub(crate) fn of(holder: Holder, said: WordsSaid, area: Option<Arc<Area>>) -> WordBlock {
        WordBlock { holder, said, area, down: None }
    }

    /// The same block of words that run down with the alignments `down`, or of words that run across for `None`.
    pub(crate) fn turned(self, down: Option<Down>) -> WordBlock {
        WordBlock { down, ..self }
    }

    /// The alignments of words that run down, `None` for words that run across.
    pub(crate) fn down(&self) -> Option<Down> {
        self.down
    }

    /// Whether the words that run down keep to one column.
    pub(crate) fn keeps_to_one_column(&self) -> bool {
        down_block::keeps_to_one_column(self.holder, self.said)
    }

    /// The cells that the formulas of the block are of, in their order.
    pub(crate) fn names(&self) -> [&'static str; 3] {
        if self.down.is_some() { DOWN_CELLS } else { BLOCK_CELLS }
    }

    /// The first rectangle that the custom shape gives its words, which shapes of one outline share.
    pub(crate) fn area(&self) -> Option<&Arc<Area>> {
        self.area.as_ref()
    }

    /// The element that holds the words.
    pub(crate) fn holder(&self) -> Holder {
        self.holder
    }

    /// Whether the chain of styles says that the words of a custom shape break.
    pub(crate) fn breaks(&self) -> Option<bool> {
        self.said.breaks
    }

    /// Whether the block is the same once the style sheets above the shape say another of its words ([`WordsSaid::stands_on`]).
    pub(crate) fn stands_on(&self, above: [WordsSaid; 2]) -> bool {
        self.said.stands_on(above)
    }

    /// Whether the words are left as they are: they break and nothing places them, they are stretched over their area, or their lines run down the height.
    pub(crate) fn is_plain(&self) -> bool {
        if self.said.fit == Some(Fit::Stretch) {
            return true;
        }
        match self.down {
            Some(down) => !self.keeps_to_one_column() && down.along.is_none(),
            None => self.said.vertical == Some(true) || !(self.is_one_line() || self.stated().is_some()),
        }
    }

    /// The same block once a save has held the frame of the shape (`draw:auto-grow-height="false"`), which counts for a custom shape alone.
    pub(crate) fn with_held_frame(self) -> WordBlock {
        WordBlock { said: WordsSaid { grows_high: Some(false), ..self.said }, ..self }
    }

    /// The block of the words in the custom shape that a save writes in place of the element, on the same styles, with the frame held and `fo:wrap-option` saying whether the words break.
    pub(crate) fn as_custom(&self, breaks: bool) -> WordBlock {
        WordBlock { holder: Holder::Custom, said: WordsSaid { breaks: Some(breaks), ..self.said }, area: None, down: self.down }.with_held_frame()
    }

    /// The formulas the markup gives [`WordBlock::names`], in their order, each `None` where it gives the cell none. `flips` are the shape's mirrors: exactly one of the two changes the side of the area that
    /// words stand at, and the pin of the block is at the other edge on a mirrored axis of it, since the whole block is mirrored with the shape.
    pub(crate) fn formulas(&self, flips: (bool, bool)) -> Formulas {
        if self.is_plain() {
            return Formulas::default();
        }
        if let Some(down) = self.down {
            return down_block::formulas(self.holder, self.said, down, self.area.as_deref(), flips.1);
        }
        let (width, place) = self.width_and_place();
        let [pin, local] = match self.holder {
            Holder::Connector => [None, local_pin_of_connector(turned_over(place, flips.0))],
            _ => [self.pin(place, flips.0 != flips.1), local_pin(turned_over(place, flips.0))],
        };
        [Some(width), pin, local]
    }

    /// The values of the formulas while the words are as wide as the area, in the unit of `sides`: how wide the area is, and where its left and right sides are across the frame. For words that run
    /// down, the sides are how high the area is, and where its bottom and top are up the frame.
    pub(crate) fn values(&self, flips: (bool, bool), sides: [f64; 3]) -> [f64; 3] {
        if let Some(down) = self.down {
            return down_block::values(down, sides, flips.1);
        }
        let [width, left, right] = sides;
        let (_, place) = self.width_and_place();
        let [near, far] = if flips.0 != flips.1 { [right, left] } else { [left, right] };
        let [pin, local] = match place {
            Place::Left => [near, 0.0],
            Place::Right => [far, width],
            Place::Center | Place::Justify => [f64::midpoint(left, right), width / 2.0],
        };
        [width, pin, if self.holder == Holder::Connector { width / 2.0 } else { laid_local_pin(local, width, flips.0) }]
    }

    /// The place its style names, if it names one.
    fn stated(&self) -> Option<Place> {
        self.said.place.and_then(Place::stated)
    }

    /// Whether the words wrap at the box of a shape that is no text frame (`draw:fit-to-contour`).
    pub(crate) fn fits_the_contour(&self) -> bool {
        self.said.contour == Some(true) && matches!(self.holder, Holder::Custom | Holder::Plain)
    }

    /// Whether the words stay on one line.
    fn is_one_line(&self) -> bool {
        if self.fits_the_contour() {
            return false;
        }
        let shrinks = self.said.fit == Some(Fit::Shrink);
        match self.holder {
            Holder::Custom => self.said.breaks == Some(false) && !shrinks,
            Holder::TextBox => self.said.grows_wide == Some(true),
            Holder::Plain | Holder::Connector => !shrinks,
        }
    }

    /// The width of the area.
    fn area_width(&self) -> &str {
        match (&self.area, self.holder) {
            (_, Holder::Connector) => ACROSS,
            (Some(area), _) => &area.width,
            (None, _) => "Width",
        }
    }

    /// The formula of the block's width, and where the block stands.
    fn width_and_place(&self) -> (String, Place) {
        let area = self.area_width();
        if !self.is_one_line() {
            return (format!("MIN({area},{WORDS})"), self.stated().unwrap_or(Place::Center));
        }
        if let Some(place) = self.stated() {
            return (WORDS.to_owned(), place);
        }
        // A block as wide as its area hangs over it on both sides where the shape grows with its words, and else as the shape's own alignment says.
        let at_least_the_area = format!("MAX({area},{WORDS})");
        match self.holder {
            Holder::Custom if self.said.grows_high != Some(false) => (WORDS.to_owned(), Place::Center),
            Holder::TextBox => (at_least_the_area, Place::Center),
            _ if self.said.centred == Some(true) => (at_least_the_area, Place::Center),
            _ => (at_least_the_area, Place::Left),
        }
    }

    /// The formula of `TxtPinX`. A mirror turns the area over and not the letters: words at the left stand at the side of the area that the outline has at its right.
    fn pin(&self, place: Place, mirrored: bool) -> Option<String> {
        let left = match place {
            Place::Left => !mirrored,
            Place::Right => mirrored,
            Place::Center | Place::Justify => return self.area.as_ref().map(|area| area.middle.clone()),
        };
        Some(match (&self.area, left) {
            (Some(area), true) => area.left.clone(),
            (Some(area), false) => area.right.clone(),
            (None, true) => "Width*0".to_owned(),
            (None, false) => "Width*1".to_owned(),
        })
    }
}

/// The place whose own pin a block at `place` takes when the axis along it is mirrored: the other edge of the block.
fn turned_over(place: Place, mirrored: bool) -> Place {
    match place {
        Place::Left if mirrored => Place::Right,
        Place::Right if mirrored => Place::Left,
        place => place,
    }
}

/// The formula of `TxtLocPinX` of a block at `place`.
fn local_pin(place: Place) -> Option<String> {
    match place {
        Place::Left => Some("TxtWidth*0".to_owned()),
        Place::Right => Some("TxtWidth*1".to_owned()),
        Place::Center | Place::Justify => None,
    }
}

/// The same on a connector, whose pin stays where its label stands.
fn local_pin_of_connector(place: Place) -> Option<String> {
    match place {
        Place::Left => Some(format!("{ACROSS}*0.5")),
        Place::Right => Some(format!("TxtWidth-{ACROSS}*0.5")),
        Place::Center | Place::Justify => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/styling/words/block/tests.rs"]
mod tests;
