//! The tables of a page of an open drawing as a save reads them: each marked group, its cells, and what the words of a cell need.

use std::sync::Arc;

use diacraft_doc::{CellMark, Document, MAX_SHAPE_DEPTH, MemberMark, Owner, Page, Shape, ShapeRef, TableMark};

/// One cell of a table in a drawing: the group's member, and its mark.
pub(super) struct Member<'d> {
    /// The place of the member in the group.
    pub at: u32,
    pub shape: &'d Arc<Shape>,
    pub mark: CellMark,
}

/// A table of a page.
pub(super) struct Table<'d> {
    pub group: &'d Shape,
    /// The place of the group among the shapes of its page, from the outermost list.
    pub path: Vec<u32>,
    pub mark: TableMark,
}

/// The tables of the page, in groups too.
pub(super) fn tables_of(page: &Page) -> Vec<Table<'_>> {
    let mut out = Vec::new();
    let mut lists = vec![(Vec::new(), &page.shapes)];
    while let Some((above, shapes)) = lists.pop() {
        for (at, shape) in shapes.iter().enumerate() {
            let mut path = above.clone();
            path.push(u32::try_from(at).unwrap_or(u32::MAX));
            if let Some(mark) = shape.ext.get().and_then(|data| TableMark::of(&data.odf)) {
                out.push(Table { group: shape, path, mark });
            } else if path.len() <= MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                lists.push((path, &shape.children));
            }
        }
    }
    out
}

/// The cells of the table's group.
pub(super) fn members(group: &Shape) -> Vec<Member<'_>> {
    let cells = group.children.iter().enumerate().filter_map(|(at, shape)| {
        let MemberMark::Cell(mark) = MemberMark::of(&shape.ext.get()?.odf)? else { return None };
        Some(Member { at: u32::try_from(at).ok()?, shape, mark })
    });
    cells.collect()
}

/// The height the words of the cell need at its width, its margins included, in inches of the page, measured as the rows of a table grow for them. `None` for words that cannot be measured.
pub(super) fn need(doc: &Document, page: &Page, table: &Table<'_>, cell: &Member<'_>) -> Option<f64> {
    let mut path = table.path.clone();
    path.push(cell.at);
    let width = cell.shape.sheet.cell("Width").and_then(|cell| cell.value.as_ref()?.number())?;
    crate::draw::tables::need_of(doc, &ShapeRef { owner: Owner::Page(page.id), path }, width)
}
