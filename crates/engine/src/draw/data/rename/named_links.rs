//! The links of a drawing that name a shape of a page, found in one walk of the drawing: those that hold a name, kept by the page and the name for the renames of an edit, and
//! those that went to a shape that a change gave another `ID` or name.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Resolver, Row, RowKey, ShapeList, SheetRef};

use super::{counts, holder_of, page_of};
use crate::draw::change_ids;
use crate::draw::link_page_ref::{reads_ours, sub_address_edit};
use crate::draw::links::page_in;
use crate::draw::{Problem, settle_cells_on_pages, write_cells};

/// A link of this drawing that names a shape of a page: the cell that holds it.
struct Link {
    sheet: SheetRef,
    row: Arc<str>,
    address: String,
    /// The page the link names.
    page: u32,
    /// The page's name as the link writes it.
    page_name: String,
    /// The text after the slash: the shape's name, or `Sheet.<ID>`.
    text: String,
}

/// The links of a drawing that name a shape by a name, and those that a rename asked for.
pub(super) struct NamedLinks {
    /// Every one, in the order of the walk.
    links: Vec<Link>,
    /// Those of each page by the name they hold, until a rename asks for that name.
    unasked: HashMap<u32, HashMap<String, Vec<usize>>>,
    /// Those a rename asked for, each with the shape it reached before the renames, in the order of the walk.
    asked: BTreeMap<usize, u32>,
    /// Which shape each name of a page reached before the renames, for the pages a rename asked for.
    before: HashMap<u32, FirstNames>,
}

/// The shape each name of a page reaches.
type FirstNames = HashMap<Arc<str>, u32>;

impl NamedLinks {
    /// Looks at every sheet of `doc` once.
    pub(super) fn of(doc: &Document) -> Result<NamedLinks, Problem> {
        let links: Vec<Link> = links_of(doc)?.into_iter().filter(|link| !link.text.starts_with("Sheet.")).collect();
        let mut unasked: HashMap<u32, HashMap<String, Vec<usize>>> = HashMap::new();
        for (at, link) in links.iter().enumerate() {
            unasked.entry(link.page).or_default().entry(link.text.clone()).or_default().push(at);
        }
        Ok(NamedLinks { links, unasked, asked: BTreeMap::new(), before: HashMap::new() })
    }

    /// Notes the links that name a shape of page `page` by one of `names`, with the shape each reaches in `doc`, the drawing as it is before the renames.
    pub(super) fn ask(&mut self, doc: &Document, page: u32, names: &[&str]) {
        for &name in names {
            let Some(found) = self.unasked.get_mut(&page).and_then(|by_name| by_name.remove(name)) else { continue };
            let first = self.before.entry(page).or_insert_with(|| first_names(doc, page));
            if let Some(&reached) = first.get(name) {
                self.asked.extend(found.into_iter().map(|at| (at, reached)));
            }
        }
    }

    /// Writes `Sheet.<ID>` for the shape into each link that the renames would leave on another shape, or on none; `doc` holds the new names. A link that a person's own formula gives keeps it.
    /// → the cells that were written as formulas.
    pub(super) fn rewrite(&self, doc: &mut Document) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
        let mut now: HashMap<u32, FirstNames> = HashMap::new();
        let mut stray: Vec<(&Link, u32)> = Vec::new();
        for (&at, &reached) in &self.asked {
            let Some(link) = self.links.get(at) else { continue };
            let found = now.entry(link.page).or_insert_with(|| first_names(doc, link.page)).get(link.text.as_str()).copied();
            if found != Some(reached) {
                stray.push((link, reached));
            }
        }
        write_ids(doc, &stray)
    }
}

