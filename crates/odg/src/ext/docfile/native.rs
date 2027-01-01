//! What the document holds that the reader rebuilds from the native parts: the document's sheet, each page's id, name and sheet, and each style sheet's.

mod native_page;

pub(crate) use native_page::NativePage;

use crate::ext::docfile::LAYOUT_SIZE_CELLS;
use crate::ext::docfile::NativeStyle;
use crate::ext::docfile::page_layout::as_it_gives;
use crate::ext::docfile::sorted_copies;
use crate::ext::units::entries::in_unit;
use crate::ext::units::{Of, lengths};
use crate::read::values::cells::{self, SCALE_TYPE, custom_scale};
use crate::write::Structure;
use diacraft_doc::{Cell, Document, Sheet};
use std::borrow::Cow;
use std::sync::Arc;

/// What the document holds that the reader rebuilds from the native parts: the document's sheet, each page's id, name and sheet, and each style sheet's. The writer
/// compares the model with it to say what the document file holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct Native {
    pub sheet: Arc<Sheet>,
    pub pages: Vec<NativePage>,
    pub styles: Vec<NativeStyle>,
    /// The `Layer` section a page that has no layer set of its own reads: the document's (`None` when it holds no row a page reads). A page the writer adds is written with no
    /// layer set, so this is the section its markup gives it, whatever the pages the file has read.
    pub new_page_layers: Option<Arc<diacraft_doc::Section>>,
    /// For each background page, by its place: the name of its master page and, where the file's entry says one, of the master page of its own background page.
    pub masters: std::collections::HashMap<usize, (String, Option<String>)>,
    /// The copies of master pages: each name and the name of the master page it is a copy of, by name.
    pub copies: Vec<(String, String)>,
}

impl Native {
    /// The native markup of the document as it will be after a save that writes the model's pages' native cells (a page's size, margins and orientation are
    /// written into the layout, so the file's markup then gives the model's values), in the order of the model's pages: each page of the model is the page of
    /// the file it was (`st`), or a page the save adds, which takes what the first page of the file has beside its layout cells. A page is read under the `ID` of its place
    /// (the pages that are not backgrounds from 0, the background pages after them) and a page that is not a background under its `draw:name` as its universal name.
    pub(crate) fn after(&self, doc: &Document, st: &Structure, entries: &crate::write::Entries) -> Native {
        let foreground = u32::try_from(doc.pages.iter().filter(|p| !p.background).count()).unwrap_or(u32::MAX);
        let (mut next_foreground, mut next_background) = (0u32, 0u32);
        let pages = doc
            .pages
            .iter()
            .enumerate()
            .map(|(at, model)| {
                let from = st.matched.get(at).copied().flatten().or(st.template).and_then(|h| self.pages.get(h));
                let id = if model.background {
                    next_background = next_background.saturating_add(1);
                    foreground.saturating_add(next_background - 1)
                } else {
                    next_foreground = next_foreground.saturating_add(1);
                    next_foreground - 1
                };
                let mut sheet = from.map(|p| Arc::clone(&p.sheet)).unwrap_or_default();
                // A page the save adds has no layer set of its own: its markup gives it the rows of the document's, and not those the first page of the file reads (which
                // are its own when it has a layer set of its own).
                if st.matched.get(at).copied().flatten().is_none() {
                    let key = diacraft_doc::SectionKey::new("Layer", None);
                    if sheet.section(&key) != self.new_page_layers.as_ref() {
                        let s = Arc::make_mut(&mut sheet);
                        s.sections.retain(|sec| !(sec.name == diacraft_doc::SectionName::new("Layer") && sec.ix.is_none()));
                        if let Some(rows) = &self.new_page_layers {
                            s.sections.push(Arc::clone(rows));
                        }
                    }
                }
                // A save writes a page's size into its layout, and the reader gives the paper of the size a layout says: a page given another size is predicted the paper of that size.
                if ["PageWidth", "PageHeight"].iter().any(|name| number(&sheet, name) != number(&model.sheet, name)) {
                    put_paper(&mut sheet, &model.sheet);
                }
                for name in crate::write::PAGE_CELL_NAMES {
                    let now = model.sheet.cells.get(name);
                    if sheet.cells.get(name) != now {
                        let s = Arc::make_mut(&mut sheet);
                        match now {
                            Some(c) => {
                                let cell = as_written(name, c, s.cells.get(name), &model.sheet);
                                s.cells.insert(diacraft_doc::CellName::new(name), as_it_gives(&cell));
                            }
                            None => {
                                s.cells.remove(name);
                            }
                        }
                    }
                }
                put_scale_type(&mut sheet, crate::paper::made_has_a_scale().then(custom_scale));
                // A page on a master page of its background page takes the margins and the orientation of that master page's layout from the markup, not its own: its own then ride in
                // its entry, and one it has none of is gone.
                let mut layout_way = false;
                if let Some(paper) = entries.papers.get(&at) {
                    let given = match *paper {
                        crate::write::Paper::Model(place) => doc.pages.get(place).map(|p| {
                            let held = st.matched.get(place).copied().flatten().and_then(|h| self.pages.get(h));
                            (&p.sheet, true, layout_way_after(&p.sheet, held))
                        }),
                        crate::write::Paper::Held(h) => self.pages.get(h).map(|p| (&p.sheet, false, p.layout_way)),
                    };
                    if let Some((given, models, way)) = given {
                        layout_way = way;
                        take_paper(&mut sheet, given, models);
                    }
                }
                let name_u = if model.background { from.and_then(|p| p.name_u.clone()) } else { Some(Arc::clone(&model.name)) };
                NativePage { id, name_u, sheet, layout_way }
            })
            .collect();
        let styles = styles_after(&self.styles, doc);
        Native {
            sheet: Arc::clone(&self.sheet),
            pages,
            styles,
            new_page_layers: self.new_page_layers.clone(),
            masters: entries.backgrounds.clone(),
            copies: sorted_copies(&entries.copies),
        }
    }

