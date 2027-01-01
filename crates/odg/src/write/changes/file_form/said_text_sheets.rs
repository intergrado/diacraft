//! The text of a shape on a style sheet that the file holds as a paragraph style, said by the shape's own rows. **Another program gives a paragraph nothing of the style that the shape names for its
//! text, nor of that style's parent**, so what such a sheet gives beside the sheet of the shape's line and fill is put in the first `Paragraph` and `Character` rows, and the
//! paragraphs and spans of the file say it. The links stay as they are.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, Resolver, RowKey, Shape, ShapeList, SheetRef, Style};

/// The sections of a sheet whose first row says how the words look.
const SECTIONS: [&str; 2] = ["Paragraph", "Character"];

/// The cells that a paragraph style sheet gives beside another sheet, each with the section of its first row.
type Given = Arc<Vec<(CellAddr, Cell)>>;

/// A shape that lacks a cell: the place of its page, its path through the groups, and the cells.
type Lacking = (usize, Vec<usize>, Vec<(CellAddr, Cell)>);

/// The drawing whose shapes on a paragraph style sheet hold in their rows what that sheet gives beside the sheet of their line and fill, or `None` when no shape lacks a cell of it.
pub(super) fn said(doc: &Document) -> Option<Document> {
    let sheets: HashSet<u32> = doc.styles.iter().filter(|style| is_of_paragraphs(style)).map(|style| style.id).collect();
    if sheets.is_empty() {
        return None;
    }
    let resolver = Resolver::new(doc);
    let mut by_links: HashMap<(u32, u32), Given> = HashMap::new();
    let mut lacking: Vec<Lacking> = Vec::new();
    for (page_at, page) in doc.pages.iter().enumerate() {
        let mut path: Vec<usize> = Vec::new();
        for (shape, depth) in page.shapes.walk() {
            path.truncate(depth.saturating_add(1));
            match path.get_mut(depth) {
                Some(at) => *at = at.saturating_add(1),
                None => path.push(0),
            }
            let Links { line, text, .. } = shape.sheet.links;
            let (line, text) = (line.unwrap_or(0), text.unwrap_or(0));
            if line == text || !sheets.contains(&text) {
                continue;
            }
            let given = by_links.entry((line, text)).or_insert_with(|| given(&resolver, (line, text)));
            let cells: Vec<(CellAddr, Cell)> = given.iter().filter(|(addr, _)| !holds(shape, addr)).cloned().collect();
            if !cells.is_empty() {
                lacking.push((page_at, path.clone(), cells));
            }
        }
    }
    if lacking.is_empty() {
        return None;
    }
    let mut model = doc.clone();
    for (page_at, path, cells) in lacking {
        let Some(page) = model.pages.get_mut(page_at).map(Arc::make_mut) else { continue };
        let Some(shape) = at_path(&mut page.shapes, &path) else { continue };
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (addr, cell) in cells {
            // (A cell that the sheet cannot take stays the style sheet's: a sheet that is full takes none.)
            let _ = sheet.set_cell(&addr, cell);
        }
    }
    Some(model)
}

fn is_of_paragraphs(style: &Style) -> bool {
    style.ext.get().is_some_and(|data| data.odf.family.as_deref() == Some("paragraph"))
}

/// The cells of the first rows that the style sheet `text`, or one above it, holds and whose value is another on the sheet `line`.
fn given(resolver: &Resolver<'_>, (line, text): (u32, u32)) -> Given {
    let mut names: Vec<CellAddr> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut next = Some(text);
    // The sheets above, each once; the root's cells are every sheet's and are not looked for.
    while let Some(id) = next.filter(|&id| id != 0 && seen.insert(id)) {
        let Some(style) = resolver.style(id) else { break };
        for section in style.sheet.sections.iter().filter(|section| SECTIONS.contains(&section.name.as_str())) {
            for row in section.rows.iter().filter(|row| row.ix == Some(0)) {
                for name in row.cells.keys() {
                    let addr = CellAddr::in_row(section.name.as_str(), None, RowKey::Ix(0), name.as_str());
                    if !names.contains(&addr) {
                        names.push(addr);
                    }
                }
            }
        }
        next = style.sheet.links.text;
    }
    let value = |sheet: u32, addr: &CellAddr| resolver.resolve(&SheetRef::Style(sheet), addr).and_then(|found| found.value.cell.cloned());
    let given = names.into_iter().filter_map(|addr| {
        let mine = value(text, &addr)?;
        let theirs = value(line, &addr).and_then(|cell| cell.value);
        // The value alone: a formula of the style sheet is the sheet's own.
        (mine.value != theirs).then(|| (addr, Cell { value: mine.value, unit: mine.unit, ..Cell::default() }))
    });
    Arc::new(given.collect())
}

/// Whether the shape's own sheet says the cell.
fn holds(shape: &Shape, addr: &CellAddr) -> bool {
    matches!(shape.sheet.lookup(addr), diacraft_doc::Lookup::Found(_) | diacraft_doc::Lookup::Deleted)
}

/// The shape at `path` in `shapes`, to change.
fn at_path<'a>(shapes: &'a mut ShapeList, path: &[usize]) -> Option<&'a mut Shape> {
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(shapes.get_mut(*first)?);
    for at in rest {
        shape = Arc::make_mut(shape.children.get_mut(*at)?);
    }
    Some(shape)
}
