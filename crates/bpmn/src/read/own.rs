//! What DiaCraft itself puts into an element of the file: its Shape Data and its attributes. What is another program's is kept as it is (`settings`).
//!
//! Nothing of DiaCraft's own is counted, and what of it is not known is passed over too: a later version may write more. The limits are asked before a text is copied.

use std::sync::Arc;

use diacraft_container::xml::El;

use super::Reader;
use crate::error::Error;
use crate::limits::{MAX_ROWS, MAX_ROWS_EACH};
use crate::model::{Point, Row};
use crate::names::{Space, is_extension};
use crate::raw::Bounds;

/// What is DiaCraft's own in one element.
#[derive(Debug, Default)]
pub(super) struct Own<'a> {
    /// The rows of the element's shape.
    pub(super) rows: Arc<[Row]>,
    /// The rows of the page that the element stands for.
    pub(super) page_rows: Arc<[Row]>,
    /// Its attributes, each by its local name.
    attributes: Vec<(&'a str, &'a str)>,
}

impl<'a> Own<'a> {
    pub(super) fn attribute(&self, name: &str) -> Option<&'a str> {
        self.attributes.iter().find(|(held, _)| *held == name).map(|(_, value)| *value)
    }

    /// The page that a plane says it shows, in units of the diagram: `None` when one of its four numbers is missing, is none or is past the reader's limits.
    pub(super) fn page(&self) -> Option<Bounds> {
        let number = |name: &str| self.attribute(name).and_then(super::diagram::coordinate);
        page(number("pageX").zip(number("pageY"))?, number("pageWidth").zip(number("pageHeight"))?)
    }
}

impl<'a> Reader<'a> {
    /// Meets what other namespaces have in `el`, the element called `id` in the notes, whatever element it is: the attributes with a prefix, and what stands in its `extensionElements`, or in the
    /// `extension` of a thing of a diagram. Its declarations are in scope.
    pub(super) fn foreign(&mut self, el: &'a El, id: &str) -> Result<Own<'a>, Error> {
        let mut own = Own::default();
        for (name, value) in &el.attrs {
            if let Some((prefix, local)) = name.split_once(':')
                && self.names.space_of(prefix) == Space::Own
            {
                own.attributes.push((local, value.as_str()));
            }
        }
        let (mut rows, mut page_rows) = (Vec::new(), Vec::new());
        self.extensions(el, |reader, _, extension| {
            reader.children(extension, |reader, space, inner| match (space, inner.local()) {
                (Space::Own, "shapeData") => reader.own_rows(inner, id, &mut rows),
                (Space::Own, "pageData") => reader.own_rows(inner, id, &mut page_rows),
                _ => Ok(()),
            })
        })?;
        own.rows = rows.into();
        own.page_rows = page_rows.into();
        Ok(own)
    }

    /// Hands each extension element directly in `el` to `read` with its namespace, its declarations in scope.
    pub(super) fn extensions(&mut self, el: &'a El, mut read: impl FnMut(&mut Self, Space, &'a El) -> Result<(), Error>) -> Result<(), Error> {
        self.children(el, |reader, space, child| if is_extension(space, child.local()) { read(reader, space, child) } else { Ok(()) })
    }

    /// Keeps `rows` for the page whose plane names the element called `id`. An id that an element before it has names that one.
    pub(super) fn keep_page_rows(&mut self, id: &'a str, rows: Arc<[Row]>) {
        if !id.is_empty() && !rows.is_empty() && !self.repeated.contains(id) {
            self.raw.page_rows.insert(id, rows);
        }
    }

    /// Adds the rows of `el` to `rows`, no more than an element and a file may have.
    fn own_rows(&mut self, el: &'a El, id: &str, rows: &mut Vec<Row>) -> Result<(), Error> {
        self.children(el, |reader, space, child| {
            if (space, child.local()) == (Space::Own, "row")
                && rows.len() < MAX_ROWS_EACH
                && reader.rows < MAX_ROWS
                && let Some(row) = reader.own_row(child, id)
            {
                reader.rows = reader.rows.saturating_add(1);
                rows.push(row);
            }
            Ok(())
        })
    }

    /// One row: `None` for one without a name, and for one that says something else than yes or no where one of them is asked for.
    fn own_row(&mut self, el: &'a El, id: &str) -> Option<Row> {
        el.attr("name").filter(|name| !name.is_empty())?;
        let is_hidden = yes_or_no(el.attr("hidden"))?;
        let asks = yes_or_no(el.attr("ask"))?;
        let name = self.words(el, "name", id);
        let mut said = |name: &str| el.attr(name).map(|_| self.words(el, name, id));
        Some(Row {
            name,
            label: said("label"),
            kind: said("type"),
            value: said("value"),
            unit: said("unit"),
            format: said("format"),
            prompt: said("prompt"),
            sort: said("sort"),
            is_hidden,
            asks,
            calendar: said("calendar"),
            language: said("language"),
        })
    }
}

/// What a word that may be missing says: `None` for one that is neither yes nor no.
fn yes_or_no(word: Option<&str>) -> Option<Option<bool>> {
    match word.map(str::trim) {
        None => Some(None),
        Some("true" | "1") => Some(Some(true)),
        Some("false" | "0") => Some(Some(false)),
        Some(_) => None,
    }
}

/// The page at `corner` that is as large as `size` says, when both are above 0. The corner may be left of the diagram's own or above it: a page that is fitted round a drawing has its margin there.
fn page(corner: Point, size: Point) -> Option<Bounds> {
    (size.0 > 0.0 && size.1 > 0.0).then_some(Bounds { x: corner.0, y: corner.1, width: size.0, height: size.1 })
}