    /// What the model is compared with, `self` being the markup [`after`](Native::after) the save. **A save that is not `edited` otherwise keeps the file**, and with it what the settings say of
    /// the scale: each page then has the type of its scale that the markup of the file as it is, `file`, gives it. One that writes the file says the type its settings then give.
    pub(crate) fn judged(&self, file: &Native, st: &Structure, edited: bool) -> Cow<'_, Native> {
        if edited {
            return Cow::Borrowed(self);
        }
        let mut kept = self.clone();
        for (page, held) in kept.pages.iter_mut().zip(&st.matched) {
            if let Some(held) = held.and_then(|h| file.pages.get(h)) {
                put_scale_type(&mut page.sheet, held.sheet.cells.get(SCALE_TYPE).cloned());
            }
        }
        Cow::Owned(kept)
    }
}

// A read report is compared as a value in tests; this bookkeeping is no part of what the read found.
impl PartialEq for Native {
    fn eq(&self, _: &Native) -> bool {
        true
    }
}

impl Eq for Native {}

/// Puts the type of its scale that a file gives a page, `read`: the one the reader gives every page where the settings say a scale, and none where they say none (`page_sheet`). A save may give the
/// settings a scale, or take it from them, so what the file it is spliced into gave the page is not what the next read finds.
fn put_scale_type(sheet: &mut Arc<Sheet>, read: Option<Cell>) {
    if sheet.cells.get(SCALE_TYPE) == read.as_ref() {
        return;
    }
    let cells = &mut Arc::make_mut(sheet).cells;
    match read {
        Some(cell) => {
            cells.insert(diacraft_doc::CellName::new(SCALE_TYPE), cell);
        }
        None => {
            cells.remove(SCALE_TYPE);
        }
    }
}

/// A style sheet the model has that the file lacks is written as an empty common style (`write/splice/styles/newstyles.rs`): the file's markup alone gives it its links, and
/// the document file carries the rest of the sheet.
fn styles_after(styles: &[NativeStyle], doc: &Document) -> Vec<NativeStyle> {
    let mut styles = styles.to_vec();
    truncate_styles(&mut styles, doc);
    let from = styles.len();
    let mut taken = taken_style_names(&styles);
    let names = model_style_names(doc, from, &mut taken);
    let places = style_places(doc);
    for (offset, (at, style)) in doc.styles.iter().enumerate().skip(from).enumerate() {
        let name: Option<Arc<str>> = names.get(offset).map(|n| Arc::from(n.as_str()));
        // A reader shows a common style by its `style:display-name`, and by its name where it has none.
        let shown =
            name.as_deref().and_then(|n| crate::write::splice::styles::newstyles::shown_in_markup(style, n)).map(Arc::from).or_else(|| name.clone());
        let sheet = Sheet { links: crate::write::splice::styles::newstyles::markup_links(doc, at, &places), ..Sheet::default() };
        styles.push(NativeStyle { name: shown, name_u: name, sheet: Arc::new(sheet) });
    }
    styles
}

/// A style sheet of the file that the model no longer has is taken out of the file by the save (`write/splice/styles/newstyles.rs`): the markup after the save does not hold it.
fn truncate_styles(styles: &mut Vec<NativeStyle>, doc: &Document) {
    styles.truncate(doc.styles.len());
}

/// The names the new ones are written under (the model writer's, which are the name of the `NameU` where that is free and another where it is not) and the links the markup gives them: a style
/// whose links the markup can say (one style before it) has them as they are, and any other has the parent of its first link, the true ones riding in the entry.
fn taken_style_names(styles: &[NativeStyle]) -> std::collections::HashSet<String> {
    styles.iter().filter_map(|s| s.name_u.as_deref().map(str::to_owned)).collect()
}

