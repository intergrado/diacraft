//! The action tags of a shape and of a page's own sheet: the rows of the `ActionTag` section, and where the point of each is on the
//! page. The window seats a button at the point; this file says where the point is and when the tag shows, and works nothing else out.

use std::collections::HashSet;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Resolver, RowKey, SectionKey, Shape, ShapeRef, SheetRef};

use super::{cut, truth};
use crate::draw::inside::{self, Inside};
use crate::draw::sheet::read::Reader;
use crate::draw::worked::{RowView, Worked};
use crate::draw::{Problem, require_shape};

/// The most tags read from one shape or page, in the order of its rows.
pub const MAX_TAGS: usize = 32;
/// The most rows an `ActionTag` section may have to be read at all.
const MAX_TAG_ROWS: usize = 256;

/// When a tag shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shows {
    /// While the pointer rests on its shape.
    #[default]
    Pointer,
    /// While its shape is selected.
    Selected,
    Always,
}

/// One row of the `ActionTag` section.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionTag {
    /// The row's name.
    pub row: String,
    pub tag_name: String,
    pub description: String,
    /// The point the button is seated at, in the shape's own frame.
    pub x: f64,
    pub y: f64,
    /// `XJustify` and `YJustify`: 0, 1 or 2.
    pub x_justify: u8,
    pub y_justify: u8,
    pub shows: Shows,
    pub disabled: bool,
}

/// A tag of the page's own sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetTag {
    pub tag: ActionTag,
    /// Where the point of the tag is on the page, in the paper's inches. None for a place that is not finite.
    pub at: Option<(f64, f64)>,
}

/// A tag as the page has it.
#[derive(Clone, Debug, PartialEq)]
pub struct PageTag {
    /// The shape that holds the tag, and the top-level shape it is or is in.
    pub shape: u32,
    pub root: u32,
    pub tag: ActionTag,
    /// Where the point of the tag is on the page, in the paper's inches.
    pub at: (f64, f64),
    /// The corners of the shape's box on the page, in the paper's inches.
    pub corners: [(f64, f64); 4],
}

impl Shows {
    /// The number of the cell: 0, 1 or 2.
    pub fn number(self) -> u8 {
        match self {
            Shows::Pointer => 0,
            Shows::Selected => 1,
            Shows::Always => 2,
        }
    }
}

/// A cell of 0, 1 or 2; anything else is 0.
fn choice(row: &RowView<'_, '_>, name: &str) -> u8 {
    match row.number(name).filter(|n| n.is_finite()) {
        Some(n) if (0.5..1.5).contains(&n) => 1,
        Some(n) if (1.5..2.5).contains(&n) => 2,
        _ => 0,
    }
}

fn finite(row: &RowView<'_, '_>, name: &str) -> f64 {
    row.number(name).filter(|n| n.is_finite()).unwrap_or(0.0)
}

fn section() -> SectionKey {
    SectionKey::new("ActionTag", None)
}

/// Whether the cell `name` of the row holds what a place can be made of: a number, or nothing, which is 0. A value that is no number, an infinity's `1.#INF` among them, is none.
fn placeable(row: &RowView<'_, '_>, name: &str) -> bool {
    row.number(name).is_some() || row.text(name).is_none_or(|text| text.trim().is_empty())
}

/// The tags of `sheet`, the first [`MAX_TAGS`] of them, and whether `X` and `Y` of each are finite; none for a section of more than [`MAX_TAG_ROWS`] rows.
fn read<'a>(res: &Resolver<'a>, worked: &Worked<'a>, sheet: &SheetRef) -> Vec<(ActionTag, bool)> {
    let key = section();
    let Some(Ok(rows)) = res.effective_rows_within(sheet, &key, MAX_TAG_ROWS) else { return Vec::new() };
    let tags = rows.iter().filter_map(|effective| {
        let row = worked.row(sheet, &key, effective);
        let RowKey::Name(name) = row.key() else { return None };
        let shows = match choice(&row, "DisplayMode") {
            1 => Shows::Selected,
            2 => Shows::Always,
            _ => Shows::Pointer,
        };
        let placed = placeable(&row, "X") && placeable(&row, "Y");
        let tag = ActionTag {
            row: name.to_string(),
            tag_name: cut(&row.text("TagName").unwrap_or_default()),
            description: cut(&row.text("Description").unwrap_or_default()),
            x: finite(&row, "X"),
            y: finite(&row, "Y"),
            x_justify: choice(&row, "XJustify"),
            y_justify: choice(&row, "YJustify"),
            shows,
            disabled: truth(&row, "Disabled"),
        };
        Some((tag, placed))
    });
    tags.take(MAX_TAGS).collect()
}

