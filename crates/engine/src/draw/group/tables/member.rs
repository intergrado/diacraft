//! What an edit changed of one member of a table's group.

use diacraft_doc::{Cell, FormulaSlot, MemberMark, Section, Shape, Sheet, TextPart};

/// The sections that say how words look.
const WORD_SECTIONS: [&str; 4] = ["Paragraph", "Character", "Tabs", "Field"];

/// The cells that say where a member is and how large.
const PLACE: [&str; 9] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];

/// What changed of a member: the first of these that did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Change {
    /// Nothing but what the ties to the group work out, and the layer the table gives it.
    None,
    /// Its place or size.
    Place,
    /// Anything else, which a table's member may not change.
    Look,
    /// Its words or their looks, and nothing else.
    Words,
}

/// Whether the member is the shape of the lines of one look.
pub(super) fn is_lines(member: &Shape) -> bool {
    matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Lines))
}

/// What changed from `was` to `now`.
pub(super) fn changed(was: &Shape, now: &Shape) -> Change {
    if PLACE.iter().any(|name| !same_cell(was.sheet.cell(name), now.sheet.cell(name))) {
        return Change::Place;
    }
    let mut other = was.clone();
    other.sheet = now.sheet.clone();
    other.text = now.text.clone();
    if other != *now || !same_looks(&was.sheet, &now.sheet) {
        return Change::Look;
    }
    if !same_words(was, now) {
        return Change::Words;
    }
    Change::None
}

/// Whether two cells say the same: the same formula (whatever it came to), or the same cell.
pub(super) fn same_cell(was: Option<&Cell>, now: Option<&Cell>) -> bool {
    match (was, now) {
        (Some(was), Some(now)) => match (&was.formula, &now.formula) {
            (FormulaSlot::Local(a), FormulaSlot::Local(b)) => a.source == b.source,
            _ => was == now,
        },
        (None, None) => true,
        _ => false,
    }
}

/// The characters and markers, with the rows that give them their look. What a field shows is worked out, and is no change.
pub(super) fn same_words(was: &Shape, now: &Shape) -> bool {
    let parts = |shape: &Shape| {
        let parts = shape.text.as_ref().map(|text| text.parts.clone()).unwrap_or_default();
        parts
            .into_iter()
            .map(|part| match part {
                TextPart::Fld { ix, .. } => TextPart::Fld { ix, text: "".into() },
                part => part,
            })
            .collect::<Vec<_>>()
    };
    if parts(was) != parts(now) {
        return false;
    }
    let sections = |sheet: &Sheet| {
        sheet.sections.iter().filter(|s| WORD_SECTIONS.contains(&s.name.as_str()) && s.name.as_str() != "Field").cloned().collect::<Vec<_>>()
    };
    let (a, b) = (sections(&was.sheet), sections(&now.sheet));
    a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| same_section(a, b))
}

/// Whether the cells and the other sections say the same.
fn same_looks(was: &Sheet, now: &Sheet) -> bool {
    let names = was.cells.keys().chain(now.cells.keys()).filter(|name| !matches!(name.as_str(), "LayerMember" | "NoProofing"));
    for name in names {
        if !same_cell(was.cell(name.as_str()), now.cell(name.as_str())) {
            return false;
        }
    }
    let sections = |sheet: &Sheet| sheet.sections.iter().filter(|s| !WORD_SECTIONS.contains(&s.name.as_str())).cloned().collect::<Vec<_>>();
    let (a, b) = (sections(was), sections(now));
    a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| same_section(a, b)) && was.links == now.links
}

/// Two sections of one name, number and rows, their cells by the rule of [`same_cell`].
fn same_section(a: &Section, b: &Section) -> bool {
    let same_cells = |a: &diacraft_doc::Cells, b: &diacraft_doc::Cells| {
        a.len() == b.len() && a.iter().all(|(name, cell)| same_cell(Some(cell), b.get(name.as_str())))
    };
    a.name == b.name
        && a.ix == b.ix
        && a.del == b.del
        && same_cells(&a.cells, &b.cells)
        && a.rows.len() == b.rows.len()
        && a.rows
            .iter()
            .zip(&b.rows)
            .all(|(a, b)| a.ix == b.ix && a.name == b.name && a.row_type == b.row_type && a.del == b.del && same_cells(&a.cells, &b.cells))
}
