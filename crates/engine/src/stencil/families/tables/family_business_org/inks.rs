//! The parts of a card that a theme colours (`docs/commands/themes.md`): the band, the rule or the bar that carries the rank's ink, and the card's edge. The white body, the frame of the
//! picture and the words on the body keep the inks of the look.
//!
//! **A band takes the theme's fill**, and the words on it the theme's colour for that fill. A band is never white, as the card is: where the style of a kind fills a shape white in some variant of a theme, its
//! band has a style that does in none ([`band_style`]). **A rule or a bar takes the theme's line colour**, as the edge does. **A vacancy has the theme's neutral grey** for all of them, as it is grey with no
//! theme. The looks whose whole card is coloured (Shaded, Round, Raised and Compact) stay as they are drawn.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, ShapeType, Sheet, Value};

use super::look::{Design, Fill, position};
use super::spec::{Kind, Look, Org};
use crate::formatting::Rgb;
use crate::stencil::hooks::org::band;
use crate::stencil::theme_call::{Asks, Quick, call, words_of_the_group};
use crate::stencil::{MasterSpec, put};

/// Has the parts of the position `shape` that a theme colours ask the page's theme. Nothing for a look that has none, and for a master that is no position.
pub(super) fn ask_the_theme(spec: &MasterSpec, org: &Org, shape: &mut Shape) {
    if !org.kind.is_position() || matches!(org.look, Look::Shaded | Look::Round | Look::Raised | Look::Compact) {
        return;
    }
    let design = position(org.look, org.kind, (spec.width, spec.height));
    let on_the_card = card_band(org.look, &design);
    let quick = Quick { words: on_the_card.is_some(), ..quick(org.kind) };
    let (edge, ground) = if org.kind == Kind::Vacancy { (Asks::Grey, Asks::PaleGrey) } else { (Asks::Line, Asks::Fill) };
    let sheet = Arc::make_mut(&mut shape.sheet);
    number(sheet, quick);
    if let Some((ink, ..)) = design.card.line {
        put(&mut sheet.cells, "LineColor", call(edge, ink));
    }
    if let Some(ink) = on_the_card {
        band_style(sheet, org.kind);
        put(&mut sheet.cells, "FillForegnd", call(ground, ink));
        colour_words(sheet, call(Asks::Words, design.card.text.1));
    }
    for (n, member) in design.members.iter().enumerate() {
        // The panel of a tall Stack card, which is its first member, is its white body.
        let Some(ink) = member.fill.filter(|_| member.part == "look" && (n > 0 || on_the_card.is_none())) else { continue };
        let Some(part) = shape.children.get_mut(n).map(Arc::make_mut) else { continue };
        let is_group = part.kind == ShapeType::Group;
        let sheet = Arc::make_mut(&mut part.sheet);
        if is_group {
            follow_the_page(sheet);
        }
        number(sheet, quick);
        let is_band = n == 0 && matches!(org.look, Look::Stack | Look::Tab | Look::Split);
        if is_band {
            band_style(sheet, org.kind);
        }
        put(&mut sheet.cells, "FillForegnd", call(if is_band { ground } else { edge }, ink));
    }
    // The name stands on the card's band with the title, though the member that holds it is the rule over the band. It draws no fill, so it has the colour of the title.
    let name = band(org.look, org.kind).filter(|_| on_the_card.is_some()).and_then(|at| shape.children.get_mut(at));
    if let Some(name) = name.and_then(|held| Arc::make_mut(held).children.get_mut(0)) {
        colour_words(Arc::make_mut(&mut Arc::make_mut(name).sheet), words_of_the_group(shape.id, design.card.text.0));
    }
}

/// The Quick Style of a card by its kind (M13 of the family that was read): the bands of two ranks differ on a theme.
const fn quick(kind: Kind) -> Quick {
    let place = match kind {
        Kind::Position => 100,
        Kind::Executive | Kind::Staff => 101,
        Kind::Manager => 102,
        _ => 103,
    };
    Quick { colour: place, matrix: place, words: false }
}

/// Gives a band the style of its fill: the kind's own where that is a colour in every variant of a theme, and else style 1 or 2 of the theme, the full colour or a light tint, which no variant changes. The
/// default variant looks the same with both, but for the kinds of number 103, whose own style is white there.
fn band_style(sheet: &mut Sheet, kind: Kind) {
    let style = match kind {
        Kind::Executive | Kind::Staff => return,
        Kind::Manager => "1",
        _ => "2",
    };
    put(&mut sheet.cells, "QuickStyleFillMatrix", Cell::constant(Value::from_text(style)));
}

/// The ink of the band where it is the card's own fill, as on a tall Stack card, whose white panel is a member.
fn card_band(look: Look, design: &Design) -> Option<Rgb> {
    match design.card.fill {
        Fill::Solid(ink) if look == Look::Stack && ink != Rgb(255, 255, 255) => Some(ink),
        _ => None,
    }
}

/// A group follows no style, so its sheet says itself that the page's theme answers.
fn follow_the_page(sheet: &mut Sheet) {
    for (name, value) in crate::theme::selection_numbers() {
        put(&mut sheet.cells, name, Cell::constant(Value::from_text(value)));
    }
}

fn number(sheet: &mut Sheet, quick: Quick) {
    quick.cells().for_each(|(name, cell)| put(&mut sheet.cells, name, cell));
}

/// Gives the first run of the words the colour of `cell`.
fn colour_words(sheet: &mut Sheet, cell: Cell) {
    let written = sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"), cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_business_org/inks/tests.rs"]
mod tests;
