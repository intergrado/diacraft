//! The headings of an exported table of an organization chart: `orgchart.export` writes them, and `orgchart.import`
//! and the wizard read a file that has them with no mapping.

use diacraft_data::Cell;

use super::{MAX_PROPERTIES, Mapping};
use crate::draw::relayout::org::REFERENCE_KINDS;
use crate::stencil::hooks::Kind;

/// The headings every exported file has, in their order: the identifier, the six fields of a card in the order of the alphabet, the manager's
/// identifier and the kind of card.
pub(crate) const HEADINGS: [&str; 9] = ["Unique_ID", "Calendar", "Department", "E-Mail", "Name", "Telephone", "Title", "Reports_To", "Master_Shape"];

/// The mapping that `headings` name, in any letter case: `None` unless `Unique_ID`, `Reports_To` and `Name` are among them. Every other column but
/// `Master_Shape` is Shape Data, at most the import's most.
pub fn recognized(headings: &[String]) -> Option<Mapping> {
    let at = |word: &str| headings.iter().position(|heading| heading.trim().eq_ignore_ascii_case(word));
    let [identifier, _, _, _, name, _, title, reports_to, master_shape] = HEADINGS.map(at);
    let (identifier, reports_to, name) = (identifier?, reports_to?, name?);
    let other = |i: &usize| *i != identifier && *i != reports_to && Some(*i) != master_shape;
    let properties = (0..headings.len()).filter(other).take(MAX_PROPERTIES).collect();
    Some(Mapping { identifier, reports_to, name, title, properties, master_shape })
}

/// The number of `Master_Shape` for the kind of position `kind`: its place in [`REFERENCE_KINDS`], the one table the export and the import share.
pub(crate) fn number_of(kind: &str) -> Option<usize> {
    REFERENCE_KINDS.iter().position(|word| word.eq_ignore_ascii_case(kind.trim()))
}

/// The kind of position a cell of `Master_Shape` names: a number cell, or a text that is exactly one of the numbers. Anything else names none.
pub(crate) fn kind_of(cell: &Cell) -> Option<Kind> {
    let is = |n: usize| match cell {
        Cell::Number(number) => u32::try_from(n).is_ok_and(|n| (f64::from(n) - number).abs() < f64::EPSILON),
        Cell::Text(text) => text.trim() == n.to_string(),
        _ => false,
    };
    let number = (0..REFERENCE_KINDS.len()).find(|&n| is(n))?;
    Kind::of_word(REFERENCE_KINDS.get(number)?)
}
