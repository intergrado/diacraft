//! What the style sheets of a drawing say of the words of a shape on them, as a read of the file written from the drawing finds it.

use std::cell::OnceCell;
use std::collections::HashMap;

use diacraft_doc::{Document, OdfDoc, OdfStyle, RawElement, RawNode, Sheet, Style};

use super::{WordsSaid, is_vertical, unstated_margin};
use crate::read::values::names::Ns;

/// The common style that a chain goes on to where it ends at no other common style.
const STANDARD: &str = "standard";

/// The most style sheets of one chain that are looked at.
const MOST_SHEETS: usize = 64;

/// What the style sheets of a drawing say of the words of a shape, by the style sheet that the shape names: made once for each that a save asks for.
#[derive(Clone, Debug, Default)]
pub(crate) struct WordsAbove {
    said: HashMap<u32, WordsSaid>,
    /// Whether the paragraph style that a style sheet is centres its words.
    centred: HashMap<u32, Option<bool>>,
    /// The number of a cell above a style sheet, by the sheet, the cell and whether the root style counts.
    numbers: HashMap<(u32, &'static str, bool), Option<f64>>,
    /// The places of the style sheets in the drawing's list by `ID`, indexed when the first one is looked for: no walk up the sheets goes through the list.
    places: OnceCell<HashMap<u32, usize>>,
    /// The `ID` of the style sheet `standard`, looked for when the first shape on no style sheet asks for it.
    standard: OnceCell<Option<u32>>,
    /// The paddings that the default graphic style of the file names, by their local names, looked for when the first margin asks for them.
    default_paddings: OnceCell<Vec<String>>,
}

impl WordsAbove {
    /// What the chain above a shape's own style says where that names the style sheet `sheet` of `doc` (0 for none). `breaks` is always said.
    pub(crate) fn of(&mut self, doc: &Document, sheet: u32, steps: &mut u64) -> WordsSaid {
        if let Some(said) = self.said.get(&sheet) {
            return *said;
        }
        let said = above(doc, self.places.get_or_init(|| places_of(doc)), sheet, steps);
        self.said.insert(sheet, said);
        said
    }

    /// Whether the paragraph style that is the style sheet `sheet` of `doc` centres its words, or one that it is based on: `None` where none says it.
    pub(crate) fn centred(&mut self, doc: &Document, sheet: u32, steps: &mut u64) -> Option<bool> {
        let places = self.places.get_or_init(|| places_of(doc));
        *self.centred.entry(sheet).or_insert_with(|| up_from(doc, places, by_id(doc, places, sheet), steps).0.centred)
    }

