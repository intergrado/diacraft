//! What a shape's sheet changed that the file's own markup cannot say, so that DiaCraft's extension carries it: cells that are new or differ, and the names of those the model lost; sections the same way; and whether the shape's names or its links to a master changed.

use crate::ext::names::Gone;
use crate::ext::units::{Place, Unit};

/// What the markup of a file says of a cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Said {
    Number(f64),
    Nothing,
    /// Something that no fingerprint is kept of.
    Unjudged,
}

/// What a shape's sheet changed that the file's own markup cannot say, so that DiaCraft's extension carries it: cells that are new or differ, and the
/// names of those the model lost; sections the same way; and whether the shape's names or its links to a master changed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tier2Delta {
    pub cells: diacraft_doc::Cells,
    pub removed_cells: Vec<String>,
    pub sections: Vec<std::sync::Arc<diacraft_doc::Section>>,
    pub removed_sections: Vec<diacraft_doc::SectionKey>,
    /// `Name`, `NameU`, `Master` or `MasterShape` differs from the baseline's.
    pub fields: bool,
    /// An attribute of the shape that the data carries differs from the baseline's: a flag of a rename, or its `UniqueID` (`names::CARRIED`).
    pub attributes: bool,
    /// The rows of the text that ride differ from the baseline's, or its markers do: the text rides with its rows as the model has them.
    pub text: bool,
    /// The text is hidden and the save leaves its paragraphs with no character: the data holds the words, with their rows.
    pub hidden_text: bool,
    /// The text rides with its rows though the data of the file carries neither ([`rides_anew`](crate::write::paragraphs::runs::rides_anew)); `text` is set beside it.
    pub rides: bool,
    /// The shape holds the switch of a gradient (`FillGradientEnabled`) no more, and its fill is a plain one in the file and after the save: the data that says the switch is gone says so beside a 0.
    pub plain_fill: bool,
    /// The name the element's `draw:name` is written with, for a shape the person renamed.
    pub draw_name: Option<std::sync::Arc<str>>,
    /// The style cells with a formula, their own or an inherited one (`F="Inh"`), among [`Tier2Delta::cells`] that the save also writes as attributes, fingerprinted by what it writes.
    pub formulas_written: Vec<diacraft_doc::CellName>,
    /// The cells among [`Tier2Delta::cells`] whose attributes the file has and the save leaves as they are, fingerprinted by what they say.
    pub left_as_said: Vec<&'static str>,
    /// The cells of the shadow of the shape that a reader leaves out of the style, which says them ([`LeftOut`](crate::write::styling::left_out::LeftOut)): the save writes the shadow, and the data holds them.
    pub shadow_left_out: Vec<&'static str>,
    /// The save gives the shape another style above its own: what a reader makes of the rows of its text may be another set of cells than it was.
    pub new_parent: bool,
    /// The cells whose markup the edit of another cell writes, each with what the markup says of it then: for those the data carries or says are gone.
    pub restated: Vec<(&'static str, Said)>,
    /// The sizes of the line ends that no edit writes, each with what a read makes of another program's marker at the weight that the save writes: for those the data carries or says are gone.
    pub sizes_at_the_weight: Vec<(&'static str, Said)>,
    /// For a member of a turned or flipped group, the turn and flip cells among [`Tier2Delta::cells`] **as a read gives them**, in the group's frame. The data is written as the page
    /// shows them, and the check of the file made compares these.
    pub read_as: diacraft_doc::Cells,
    /// The shape is a member of a turned or flipped group. The markup of its element says the turn of the group, so the data never says that a turn or a flip is gone ([`Tier2Delta::let_go_of_turns`]).
    pub in_a_turned_group: bool,
    /// The lengths whose unit the file does not say yet, for the `units` of the data.
    pub units: Vec<(Place, Unit)>,
}

impl Tier2Delta {
    /// The text rides with its rows as the model has them; `anew` where the data of the file carries neither.
    pub(crate) fn text_rides(&mut self, anew: bool) {
        (self.text, self.rides) = (true, anew);
    }

    /// Takes a turn and the flips out of what the data of the shape says is `gone`, for a member of a turned or flipped group that holds none of its own: a read works them out from the element and
    /// the group.
    pub(crate) fn let_go_of_turns(&self, gone: &mut Vec<Gone>) {
        if self.in_a_turned_group {
            gone.retain(|gone| !matches!(gone, Gone::Cell(name) if ["Angle", "FlipX", "FlipY"].contains(&name.as_str())));
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.units.is_empty() && self.says_nothing_but_units()
    }

    /// Whether the edit gives the data units and nothing else, which makes the shape no shape that carries data.
    pub(crate) fn only_units(&self) -> bool {
        !self.units.is_empty() && self.says_nothing_but_units()
    }

    fn says_nothing_but_units(&self) -> bool {
        self.cells.is_empty()
            && self.removed_cells.is_empty()
            && self.sections.is_empty()
            && self.removed_sections.is_empty()
            && !self.fields
            && !self.attributes
            && !self.text
            && !self.hidden_text
            && !self.plain_fill
            && self.restated.is_empty()
            && self.sizes_at_the_weight.is_empty()
            && self.shadow_left_out.is_empty()
    }
}

/// A cell that only the extension carries: its value in the model, or its name as gone.
pub(crate) fn carry(delta: &mut Tier2Delta, name: &diacraft_doc::CellName, now: Option<&diacraft_doc::Cell>) {
    match now {
        Some(cell) => {
            delta.cells.insert(name.clone(), cell.clone());
        }
        None => delta.removed_cells.push(name.as_str().to_owned()),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/own/tier2_delta/tests.rs"]
mod tests;
