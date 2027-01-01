//! The data fields Edit Item and Edit Data Graphic offer: the engine's list with the values a row compares.

use diacraft_engine::doc::Document;
use diacraft_engine::draw::data_graphic::data_fields;

/// A data field the dialog offers.
pub(crate) use diacraft_engine::draw::data_graphic::data_fields::ComparedField as PageField;

/// The most shapes of the page whose values are read for the lists, and the most fields listed.
const MAX_SHAPES_READ: usize = 2_000;
const MAX_FIELDS_LISTED: usize = 256;

/// The data fields of `page`: the visible columns of the data sets first, by the name they show, then the Shape Data of its shapes, a name once in any letter case.
pub(crate) fn page_fields(doc: &Document, page: u32) -> Vec<PageField> {
    data_fields::compared_fields(doc, page, MAX_FIELDS_LISTED, MAX_SHAPES_READ).unwrap_or_default()
}