    /// The number of the cell `name` that the style sheet `sheet` of `doc` and those it is based on give, nearest first, and the root style after them where `root`.
    pub(crate) fn number(&mut self, doc: &Document, (sheet, name, root): (u32, &'static str, bool), steps: &mut u64) -> Option<f64> {
        let places = self.places.get_or_init(|| places_of(doc));
        *self.numbers.entry((sheet, name, root)).or_insert_with(|| number_up(doc, places, (sheet, name, root), steps))
    }

    /// The number of the cell `name` that a read counts as said above a shape that names the style sheet `sheet` of `doc`: that of the style sheets it is based on, and for a shape on none that of
    /// `standard`, which the walk of [`WordsAbove::of`] goes on to. The shape itself does not show the latter.
    pub(crate) fn number_read(&mut self, doc: &Document, (sheet, name): (u32, &'static str), steps: &mut u64) -> Option<f64> {
        let named = by_id(doc, self.places.get_or_init(|| places_of(doc)), sheet).map(|style| style.id);
        let from = named.or_else(|| *self.standard.get_or_init(|| standard_of(doc).map(|style| style.id)))?;
        self.number(doc, (from, name, false), steps)
    }

    /// The margin that a read of the file written from `doc` gives the words of a shape on the style sheet `sheet` whose own style names no padding, for the side
    /// of the attribute `local`: that of the nearest style sheet above the shape, or, past a common style, of the default graphic
    /// style, else LibreOffice's. A drawing that holds nothing of an `.odg` has no common style that a file says.
    pub(crate) fn margin_read(&mut self, doc: &Document, (sheet, local): (u32, &str), steps: &mut u64) -> f64 {
        let cell = match local {
            "padding-top" => "TopMargin",
            "padding-bottom" => "BottomMargin",
            "padding-left" => "LeftMargin",
            _ => "RightMargin",
        };
        let across = matches!(cell, "LeftMargin" | "RightMargin");
        if !doc.ext.get().is_some_and(|data| data.odf != OdfDoc::default()) {
            return unstated_margin(across, false);
        }
        if let Some(named) = self.number_read(doc, (sheet, cell), steps) {
            return named;
        }
        let places = self.places.get_or_init(|| places_of(doc));
        let reached = by_id(doc, places, sheet).is_some() || self.standard.get_or_init(|| standard_of(doc).map(|style| style.id)).is_some();
        let said = self.default_paddings.get_or_init(|| default_paddings(doc));
        if reached && said.iter().any(|name| name == "padding" || name == local) {
            return self.number(doc, (0, cell, true), steps).unwrap_or(0.0);
        }
        unstated_margin(across, reached)
    }

    /// Whether a style sheet that a read goes through from the style sheet `sheet` of `doc` holds the cell of a height, which a file written from the drawing states in an attribute:
    /// the sheet and those it is based on, or, for a shape on none, `standard` and those it is based on. [`WordsAbove::of`] tells of attributes alone.
    pub(crate) fn holds_height(&mut self, doc: &Document, sheet: u32, steps: &mut u64) -> bool {
        self.number_read(doc, (sheet, "VerticalAlign"), steps).is_some()
    }
}

/// The walk of [`WordsAbove::of`].
fn above(doc: &Document, places: &HashMap<u32, usize>, sheet: u32, steps: &mut u64) -> WordsSaid {
    let (mut said, ends_in_another) = up_from(doc, places, by_id(doc, places, sheet), steps);
    if !ends_in_another {
        match standard_of(doc) {
            Some(standard) => said = said.over(up_from(doc, places, Some(standard), steps).0),
            None => said.breaks = said.breaks.or(Some(true)),
        }
    }
    said = said.over(default_style(doc));
    WordsSaid { breaks: said.breaks.or(Some(true)), ..said }
}

/// What the style sheet `from` and those it is based on say, each nearest first, and whether the walk met any.
fn up_from<'d>(doc: &'d Document, places: &HashMap<u32, usize>, from: Option<&'d Style>, steps: &mut u64) -> (WordsSaid, bool) {
    let (mut said, mut next, mut met) = (WordsSaid::default(), from, false);
    for _ in 0..MOST_SHEETS {
        let Some(style) = next else { break };
        *steps = steps.saturating_add(1);
        met = true;
        said = said.over(of_sheet(style));
        next = by_id(doc, places, style.sheet.links.line.unwrap_or(0));
    }
    (said, met)
}

/// The walk of [`WordsAbove::number`].
fn number_up(doc: &Document, places: &HashMap<u32, usize>, (sheet, name, root): (u32, &'static str, bool), steps: &mut u64) -> Option<f64> {
    let number_of = |style: &Style| style.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
    let mut next = by_id(doc, places, sheet);
    for _ in 0..MOST_SHEETS {
        let Some(style) = next else { break };
        *steps = steps.saturating_add(1);
        if let Some(number) = number_of(style) {
            return Some(number);
        }
        next = by_id(doc, places, style.sheet.links.line.unwrap_or(0));
    }
    places.get(&0).filter(|_| root).and_then(|&at| doc.styles.get(at)).and_then(|style| number_of(style))
}

/// The local names of the padding attributes of the graphic properties of the default graphic style of the file.
fn default_paddings(doc: &Document) -> Vec<String> {
    let styles = doc.ext.get().map(|slot| slot.odf.styles.as_slice()).unwrap_or_default();
    let default = styles.iter().find(|style| &*style.family == "common:graphic" && style.name.is_empty());
    let local = |name: &str| name.rsplit(':').next().unwrap_or_default().to_owned();
    let elements = default.into_iter().flat_map(|style| style.element.children.iter()).filter_map(|node| match node {
        RawNode::Element(properties) if local(&properties.name) == "graphic-properties" => Some(properties),
        _ => None,
    });
    elements.flat_map(|properties| properties.attrs.iter()).map(|(name, _)| local(name)).filter(|name| name.starts_with("padding")).collect()
}

/// The places of the style sheets in the drawing's list by `ID`, the first of each.
fn places_of(doc: &Document) -> HashMap<u32, usize> {
    let mut places = HashMap::new();
    for (at, style) in doc.styles.iter().enumerate() {
        places.entry(style.id).or_insert(at);
    }
    places
}

/// The style sheet of the `ID`; the root style, 0, is no common style of the file.
fn by_id<'d>(doc: &'d Document, places: &HashMap<u32, usize>, id: u32) -> Option<&'d Style> {
    places.get(&id).filter(|_| id != 0).and_then(|&at| doc.styles.get(at)).map(|style| &**style)
}

/// The common graphic style `standard`.
fn standard_of(doc: &Document) -> Option<&Style> {
    let named = |style: &Style| odf_of(style).and_then(|odf| odf.name.as_deref()) == Some(STANDARD) && !is_of_paragraphs(style);
    doc.styles.iter().map(|style| &**style).find(|style| named(style))
}

fn odf_of(style: &Style) -> Option<&OdfStyle> {
    style.ext.get().map(|slot| &slot.odf)
}

/// Whether the file holds the style sheet as a paragraph style.
fn is_of_paragraphs(style: &Style) -> bool {
    odf_of(style).and_then(|odf| odf.family.as_deref()) == Some("paragraph")
}

/// What one style sheet says: its attributes that no cell reads or that a cell only approximates, the alignment of its first paragraph row and its text's direction.
fn of_sheet(style: &Style) -> WordsSaid {
    let mut said = WordsSaid::default();
    if let Some(odf) = odf_of(style) {
        odf.unmapped.iter().for_each(|(key, value)| take(&mut said, key.split_once('/').map_or(key, |(_, attribute)| attribute), value));
        odf.held.iter().flat_map(|held| held.attrs.iter()).for_each(|(key, value)| take(&mut said, key, value));
    }
    said.centred = is_centred(&style.sheet).or(said.centred);
    let direction = style.sheet.cell("TextDirection").and_then(|cell| cell.value.as_ref()?.number());
    said.vertical = direction.map(|way| way == 1.0).or(said.vertical);
    said
}

/// Whether the first paragraph row of a sheet centres its words, `None` where it says nothing of it.
pub(crate) fn is_centred(sheet: &Sheet) -> Option<bool> {
    let row = sheet.sections.iter().find(|section| section.name.as_str() == "Paragraph")?.rows.first()?;
    Some(row.cells.get("HorzAlign")?.value.as_ref()?.number()? == 1.0)
}

/// Takes what an attribute says that is spelled `name`, with the usual prefixes.
fn take(said: &mut WordsSaid, name: &str, value: &str) {
    match name.split_once(':') {
        Some(("fo", local)) => said.take_graphic(Ns::Fo, local, value),
        Some(("draw", local)) => said.take_graphic(Ns::Draw, local, value),
        Some(("style", "writing-mode")) => said.vertical = Some(is_vertical(value)),
        _ => {}
    }
}

/// What the default graphic style of the file says: the one the drawing holds, or the one it is written with. In a file with none, the words of a custom shape stay on one line.
fn default_style(doc: &Document) -> WordsSaid {
    let held = doc.ext.get().and_then(|slot| slot.odf.styles.iter().find(|style| &*style.family == "common:graphic" && style.name.is_empty()));
    match held {
        Some(style) => of_element(&style.element),
        None => match crate::lang::default_style(doc) {
            Some(markup) => WordsSaid {
                centred: markup.contains("fo:text-align=\"").then(|| markup.contains("fo:text-align=\"center\"")),
                ..WordsSaid::default()
            },
            None => WordsSaid { breaks: Some(false), ..WordsSaid::default() },
        },
    }
}

/// What the properties of a style kept whole say.
fn of_element(style: &RawElement) -> WordsSaid {
    let mut said = WordsSaid::default();
    let local = |name: &str| name.rsplit(':').next().unwrap_or_default().to_owned();
    for node in &style.children {
        let RawNode::Element(properties) = node else { continue };
        let paragraph = local(&properties.name) == "paragraph-properties";
        for (name, value) in properties.attrs.iter() {
            if paragraph && local(name) == "text-align" {
                said.centred = Some(value == "center");
            } else if !paragraph {
                take(&mut said, name, value);
            }
        }
    }
    said
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/styling/words/above/tests.rs"]
mod tests;
