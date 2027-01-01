//! What the styles of a drawing say of its tables: the cell, column and row styles and the table templates.

pub(crate) mod part;
pub(crate) mod read;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::El;

use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::styles::{File, MAX_CHAIN};
use crate::read::values::names::Names;
use crate::table::{Dash, VerticalAlign};

/// The parts of a table template, in the order LibreOffice takes the first that fits.
pub(crate) const PARTS: [&str; 9] =
    ["first-row", "last-row", "first-column", "last-column", "even-rows", "odd-rows", "even-columns", "odd-columns", "body"];

/// What a `draw:fill` of a cell asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FillKind {
    None,
    Solid,
    /// A gradient, a hatch or a picture: drawn in the fill colour.
    Other,
}

/// One line of a cell.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Line {
    /// The stated width, whole hundredths of a millimetre.
    pub width: i64,
    pub dash: Dash,
    pub double: bool,
    pub colour: Arc<str>,
}

/// What one style states of a cell's box and lines. Sides are left, top, right, bottom.
#[derive(Clone, Default)]
pub(crate) struct Look {
    pub fill: Option<FillKind>,
    pub colour: Option<Arc<str>>,
    pub transparency: Option<f64>,
    /// Inches.
    pub padding: [Option<f64>; 4],
    pub vertical_align: Option<VerticalAlign>,
    /// Whether the words run down the cell.
    pub vertical: Option<bool>,
    /// `Some(None)` states no line.
    pub lines: [Option<Option<Line>>; 4],
    /// Inner line, gap and outer line of a double line, hundredths of a millimetre.
    pub widths: [Option<[i64; 3]>; 4],
}

/// One `style:family="table-cell"` style.
#[derive(Clone, Default)]
pub(crate) struct CellStyle {
    pub parent: Option<String>,
    /// The entry of the style set that holds its paragraph and text properties.
    pub words: Option<usize>,
    pub look: Look,
}

/// A column style: a stated width, or a share of what the stated columns leave.
#[derive(Clone, Copy, Default)]
pub(crate) struct ColumnStyle {
    /// Hundredths of a millimetre.
    pub width: Option<i64>,
    pub share: Option<u32>,
}

/// A row style, hundredths of a millimetre.
#[derive(Clone, Copy, Default)]
pub(crate) struct RowStyle {
    pub height: Option<i64>,
    pub least: Option<i64>,
}

/// A table template: the name of the style each part takes.
#[derive(Default)]
pub(crate) struct Template {
    pub parts: [Option<String>; PARTS.len()],
}

/// What the styles of a drawing say of tables.
#[derive(Default)]
pub(crate) struct TableStyles {
    cells: Vec<CellStyle>,
    names: HashMap<(Part, String), usize>,
    columns: HashMap<(Part, String), ColumnStyle>,
    rows: HashMap<(Part, String), RowStyle>,
    templates: HashMap<String, Template>,
    /// The place in `cells` of the default graphic style.
    default: Option<usize>,
}

/// Where a style stands: `None` for the common styles, else the part whose automatic styles hold it.
pub(crate) type Part = Option<File>;

impl TableStyles {
    /// Holds a cell style under `name`; the first of a name in a part wins.
    pub(crate) fn add_cell(&mut self, part: Part, name: &str, style: CellStyle) {
        let at = self.cells.len();
        self.cells.push(style);
        self.names.entry((part, name.to_owned())).or_insert(at);
    }

    /// Holds the default graphic style's look, which stands under every cell of a table that has a template.
    pub(crate) fn add_default(&mut self, style: CellStyle) {
        let at = self.cells.len();
        self.cells.push(style);
        self.default.get_or_insert(at);
    }

    pub(crate) fn add_column(&mut self, part: Part, name: &str, style: ColumnStyle) {
        self.columns.entry((part, name.to_owned())).or_insert(style);
    }

    pub(crate) fn add_row(&mut self, part: Part, name: &str, style: RowStyle) {
        self.rows.entry((part, name.to_owned())).or_insert(style);
    }

    /// Reads a `table:table-template`.
    pub(crate) fn add_template<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<(), OdgError> {
        if let Some((name, template)) = read::template(r, names, el)? {
            self.templates.entry(name).or_insert(template);
        }
        Ok(())
    }

    /// The cell style `name` as a shape in `file` finds it: its own part's automatic style, else the common one.
    pub(crate) fn find(&self, file: File, name: &str) -> Option<usize> {
        let key = |part| (part, name.to_owned());
        self.names.get(&key(Some(file))).or_else(|| self.names.get(&key(None))).copied()
    }

    pub(crate) fn column(&self, file: File, name: &str) -> Option<ColumnStyle> {
        let key = |part| (part, name.to_owned());
        self.columns.get(&key(Some(file))).or_else(|| self.columns.get(&key(None))).copied()
    }

    pub(crate) fn row(&self, file: File, name: &str) -> Option<RowStyle> {
        let key = |part| (part, name.to_owned());
        self.rows.get(&key(Some(file))).or_else(|| self.rows.get(&key(None))).copied()
    }

    pub(crate) fn template(&self, name: &str) -> Option<&Template> {
        self.templates.get(name)
    }

    pub(crate) fn get(&self, at: usize) -> Option<&CellStyle> {
        self.cells.get(at)
    }

    pub(crate) fn default_style(&self) -> Option<usize> {
        self.default
    }

    /// The style at `at` and its parents, nearest first; a cycle and a chain past the reader's bound end it.
    pub(crate) fn chain(&self, at: usize) -> Vec<usize> {
        let mut chain = vec![at];
        let mut here = at;
        while chain.len() < MAX_CHAIN {
            let parent = self.cells.get(here).and_then(|style| style.parent.as_deref());
            let Some(next) = parent.and_then(|name| self.names.get(&(None, name.to_owned())).copied()) else { break };
            if chain.contains(&next) {
                break;
            }
            chain.push(next);
            here = next;
        }
        chain
    }
}
