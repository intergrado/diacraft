//! The list of `units` of a shape the save writes anew: the unit the reader gives
//! each length is that of the attribute it is written in, worked out from what the writer does, with no read of the file made. Where the writer may have
//! written one of two units, a length of the model that has another than either is named: a token the reader has no need of puts a unit the cell has
//! already, and a token left out loses the unit.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{OdfShape, Section, Shape};

use super::{Of, Unit, Units, lengths};
use crate::ext::payload::Tier2;
use crate::read::values::units::LenUnit;
use crate::write::markup::lengths::{unit_of_suffix, unit_of_word};

/// A new shape and how it is written, as far as that says which units its lengths are in.
pub(crate) struct NewWriting<'a> {
    pub shape: &'a Shape,
    /// The unit of a new length on the page.
    pub page: LenUnit,
    /// The shape is written from the model, not into the file it was read from.
    pub model_path: bool,
    /// It is written as a line or a connector, by its two ends.
    pub one_d: bool,
}

impl NewWriting<'_> {
    /// The list for the shape, whose data `tier2` holds sections whole and says which are the master's: neither has a length of the markup's.
    pub(crate) fn units(&self, tier2: &Tier2) -> Units {
        let masters = tier2.as_master.iter().flat_map(|item| &item.sections).map(|way| ("Geometry", way.ix()));
        let carried: HashSet<(&str, Option<u32>)> = tier2.sections.iter().map(|s| (s.name.as_str(), s.ix)).chain(masters).collect();
        let own = |name: &str| self.shape.sheet.cells.get(name).map(|cell| self.own(name, &cell.unit));
        let row = |section: &Section, at: usize, name: &str| {
            if carried.contains(&(section.name.as_str(), section.ix)) {
                return None;
            }
            section.rows.get(at)?.cells.get(name).map(|cell| self.row(section.name.as_str(), name, &cell.unit))
        };
        lengths::list(&self.shape.sheet, Of::Shape, own, row)
    }

    /// The unit the reader gives the cell `name` of the shape's own sheet, whose unit in the model is `model`.
    fn own(&self, name: &str, model: &Unit) -> Unit {
        if self.one_d && lengths::stands_alone(Of::Shape, name) {
            // The reader gives a line every frame cell in the unit of its first x, and its end in that of its second.
            return if name.starts_with("End") { self.frame(&["svg:x2"], "EndX", model) } else { self.frame(&["svg:x1"], "BeginX", model) };
        }
        match name {
            // Both places of a frame are read in the unit of its x.
            "PinX" | "PinY" => self.frame(&["svg:x", "draw:transform"], "PinX", model),
            "Height" | "LocPinY" | "BeginY" | "EndY" | "TxtPinY" | "TxtHeight" | "TxtLocPinY" => self.frame(&["svg:height"], "Height", model),
            _ if lengths::stands_alone(Of::Shape, name) => self.frame(&["svg:width"], "Width", model),
            "LineWeight" | "LeftMargin" | "RightMargin" | "TopMargin" | "BottomMargin" => {
                spelled(model).filter(|_| self.model_path).unwrap_or_else(|| named(self.page))
            }
            "ShapeShdwOffsetX" => self.kept_or_page("draw:shadow-offset-x", model),
            "ShapeShdwOffsetY" => self.kept_or_page("draw:shadow-offset-y", model),
            "Rounding" => self.kept_or_page("draw:corner-radius", model),
            _ => named(self.page),
        }
    }

    /// What an `.odg` file said of the shape, where it was read from one.
    fn read_from_a_file(&self) -> Option<&OdfShape> {
        self.shape.ext.get().map(|ext| &ext.odf).filter(|odf| **odf != OdfShape::default())
    }

    /// The unit the reader gives the cell `name` of a row of `section`.
    fn row(&self, section: &str, name: &str, model: &Unit) -> Unit {
        // The model writer writes a text it read with the lengths as the file stated them, each in the model's unit.
        if self.model_path && matches!(section, "Character" | "Paragraph" | "Tabs") && self.read_from_a_file().is_some() {
            return model.clone();
        }
        let points = || named(LenUnit::Pt);
        match (section, name) {
            ("Character", "Size") => points(),
            ("Paragraph", "BulletFontSize") => one_of(model, &[named(self.page), points()]),
            ("Character" | "Paragraph" | "Tabs", _) => named(self.page),
            // A line's outline is measured in the unit of its first x, both ways.
            _ if self.one_d => self.frame(&["svg:x1"], "BeginX", model),
            (_, "Y" | "B" | "D" | "YDyn") => self.frame(&["svg:height"], "Height", model),
            _ => self.frame(&["svg:width"], "Width", model),
        }
    }

    /// The unit of the length attribute of `attrs` that the writer writes from the cell `cell`: the page's for a new shape. A shape that holds what an
    /// `.odg` file said of it is written as it was read, in the unit it was read in or the cell's; but a splice into a file, and a transform the model
    /// writer moves, may write the page's.
    fn frame(&self, attrs: &[&str], cell: &str, model: &Unit) -> Unit {
        let page = named(self.page);
        let Some(odf) = self.read_from_a_file() else {
            return one_of(model, &[page]);
        };
        let cell = || self.shape.sheet.cells.get(cell).and_then(|c| spelled(&c.unit));
        let read = self.held(attrs).or_else(cell).unwrap_or_else(|| page.clone());
        let transform = attrs.contains(&"draw:transform") && odf.held.iter().any(|h| h.attrs.get("draw:transform").is_some());
        if self.model_path && !transform {
            return read;
        }
        one_of(model, &[read, page])
    }

    /// The unit of an attribute the writer writes in the page's unit, or keeps as it was read.
    fn kept_or_page(&self, attr: &str, model: &Unit) -> Unit {
        let page = named(self.page);
        one_of(model, &[self.held(&[attr]).unwrap_or_else(|| page.clone()), page])
    }

    /// The unit the first of `attrs` was read in, where the shape holds one because no cell spelled it.
    fn held(&self, attrs: &[&str]) -> Option<Unit> {
        let units = &self.shape.ext.get()?.odf.units;
        let suffix = attrs.iter().find_map(|attr| units.get(attr))?;
        unit_of_suffix(suffix).map(named)
    }
}

/// The `U` the reader gives a length written in `unit`.
pub(crate) fn named(unit: LenUnit) -> Unit {
    unit.word().map(Arc::from)
}

/// `unit` where a length can be written in it.
pub(crate) fn spelled(unit: &Unit) -> Option<Unit> {
    unit.as_deref().and_then(unit_of_word).map(named)
}

/// Of the units the writer may have written, one that the model's cell has not, else the model's: a length is named where it may differ.
fn one_of(model: &Unit, written: &[Unit]) -> Unit {
    written.iter().find(|unit| !lengths::same(unit, model)).unwrap_or(model).clone()
}
