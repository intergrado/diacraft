//! What the Style Shape dialog's rows hold: a style's line and fill as they are typed and picked.

use diacraft_engine::doc::{CellAddr, Document, SheetRef, Value as Held};
use diacraft_units::Unit;

use crate::panes::measure::{length_text, number_text};

/// The seven rows as they are typed and picked.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Fields {
    pub(super) line_color: String,
    pub(super) weight: String,
    pub(super) line_pattern: Option<u8>,
    pub(super) line_transparency: String,
    pub(super) fill_color: String,
    pub(super) fill_pattern: Option<u8>,
    pub(super) fill_transparency: String,
}

impl Fields {
    pub(super) fn of(doc: &Document, id: u32) -> Fields {
        let resolver = diacraft_engine::doc::Resolver::new(doc);
        let held = |name: &str| {
            let found = resolver.resolve(&SheetRef::Style(id), &CellAddr::direct(name))?;
            found.value.cell.and_then(|cell| cell.value.clone())
        };
        let number = |name: &str| held(name).as_ref().and_then(Held::number);
        let color = |name: &str| held(name).map(|v| v.text().to_owned()).filter(|text| text.starts_with('#')).unwrap_or_default();
        let whole = |name: &str| number(name).filter(|n| n.fract() == 0.0 && (0.0..=255.0).contains(n)).map(|n| n as u8);
        let percent_of = |name: &str| number(name).map_or_else(String::new, |n| number_text((n * 100_000.0).round() / 1000.0));
        Fields {
            line_color: color("LineColor"),
            weight: number("LineWeight").map_or_else(String::new, |inches| length_text(inches, Unit::Point)),
            line_pattern: whole("LinePattern"),
            line_transparency: percent_of("LineColorTrans"),
            fill_color: color("FillForegnd"),
            fill_pattern: whole("FillPattern"),
            fill_transparency: percent_of("FillForegndTrans"),
        }
    }
}