/// The tags of shape `id` of `page`, in the order of their rows.
pub fn shape_tags(doc: &Document, page: u32, id: u32) -> Result<Vec<ActionTag>, Problem> {
    let at = require_shape(doc, page, id)?;
    Ok(read(&Resolver::new(doc), &Worked::new(doc), &SheetRef::Shape(at)).into_iter().map(|(tag, _)| tag).collect())
}

/// The tags of the page's own sheet, in the order of their rows, each with its point: `X` and `Y` are a place on the page from its lower left corner, at the page's drawing scale.
pub fn page_sheet_tags(doc: &Document, page: u32) -> Vec<SheetTag> {
    let per_inch = Reader::new(doc).units_per_inch(page);
    let found = read(&Resolver::new(doc), &Worked::new(doc), &SheetRef::Page(page));
    let place = |tag: ActionTag, placed: bool| {
        let at = (tag.x / per_inch, tag.y / per_inch);
        SheetTag { at: (placed && at.0.is_finite() && at.1.is_finite()).then_some(at), tag }
    };
    found.into_iter().map(|(tag, placed)| place(tag, placed)).collect()
}

/// Calls `each` with every shape of the page and of its groups that is not deleted, in document order, with its path and the `ID` of the top-level shape it is or is in, until it returns false.
/// Inside a group ([`Inside`]) these are the shapes of the group alone, and its members stand for the top-level shapes.
fn each_shape(doc: &Document, page: u32, mut each: impl FnMut(&Shape, &[u32], u32) -> bool) {
    let Some((base, shapes)) = inside::list(doc, page, Inside::group_on(page)) else { return };
    let base_length = base.len();
    let mut path: Vec<u32> = base;
    let mut root = 0;
    // The depth below which the members of a deleted shape are passed over.
    let mut deleted: Option<usize> = None;
    for (shape, depth) in shapes.walk().to_depth(MAX_SHAPE_DEPTH).take(MAX_SHAPES_PER_PAGE) {
        let length = base_length.saturating_add(depth);
        if path.len() > length {
            path.truncate(length.saturating_add(1));
            if let Some(last) = path.last_mut() {
                *last = last.saturating_add(1);
            }
        } else {
            path.push(0);
        }
        if depth == 0 {
            root = shape.id;
        }
        if deleted.is_some_and(|at| depth > at) {
            continue;
        }
        deleted = shape.del.then_some(depth);
        if !shape.del && !each(shape, &path, root) {
            return;
        }
    }
}

fn at_path(page: u32, path: &[u32]) -> ShapeRef {
    ShapeRef { owner: Owner::Page(page), path: path.to_vec() }
}

/// Whether a shape of the page, or of the group the call is inside, holds a tag, so that a page with none costs a window one walk and no more.
pub fn page_has_tags(doc: &Document, page: u32) -> bool {
    let res = Resolver::new(doc);
    let key = section();
    let mut found = false;
    each_shape(doc, page, |_, path, _| {
        let sheet = SheetRef::Shape(at_path(page, path));
        found = matches!(res.effective_rows_within(&sheet, &key, MAX_TAG_ROWS), Some(Ok(rows)) if !rows.is_empty());
        !found
    });
    found
}

/// The tags of the top-level shapes `wanted` of the page, those of their members included, in one walk of the page.
pub fn page_tags(doc: &Document, page: u32, wanted: &HashSet<u32>) -> Vec<PageTag> {
    let (res, worked, reader) = (Resolver::new(doc), Worked::new(doc), Reader::new(doc));
    let per_inch = reader.units_per_inch(page);
    let paper = |p: (f64, f64)| (p.0 / per_inch, p.1 / per_inch);
    let mut out = Vec::new();
    each_shape(doc, page, |shape, path, root| {
        if !wanted.contains(&root) {
            return true;
        }
        let at = at_path(page, path);
        for (tag, _) in read(&res, &worked, &SheetRef::Shape(at.clone())) {
            let point = paper(reader.to_page(&at, (tag.x, tag.y)));
            let corners = reader.corners(&at).map(paper);
            let finite = |p: &(f64, f64)| p.0.is_finite() && p.1.is_finite();
            if finite(&point) && corners.iter().all(finite) {
                out.push(PageTag { shape: shape.id, root, tag, at: point, corners });
            }
        }
        true
    });
    out
}
