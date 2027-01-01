//! What the start tags of a table's elements say: the attributes the writer of a table reads and changes.

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use crate::package::unescape;
use crate::table::counts::stated;
use crate::write::markup::scan::{CellTag, RowTag};

/// One attribute of a start tag: its place and its qualified name and value as written.
pub(super) struct Attr<'b> {
    pub name: &'b str,
    pub value: &'b str,
    pub span: AttrSpan,
}

/// The elements of the cells of one row, each with the first column it stands for and how many.
pub(super) type Columns<'t> = Vec<(u32, u32, &'t CellTag)>;

/// The attributes of the start tag at `open`; none for a tag that cannot be read.
pub(super) fn attributes(bytes: &[u8], open: (usize, usize)) -> Vec<Attr<'_>> {
    let mut spans = Vec::new();
    if tag_attributes(bytes, open.0, open.1, &mut spans).is_none() {
        return Vec::new();
    }
    let text = |(from, to): (usize, usize)| bytes.get(from..to).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or_default();
    spans.into_iter().map(|span| Attr { name: text(span.name), value: text(span.value), span }).collect()
}

/// The attribute whose local name is `local`, under any prefix but the declarations of namespaces.
pub(super) fn attribute<'b>(bytes: &'b [u8], open: (usize, usize), local: &str) -> Option<Attr<'b>> {
    attributes(bytes, open).into_iter().find(|attr| attr.name.split_once(':').is_some_and(|(prefix, name)| prefix != "xmlns" && name == local))
}

/// What the attribute `local` of the tag counts, 1 for none.
pub(super) fn count(bytes: &[u8], open: (usize, usize), local: &str) -> u32 {
    let text = attribute(bytes, open, local).map(|attr| unescape(attr.value.as_bytes()));
    stated(text.as_deref())
}

/// The name of the element whose start tag is at `open`, its prefix included.
pub(super) fn name_of(bytes: &[u8], open: (usize, usize)) -> &str {
    let tag = bytes.get(open.0.saturating_add(1)..open.1).and_then(|tag| std::str::from_utf8(tag).ok()).unwrap_or_default();
    tag.split(|c: char| c.is_ascii_whitespace() || matches!(c, '/' | '>')).next().unwrap_or_default()
}

/// The name of a cell in a row that is called `row`: under the same prefix.
pub(super) fn cell_in(row: &str) -> String {
    row.rsplit_once(':').map_or_else(|| "table-cell".to_owned(), |(prefix, _)| format!("{prefix}:table-cell"))
}

/// The name of a column after the column that is called `column`: under the same prefix.
pub(super) fn column_in(column: &str) -> String {
    column.rsplit_once(':').map_or_else(|| "table-column".to_owned(), |(prefix, _)| format!("{prefix}:table-column"))
}

/// The places of the rows of a table, each with the first row it stands for and how many.
pub(super) fn rows_of<'t>(bytes: &[u8], rows: &'t [RowTag]) -> Vec<(u32, u32, &'t RowTag)> {
    let mut first = 0_u32;
    rows.iter()
        .map(|row| {
            let repeated = count(bytes, row.open, "number-rows-repeated");
            let at = first;
            first = first.saturating_add(repeated);
            (at, repeated, row)
        })
        .collect()
}

/// The places of the cells of `row`: each start tag is read once, however many places are asked for.
pub(super) fn columns_of<'t>(bytes: &[u8], row: &'t RowTag) -> Columns<'t> {
    let mut first = 0_u32;
    row.cells
        .iter()
        .map(|cell| {
            let repeated = count(bytes, cell.open, "number-columns-repeated");
            let at = first;
            first = first.saturating_add(repeated);
            (at, repeated, cell)
        })
        .collect()
}

/// The one of `places`, rows or cells in the order of their first places, that holds the place `at`.
pub(super) fn holding<T>(places: &[(u32, u32, T)], at: u32) -> Option<&(u32, u32, T)> {
    let after = places.partition_point(|(first, ..)| *first <= at);
    places.get(after.checked_sub(1)?).filter(|(first, repeated, _)| at.saturating_sub(*first) < *repeated)
}