/// Makes each link that went to a shape of page `page` that a change gave another `ID` or name go to it by `Sheet.<ID>`, in one walk of the drawing: a link by the
/// old `ID`, and one by a name that no longer reaches the shape. `changed` holds each shape's old `ID` and the one it has now, `before` is the drawing before the change.
pub(in crate::draw) fn follow_changed(doc: &mut Document, before: &Document, page: u32, changed: &[(u32, u32)]) -> Result<(), Problem> {
    if changed.is_empty() {
        return Ok(());
    }
    let links: Vec<Link> = links_of(doc)?.into_iter().filter(|link| link.page == page).collect();
    if links.is_empty() {
        return Ok(());
    }
    let ids: HashMap<u32, u32> = changed.iter().copied().collect();
    let (was, now) = (first_names(before, page), first_names(doc, page));
    let stray: Vec<(&Link, u32)> = links
        .iter()
        .filter_map(|link| {
            let text = link.text.as_str();
            let number = text.strip_prefix("Sheet.").and_then(|digits| digits.parse::<u32>().ok());
            let id = *ids.get(&number.or_else(|| was.get(text).copied())?)?;
            let reaches = number.or_else(|| now.get(text).copied());
            (reaches != Some(id)).then_some((link, id))
        })
        .collect();
    if stray.is_empty() {
        return Ok(());
    }
    // The connectors of the change are routed already: only what the links move, if anything, is compared.
    let unwritten = doc.clone();
    let mut pages: BTreeMap<u32, Vec<(SheetRef, CellAddr)>> = BTreeMap::new();
    for (sheet, addr) in write_ids(doc, &stray)? {
        if let Some(on) = page_of(&sheet) {
            pages.entry(on).or_default().push((sheet, addr));
        }
    }
    settle_cells_on_pages(doc, &unwritten, pages.into_iter().collect())
}

/// The links of this drawing that name a shape of a page, in the order of the one walk that looks at every sheet of `doc`.
fn links_of(doc: &Document) -> Result<Vec<Link>, Problem> {
    let mut links = Vec::new();
    let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
    for on in owners {
        change_ids::walk(doc, on, |path, sheet| {
            counts::link_read();
            let section = sheet.sections.iter().find(|s| s.name.as_str() == "Hyperlink" && s.ix.is_none() && !s.del);
            for row in section.into_iter().flat_map(|s| s.rows.iter()).filter(|row| !row.del) {
                let Some((row_name, address, page, page_name, text)) = local_link(doc, row) else { continue };
                links.push(Link {
                    sheet: holder_of(on, path),
                    row: row_name,
                    address: address.to_owned(),
                    page,
                    page_name: page_name.to_owned(),
                    text: text.to_owned(),
                });
            }
            None
        })?;
    }
    Ok(links)
}

/// Writes `Sheet.<ID>` into each link of `stray` for the shape of that `ID`. A link that a person's own formula gives keeps it. → the cells that were written as formulas.
fn write_ids(doc: &mut Document, stray: &[(&Link, u32)]) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    let mut formulas = Vec::new();
    let res = Resolver::new(doc);
    for (link, id) in stray {
        let addr = CellAddr::in_row("Hyperlink", None, RowKey::name(&link.row), "SubAddress");
        if !reads_ours(&res, &link.sheet, &addr) {
            continue;
        }
        let edit = sub_address_edit(doc, &link.address, &format!("{}/Sheet.{id}", link.page_name));
        if matches!(edit, CellEdit::Formula { .. }) {
            formulas.push((link.sheet.clone(), addr.clone()));
        }
        writes.push((link.sheet.clone(), addr, edit));
    }
    drop(res);
    if !writes.is_empty() {
        write_cells(doc, writes)?;
    }
    Ok(formulas)
}

/// The shape of page `page` that each name reaches, as a link finds it: the first shape, in one walk of the page, that holds it as its `Name` or its `NameU`.
fn first_names(doc: &Document, page: u32) -> FirstNames {
    let mut found = FirstNames::new();
    let Some(top) = doc.shapes_of(Owner::Page(page)) else { return found };
    let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
    let mut seen = 0usize;
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        seen += 1;
        if seen > MAX_SHAPES_PER_PAGE {
            break;
        }
        counts::link_read();
        if !shape.del {
            for name in [shape.name.as_ref(), shape.name_u.as_ref()].into_iter().flatten() {
                found.entry(Arc::clone(name)).or_insert(shape.id);
            }
        }
        if stack.len() < MAX_SHAPE_DEPTH {
            stack.push((&shape.children, 0));
        }
    }
    found
}

/// A link of this drawing that names a shape: its row's name, its address, the page, the page's name as written and the text after the slash.
fn local_link<'r>(doc: &Document, row: &'r Row) -> Option<(Arc<str>, &'r str, u32, &'r str, &'r str)> {
    let text = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).map(diacraft_doc::Value::text);
    let address = text("Address").unwrap_or_default();
    if !address.trim().is_empty() {
        return None;
    }
    let named = page_in(doc, text("SubAddress")?.trim())?;
    Some((Arc::clone(row.name.as_ref()?), address, named.page, named.name, named.shape?))
}
