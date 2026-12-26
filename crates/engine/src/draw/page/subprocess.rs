//! Which page a shape leads to: its sub-process link, read from the `Hyperlink` rows that stand in the drawing.

pub(crate) mod activity;
pub(crate) mod link;
pub(crate) mod move_out;
pub(crate) mod new_page;
pub(crate) mod page_name;
pub(crate) mod takes;

mod attached;
mod lanes;
mod left_lanes;
mod move_locks;
mod move_plan;
mod places;
mod stand_in;

pub(crate) use attached::glued_events;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_doc::{Document, Owner, ShapeList, ShapeRef, ShapeType, SheetRef};

use crate::draw::Reader;
use crate::draw::links::{self, Link};

/// Where a shape leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SubProcessLink {
    /// Its sub-process page.
    Page(u32),
    /// It has none, and a visible row of it is another document's.
    Document,
    /// It has none, and a visible row of it names no page of the drawing.
    Missing,
    /// Nothing of the above.
    None,
}

/// The sub-process links of one drawing: the links of each page are read once, however many shapes are asked about.
pub(crate) struct SubProcessLinks<'a> {
    doc: &'a Document,
    reader: Reader<'a>,
    /// The place of each page in the order of the tabs.
    place: HashMap<u32, usize>,
    pages: HashMap<u32, Rc<PageLinks>>,
    /// Whether the name and the text of each link's row are kept, for [`SubProcessLinks::lead`].
    keeps_rows: bool,
}

/// The link that gives a shape its state.
pub(crate) struct Lead {
    pub link: SubProcessLink,
    /// The name of the `Hyperlink` row.
    pub row: String,
    /// What the row names: the sub-address, or the address of another document.
    pub text: String,
}

/// A row of a shape's `Hyperlink` section.
#[derive(Default)]
struct Row {
    name: String,
    text: String,
}

/// What the links of one page name.
#[derive(Default)]
struct PageLinks {
    /// What the links of each shape that may have a sub-process page name.
    shapes: HashMap<u32, Named>,
    /// The pages that a link of any shape of the page names.
    down: HashSet<u32>,
}

/// What the visible links of one shape name, in the order of its menu.
#[derive(Default)]
struct Named {
    /// The other pages named, the first first, each with its row.
    pages: Vec<(u32, Row)>,
    document: Option<Row>,
    missing: Option<Row>,
}

impl<'a> SubProcessLinks<'a> {
    pub(crate) fn new(doc: &'a Document) -> SubProcessLinks<'a> {
        let mut place = HashMap::new();
        for (at, page) in doc.numbered_pages().enumerate() {
            place.entry(page.id).or_insert(at);
        }
        SubProcessLinks { doc, reader: Reader::new(doc), place, pages: HashMap::new(), keeps_rows: true }
    }

    /// As [`SubProcessLinks::new`], for a caller that asks [`SubProcessLinks::state`] alone: the names and the texts of the rows are not kept, so that what is held of a page does not
    /// grow with them. A link that a master gives to many shapes is a long text once for each of them.
    pub(crate) fn states_only(doc: &'a Document) -> SubProcessLinks<'a> {
        SubProcessLinks { keeps_rows: false, ..SubProcessLinks::new(doc) }
    }

    /// Where the shape `shape` of the page `page` leads. A shape that stands in a group, a connector, a line or a guide leads nowhere.
    pub(crate) fn state(&mut self, page: u32, shape: u32) -> SubProcessLink {
        self.lead(page, shape).map_or(SubProcessLink::None, |lead| lead.link)
    }

    /// [`SubProcessLinks::state`] with the row that gives it; `None` for a shape that leads nowhere.
    pub(crate) fn lead(&mut self, page: u32, shape: u32) -> Option<Lead> {
        let read = self.page(page)?;
        let named = read.shapes.get(&shape)?;
        let found = named.pages.iter().find(|(to, _)| !self.way_back(page, *to)).map(|(to, row)| (SubProcessLink::Page(*to), row));
        let (link, row) = found
            .or_else(|| named.document.as_ref().map(|row| (SubProcessLink::Document, row)))
            .or_else(|| named.missing.as_ref().map(|row| (SubProcessLink::Missing, row)))?;
        Some(Lead { link, row: row.name.clone(), text: row.text.clone() })
    }

    /// Whether a link from the page `own` to the page `to` leads back to a page that stands before it and leads down to it.
    fn way_back(&mut self, own: u32, to: u32) -> bool {
        let before = matches!((self.place.get(&to), self.place.get(&own)), (Some(to), Some(own)) if to < own);
        before && self.page(to).is_some_and(|read| read.down.contains(&own))
    }

    fn page(&mut self, id: u32) -> Option<Rc<PageLinks>> {
        if let Some(read) = self.pages.get(&id) {
            return Some(Rc::clone(read));
        }
        let page = self.doc.page(id)?;
        let mut read = PageLinks::default();
        self.walk(id, &mut Vec::new(), &page.shapes, &mut read);
        let read = Rc::new(read);
        self.pages.insert(id, Rc::clone(&read));
        Some(read)
    }

    /// Reads the links of `shapes`, at `path` under the page `page`, and of their members.
    fn walk(&self, page: u32, path: &mut Vec<u32>, shapes: &ShapeList, read: &mut PageLinks) {
        for (at, shape) in shapes.iter().enumerate() {
            let Ok(step) = u32::try_from(at) else { return };
            if shape.del {
                continue;
            }
            path.push(step);
            let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
            let named = self.named(page, &at);
            read.down.extend(named.pages.iter().map(|(to, _)| *to));
            if path.len() == 1 && shape.kind != ShapeType::Guide && !self.reader.is_one_d(&SheetRef::Shape(at)) {
                read.shapes.entry(shape.id).or_insert(named);
            }
            if path.len() < diacraft_doc::MAX_SHAPE_DEPTH {
                self.walk(page, path, &shape.children, read);
            }
            path.pop();
        }
    }

    /// What the visible links of the shape at `at`, on the page `own`, name. A shape with more rows than are read has no link.
    fn named(&self, own: u32, at: &ShapeRef) -> Named {
        crate::tally::draw::link_shape_read();
        let mut named = Named::default();
        let Ok(rows) = links::read_links_with(self.doc, self.reader.resolver(), at) else { return named };
        for link in links::menu_order(&rows).into_iter().filter_map(|at| rows.get(at)) {
            self.sort(own, link, &mut named);
        }
        named
    }

    /// Adds what one link names to `named`.
    fn sort(&self, own: u32, link: &Link, named: &mut Named) {
        let row = |text: &str| if self.keeps_rows { Row { name: link.name.clone(), text: text.to_owned() } } else { Row::default() };
        if !link.address.trim().is_empty() {
            if matches!(links::kind_of(self.doc, link), "file" | "other") {
                named.document.get_or_insert_with(|| row(link.address.trim()));
            }
            return;
        }
        let text = link.sub_address.trim();
        if text.is_empty() {
            return;
        }
        // A text that was cut, or that hides characters, is not followed, so it names no page.
        let found = if link.cut || text.chars().any(links::is_hidden) { None } else { links::page_in(self.doc, text) };
        match found {
            Some(found) if found.shape.is_none() && found.page != own => named.pages.push((found.page, row(text))),
            Some(_) => {}
            None => {
                named.missing.get_or_insert_with(|| row(text));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/subprocess/tests.rs"]
mod tests;
