//! The look a part carries to the part a build makes in its place. A build of a Gantt chart, a timeline or a calendar makes parts again with new `ID`s, and a shape made again keeps what was
//! there: its own formatting cells and sections, the style links it holds and what it reads of the page's theme.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Links, MAX_SHAPE_DEPTH, RowKey, Section, SectionKey, Shape, TextPart, Value};

use crate::draw::{Problem, page_index, shape_mut};
use crate::formatting::look_cells;
use crate::theme::{SELECTORS, new_shapes, reads_theme_style, selection_of};

/// The sections whose rows say how a shape looks.
const LOOK_SECTIONS: [&str; 5] = ["Character", "Paragraph", "Tabs", "FillGradient", "LineGradient"];

/// What a part holds of its own that says how it looks.
#[derive(Clone, Debug, Default)]
pub(crate) struct Look {
    links: Links,
    cells: Vec<(CellName, Cell)>,
    sections: Vec<Arc<Section>>,
    /// Whether it read the page's theme.
    themed: bool,
    /// The looks of its members, by the shape of the master each stands for.
    members: Vec<(u32, Look)>,
}

impl Look {
    /// What `shape` holds of its own. `built` is the part as the build made it, where the build writes cells a person could write too (a calendar's day): what the build gave is not the
    /// person's.
    pub(crate) fn of(doc: &Document, shape: &Shape, built: Option<&Shape>) -> Look {
        Look::at(doc, shape, built, 0)
    }

    fn at(doc: &Document, shape: &Shape, built: Option<&Shape>, depth: usize) -> Look {
        let cells = look_cells()
            .filter_map(|name| {
                let cell = shape.sheet.cell(name)?;
                let given = built.and_then(|b| b.sheet.cell(name)).is_some_and(|b| b.value == cell.value && b.formula == cell.formula);
                (!given).then(|| (CellName::new(name), cell.clone()))
            })
            .collect();
        let sections = shape
            .sheet
            .sections
            .iter()
            .filter(|s| LOOK_SECTIONS.contains(&s.name.as_str()))
            .filter(|s| !built.is_some_and(|b| b.sheet.sections.iter().any(|g| g == *s)))
            .cloned()
            .collect();
        let given = built.map(|b| b.sheet.links).unwrap_or_default();
        let own = |mine: Option<u32>, built: Option<u32>| mine.filter(|_| mine != built);
        let held = shape.sheet.links;
        let links = Links { line: own(held.line, given.line), fill: own(held.fill, given.fill), text: own(held.text, given.text) };
        let members = if depth < MAX_SHAPE_DEPTH {
            shape.children.iter().filter_map(|m| m.master_shape.map(|id| (id, Look::at(doc, m, None, depth + 1)))).collect()
        } else {
            Vec::new()
        };
        Look { links, cells, sections, themed: reads_theme_style(doc, shape), members }
    }

    /// Only what it reads of the theme, its links and scheme cells: what a new member of a group takes from one of its own kind (a new member follows its group).
    pub(crate) fn theme_only(&self) -> Look {
        let cells = self.cells.iter().filter(|(name, _)| SELECTORS.contains(&name.as_str())).cloned().collect();
        Look { links: self.links, cells, themed: self.themed, ..Look::default() }
    }

    /// Puts the look on shape `id` of `page`, made in place of the one it was read from. A shape of the page's own list says what it reads of a themed page by a colour scheme of its own,
    /// what the old one read, so that the rule for new shapes leaves it (`theme::new_shapes_above`).
    pub(crate) fn put(&self, doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
        let Some(at) = page_index::find_shape(doc, page, id) else { return Ok(()) };
        let marks = at.path.len() == 1 && selection_of(doc, page).is_some_and(|s| s.is_themed());
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("a part of the chart went away"))?;
        self.wear(shape, 0)?;
        if marks && shape.sheet.cell("ColorSchemeIndex").is_none() {
            let number = if self.themed { "65534" } else { "0" };
            write(shape, "ColorSchemeIndex", Cell::constant(Value::from_text(number)))?;
        }
        // A part that read the theme and whose master does not follow it (a bar that is a milestone now) takes it by links of its own.
        if marks && self.themed && doc.shape(&at).is_some_and(|s| !reads_theme_style(doc, s)) {
            new_shapes(doc, page, &[id], true)?;
        }
        Ok(())
    }

    fn wear(&self, shape: &mut Shape, depth: usize) -> Result<(), Problem> {
        for (name, cell) in &self.cells {
            write(shape, name.as_str(), cell.clone())?;
        }
        let mut sheet = shape.counted_sheet();
        let links = &mut sheet.sheet.links;
        (links.line, links.fill, links.text) = (self.links.line.or(links.line), self.links.fill.or(links.fill), self.links.text.or(links.text));
        for section in &self.sections {
            sheet.remove_sections(|s| s.name == section.name && s.ix == section.ix);
            sheet.push_section(Arc::clone(section));
        }
        if depth < MAX_SHAPE_DEPTH && !self.members.is_empty() {
            for k in 0..shape.children.len() {
                let Some(member) = shape.children.get_mut(k) else { break };
                let Some((_, look)) = member.master_shape.and_then(|id| self.members.iter().find(|(own, _)| *own == id)) else { continue };
                look.wear(Arc::make_mut(member), depth + 1)?;
            }
        }
        Ok(())
    }
}

/// The number the `User` row `row` holds on the shape itself.
pub(crate) fn own_user(shape: &Shape, row: &str) -> Option<f64> {
    shape.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get("Value")?.value.as_ref()?.number()
}

/// The words the last member of the group `shape` shows as its own characters: a mark's date.
pub(crate) fn caption_words(shape: &Shape) -> Option<String> {
    own_words(shape.children.iter().next_back()?)
}

/// The words the shape shows as its own characters, with no white space round them.
pub(crate) fn own_words(shape: &Shape) -> Option<String> {
    let text = shape.text.as_ref()?;
    let words: String = text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect();
    Some(words.trim().to_owned())
}

/// Writes the cell `name` of the shape's own sheet.
fn write(shape: &mut Shape, name: &str, cell: Cell) -> Result<(), Problem> {
    shape.counted_sheet().set_cell(&CellAddr::direct(name), cell).map(|_| ()).map_err(|e| Problem::failed(e.to_string()))
}
