//! The look of a shape that follows a `Theme` style whose cells the file does not say.

use diacraft_doc::{Cell, CellName, FormulaSlot, Text, TextPart};

use super::super::shape_state::ShapeRead;
use crate::error::OdgError;
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::read::Reader;

/// The style sheet that gives the shapes of a drawing the look of its theme.
const THEME: &str = "Theme";

/// The cells of the look that the markup says and that a shape has from the theme.
const LOOK: [&str; 26] = [
    "FillForegnd",
    "FillForegndTrans",
    "FillBkgnd",
    "FillBkgndTrans",
    "FillPattern",
    "LineCap",
    "LineColor",
    "LineColorTrans",
    "LinePattern",
    "LineWeight",
    "BeginArrow",
    "BeginArrowSize",
    "EndArrow",
    "EndArrowSize",
    "Rounding",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwType",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShdwPattern",
    "VerticalAlign",
    "TopMargin",
    "BottomMargin",
    "LeftMargin",
    "RightMargin",
];

/// The cells of a gradient.
const GRADIENT: [&str; 3] = ["FillGradientEnabled", "FillGradientDir", "FillGradientAngle"];

/// The sections whose rows are of the look.
const ROWS: [&str; 4] = ["Character", "Paragraph", "Tabs", "FillGradient"];

/// **Gives a shape that follows the `Theme` style the look the markup says, in a file that does not say the cells of that style.** DiaCraft's document file alone says them, and the save of another program
/// drops it, as LibreOffice's does; a flat drawing has none. The style is then empty, and what DiaCraft's data says the shape does not hold (`gone`) would be lost to the shape. Each such cell is read
/// as an inherited one with the value of the markup: the shape shows it, and follows the theme once one is applied again. The rows of a text and of a gradient are the markup's, as the shape's own; a text
/// with fields keeps the rows that DiaCraft's data says, which its fields name, and so do words that are hidden, which the markup has none of.
pub(super) fn look_of_the_markup(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, tier2: &mut Tier2) -> Result<(), OdgError> {
    if r.marks.says_the_theme() {
        return Ok(());
    }
    let set = state.cx.set;
    let followed = state.graphic.and_then(|graphic| state.cx.res.link(r, set, graphic)).and_then(|at| set.get(at));
    if !followed.is_some_and(|style| style.name == THEME) {
        return Ok(());
    }
    r.take_items(tier2.gone.len().saturating_add(tier2.sections.len()))?;
    let markup = &state.sheet.cells;
    let of_the_look = |name: &str| LOOK.contains(&name) || GRADIENT.contains(&name);
    for gone in &tier2.gone {
        if let Gone::Cell(name) = gone
            && of_the_look(name)
            && let Some(cell) = markup.get(name.as_str())
        {
            tier2.cells.insert(CellName::new(name), Cell { formula: FormulaSlot::Inherit, ..cell.clone() });
        }
    }
    tier2.gone.retain(|gone| match gone {
        Gone::Cell(name) => !of_the_look(name),
        Gone::Section(key) => !ROWS.contains(&key.name.as_str()),
        _ => true,
    });
    let hidden = tier2.text.as_ref().is_some_and(has_words) && !state.shape.text.as_deref().is_some_and(has_words);
    if tier2.text.is_some() && !hidden && !tier2.sections.iter().any(|section| section.name.as_str() == "Field") {
        tier2.text = None;
        tier2.sections.retain(|section| !Tier2::TEXT_ROWS.contains(&section.name.as_str()));
    }
    Ok(())
}

/// Whether a text holds a character, shown or hidden.
pub(in crate::read::elements::shapes::frame_shows) fn has_words(text: &Text) -> bool {
    text.parts
        .iter()
        .any(|part| matches!(part, TextPart::Chars(chars) | TextPart::Hidden(chars) | TextPart::Fld { text: chars, .. } if !chars.is_empty()))
}
