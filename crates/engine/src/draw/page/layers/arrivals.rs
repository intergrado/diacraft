//! The layers of a page that the layers arriving with shapes stand for, made where the page has none. One function, [`Arrivals::layer_for`],
//! for every route: a paste on another page, a paste from another drawing, a move or copy to a page's tab, and the drop of a master.
//!
//! Two layers are the same when their universal names are equal, in any letter case. Where one says none, or a table holds that universal name twice, the names decide. A page takes
//! no two layers of one name, so a layer of the exact name always stands for the arriving one.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, SheetRef};

use super::arriving::Arriving;
use super::{Layer, MAX_NAME_CHARS, Settings, new_row, next_ix, read_layers};
use crate::draw::page::written::{Writes, write_and_settle};
use crate::draw::{Problem, write_cells};

/// A page's table with the layers this edit adds to it: their cells are not written until asked.
pub(crate) struct Arrivals {
    page: u32,
    table: Vec<Layer>,
    /// The numbers of the layers added here, which take members even when they are locked.
    added: HashSet<u32>,
    writes: Writes,
    next: u32,
}

/// What the page's table answers for an arriving layer.
pub(crate) enum Joined {
    /// The shape joins the layer of this number.
    On(u32),
    /// The page's layer of this name is locked, and takes no new member.
    Locked(String),
    /// The page takes no such layer.
    Refused(Problem),
}

impl Arrivals {
    /// The table of page `page`, read once.
    pub(crate) fn on(doc: &Document, page: u32) -> Result<Arrivals, Problem> {
        Ok(Arrivals { page, table: read_layers(doc, page)?, added: HashSet::new(), writes: Vec::new(), next: next_ix(doc, page)? })
    }

    /// The layer of the page that `arriving` stands for, added where the page has none. A layer added for a layer takes its universal name and settings; a locked one is not made
    /// active.
    pub(crate) fn layer_for(&mut self, arriving: &Arriving<'_>) -> Result<Joined, Problem> {
        if let Some(found) = self.find(arriving) {
            return Ok(if found.lock && !self.added.contains(&found.ix) { Joined::Locked(found.name.clone()) } else { Joined::On(found.ix) });
        }
        let settings = settings_of(arriving);
        let universal = usable(arriving.universal);
        match new_row(&mut self.writes, self.page, self.next, &self.table, &settings, universal) {
            Ok(layer) => {
                let ix = layer.ix;
                self.added.insert(ix);
                self.table.push(layer);
                self.next = ix.checked_add(1).ok_or_else(|| Problem::failed("no layer numbers are left on the page"))?;
                Ok(Joined::On(ix))
            }
            Err(why) => Ok(Joined::Refused(why)),
        }
    }

    /// The name of the page's layer `ix` when it is hidden: a shape on hidden layers alone is not shown, so whoever puts one there says so.
    pub(crate) fn hidden(&self, ix: u32) -> Option<&str> {
        self.table.iter().find(|layer| layer.ix == ix && !layer.visible).map(|layer| layer.name.as_str())
    }

    /// Writes the cells of the layers added, and works out in the same edit what reads them.
    pub(crate) fn write_and_settle(self, doc: &mut Document) -> Result<(), Problem> {
        write_and_settle(doc, self.page, self.writes)
    }

    /// Writes the cells of the layers added → the cells written, which what reads them has still to be worked out from.
    pub(super) fn write(self, doc: &mut Document) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
        let cells = self.writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
        write_cells(doc, self.writes)?;
        Ok(cells)
    }

    /// The page's layer that stands for `arriving`: by the universal name when both say one, once; else by the name.
    fn find(&self, arriving: &Arriving<'_>) -> Option<&Layer> {
        if !arriving.universal.is_empty() && !arriving.repeated {
            let mut same = self.table.iter().filter(|layer| same_text(&layer.name_univ, arriving.universal));
            if let (Some(one), None) = (same.next(), same.next()) {
                return Some(one);
            }
        }
        self.table
            .iter()
            .find(|layer| layer.name.trim() == arriving.name)
            .or_else(|| self.table.iter().find(|layer| self.stands_for(layer, arriving)))
    }

    /// Whether `layer` stands for `arriving` by a name in another letter case. A name alone also finds a layer by its universal name; two layers that each say a universal
    /// name of their own are two layers.
    fn stands_for(&self, layer: &Layer, arriving: &Arriving<'_>) -> bool {
        if arriving.from.is_none() {
            return same_text(&layer.name, arriving.name) || same_text(&layer.name_univ, arriving.name);
        }
        let universal = layer.name_univ.trim();
        let by_the_names = arriving.universal.is_empty()
            || universal.is_empty()
            || arriving.repeated
            || self.table.iter().filter(|other| same_text(&other.name_univ, universal)).nth(1).is_some();
        by_the_names && same_text(&layer.name, arriving.name)
    }
}

/// Whether two texts are one in any letter case, the spaces round them aside.
fn same_text(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

/// What a layer added for `arriving` is made with.
fn settings_of(arriving: &Arriving<'_>) -> Settings {
    let named = Settings { name: Some(arriving.name.to_owned()), ..Settings::default() };
    let Some(from) = arriving.from else { return named };
    Settings {
        visible: Some(from.visible),
        print: Some(from.print),
        active: Some(from.active && !from.lock),
        lock: Some(from.lock),
        snap: Some(from.snap),
        glue: Some(from.glue),
        colour: Some(from.colour),
        transparency: Some(if from.transparency.is_finite() { from.transparency } else { 0.0 }),
        ..named
    }
}

/// `universal` as a layer can hold it: none for an empty one, one with a control character, or one too long, and the layer then takes its name.
fn usable(universal: &str) -> Option<&str> {
    let kept = !universal.is_empty() && !universal.chars().any(char::is_control) && universal.chars().count() <= MAX_NAME_CHARS;
    kept.then_some(universal)
}
