//! The room a connector's route keeps from the shapes it joins in LibreOffice: four lengths of its style, which most files set in the default style.

use std::collections::HashMap;

use diacraft_doc::{Document, OdfShape, RawAttrs, RawElement, RawNode, Shape, local_name};

use crate::read::values::units::length;

/// The attributes of the four lengths: for the shape at the start and the one at the end, the room to its left and right and the room above and below.
const NAMES: [&str; 4] = ["start-line-spacing-horizontal", "start-line-spacing-vertical", "end-line-spacing-horizontal", "end-line-spacing-vertical"];

/// The length LibreOffice takes for one that no style sets: 0.5 cm.
const DEFAULT: f64 = 0.5 / 2.54;

/// The most styles that follow one another that are looked at.
const MOST_PARENTS: usize = 64;

/// The line spacings the styles of a drawing set. Only a drawing read from an `.odg` has any.
#[derive(Debug, Default)]
pub struct LineSpacings<'d> {
    /// By the name of an automatic style and whether it is one of `styles.xml`.
    automatic: HashMap<(&'d str, bool), Said>,
    /// By the `ID` of a style sheet, with the one it follows.
    sheets: HashMap<u32, (Said, Option<u32>)>,
    /// Of the default style.
    default: Said,
}

/// What one style sets of the four, in the order of [`NAMES`], in inches.
type Said = [Option<f64>; 4];

impl<'d> LineSpacings<'d> {
    /// What the styles of `doc` set: one look at each.
    pub fn of(doc: &'d Document) -> LineSpacings<'d> {
        let mut out = LineSpacings::default();
        let Some(ext) = doc.ext.get() else { return out };
        for kept in &ext.odf.styles {
            let in_styles = match &*kept.family {
                "auto:graphic" => false,
                "auto-styles:graphic" => true,
                "common:graphic" if local_name(&kept.element.name) == "default-style" => {
                    fill(&mut out.default, in_element(&kept.element));
                    continue;
                }
                _ => continue,
            };
            let said = in_element(&kept.element);
            if said != Said::default() {
                out.automatic.insert((&*kept.name, in_styles), said);
            }
        }
        for style in &doc.styles {
            let said = style.ext.get().map(|ext| in_attributes(&ext.odf.unmapped)).unwrap_or_default();
            if style.id == 0 {
                fill(&mut out.default, said);
            }
            out.sheets.insert(style.id, (said, style.sheet.links.line));
        }
        out
    }

    /// The room beside, and above and below, the shape at the start of the connector `shape` and the one at its end, in inches on the paper.
    pub fn of_connector(&self, shape: &Shape) -> [(f64, f64); 2] {
        let mut said = Said::default();
        let odf: Option<&OdfShape> = shape.ext.get().map(|ext| &ext.odf);
        if let Some((name, in_styles)) = odf.and_then(|odf| Some((odf.style_name.as_deref()?, odf.in_styles))) {
            fill(&mut said, self.automatic.get(&(name, in_styles)).copied().unwrap_or_default());
        }
        let mut next = shape.sheet.links.line;
        for _ in 0..MOST_PARENTS {
            let Some((of_sheet, parent)) = next.and_then(|id| self.sheets.get(&id)) else { break };
            fill(&mut said, *of_sheet);
            next = *parent;
        }
        fill(&mut said, self.default);
        let [start_across, start_down, end_across, end_down] = said.map(|length| length.unwrap_or(DEFAULT));
        [(start_across, start_down), (end_across, end_down)]
    }
}

/// Puts what `more` sets where `said` has nothing.
fn fill(said: &mut Said, more: Said) {
    for (one, more) in said.iter_mut().zip(more) {
        *one = one.or(more);
    }
}

/// What the properties of the kept style `element` set.
fn in_element(element: &RawElement) -> Said {
    let mut said = in_attributes(&element.attrs);
    for child in &element.children {
        if let RawNode::Element(properties) = child {
            fill(&mut said, in_attributes(&properties.attrs));
        }
    }
    said
}

/// What attributes set, each under its name, with or without the element it stands on before it.
fn in_attributes(attrs: &RawAttrs) -> Said {
    let mut said = Said::default();
    for (name, value) in attrs.iter() {
        let local = name.rsplit([':', '/']).next().unwrap_or(name);
        for (one, _) in said.iter_mut().zip(NAMES).filter(|(_, known)| *known == local) {
            *one = length(value).map(|length| length.inches).filter(|inches| *inches >= 0.0);
        }
    }
    said
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/caller_answers/line_spacings/tests.rs"]
mod tests;