/// (The probes were charged by the plan, which made the same names.)
fn model_style_names(doc: &Document, from: usize, taken: &mut std::collections::HashSet<String>) -> Vec<String> {
    crate::write::splice::styles::newstyles::model_names(doc, from, taken, &mut 0)
}

/// (A model whose `ID`s cannot be mapped is refused by the plan of the styles, which asks for the same map.)
fn style_places(doc: &Document) -> std::collections::HashMap<u32, usize> {
    crate::write::splice::styles::newstyles::places_of(doc).unwrap_or_default()
}

/// `cell`, the model's page cell `name`, as the markup after a save gives it: a length in the unit the markup has it in (`was`), or, for one the
/// markup gains, in the unit of the model's page. The model's own unit, where it is another, rides in the page entry's `units`.
fn as_written(name: &str, cell: &Cell, was: Option<&Cell>, page: &Sheet) -> Cell {
    if !lengths::own_length(Of::Page, name) {
        return cell.clone();
    }
    let unit = was.map_or_else(|| page.cells.get("PageWidth").and_then(|width| width.unit.clone()), |was| was.unit.clone());
    in_unit(cell, unit)
}

/// The number of the cell `name` of `sheet`.
fn number(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cells.get(name).and_then(|cell| cell.value.as_ref()?.number())
}

/// Gives `sheet`, what the markup of the page will give, the paper that the reader works out of the size the page `model` has: the size on paper, which the drawing's scale is not part of.
fn put_paper(sheet: &mut Arc<Sheet>, model: &Sheet) {
    let ratio = number(model, "PageScale")
        .zip(number(model, "DrawingScale"))
        .filter(|(_, drawing)| *drawing > 0.0)
        .map_or(1.0, |(paper, drawing)| paper / drawing);
    let size = number(model, "PageWidth").zip(number(model, "PageHeight"));
    let wanted =
        size.and_then(|(width, height)| diacraft_doc::paper::kind_of_size(width * ratio, height * ratio)).map(|kind| cells::plain(f64::from(kind)));
    if sheet.cells.get("PaperKind") == wanted.as_ref() {
        return;
    }
    let address = diacraft_doc::CellAddr::direct("PaperKind");
    match wanted {
        // A sheet of the markup holds far fewer cells than a sheet may.
        Some(cell) => {
            Arc::make_mut(sheet).set_cell(&address, cell).ok();
        }
        None => {
            Arc::make_mut(sheet).remove_cell(&address);
        }
    }
}

/// Whether the layout after a save names the way its paper is held, for a page whose layout cells are replaced from `sheet`.
/// With no baseline page (a new page) a way the model names is written; a baseline layout that names one keeps it; and a way that changed from the layout's computed one is written.
fn layout_way_after(sheet: &Sheet, baseline: Option<&NativePage>) -> bool {
    let way = |sheet: &Sheet| {
        sheet.cells.get("PrintPageOrientation").and_then(|cell| cell.value.as_ref()?.number()).filter(|way| *way == 1.0 || *way == 2.0)
    };
    let Some(baseline) = baseline else { return way(sheet).is_some() };
    let (now, was) = (way(sheet), way(&baseline.sheet));
    if baseline.layout_way {
        if now.is_some() {
            return true;
        }
        let number = |name: &str| sheet.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
        return number("PageWidth")
            .zip(number("PageHeight"))
            .is_some_and(|(width, height)| was == Some(f64::from(diacraft_doc::paper::way_of_size(width, height))));
    }
    now.is_some() && now != was
}

/// Puts on `sheet` the margins and the print orientation `given` holds, and takes off those it holds none of: the page cells of a page layout but its
/// width and height. A cell of a page of the model (`models`) is given in the unit `sheet` has it in.
fn take_paper(sheet: &mut Arc<Sheet>, given: &Sheet, models: bool) {
    for &name in crate::write::PAGE_CELL_NAMES.iter().skip(LAYOUT_SIZE_CELLS) {
        let address = diacraft_doc::CellAddr::direct(name);
        let wanted = given.cells.get(name).map(as_it_gives);
        if sheet.cells.get(name) == wanted.as_ref() {
            continue;
        }
        match wanted {
            // A sheet of the markup holds far fewer cells than a sheet may.
            Some(cell) => {
                let cell = match sheet.cells.get(name).filter(|_| models) {
                    Some(was) => in_unit(&cell, was.unit.clone()),
                    None => cell,
                };
                Arc::make_mut(sheet).set_cell(&address, cell).ok();
            }
            None => {
                Arc::make_mut(sheet).remove_cell(&address);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/native/tests.rs"]
mod tests;
