//! What a drawing is given before it is written: the page names and the formulas and links that follow a renamed page, the form of a language cell and of a cell of another page, the rows of letters
//! that the words of a shape use, the whole text block of a shape and the local pin of a grouped instance.

pub(crate) mod common_form;
mod filed;
pub(crate) mod follow;
pub(crate) mod hrefs;
pub(crate) mod member_pins;
pub(crate) mod names;
pub(crate) mod place;
pub(crate) mod plain_languages;
pub(crate) mod text_blocks;
pub(crate) mod text_rows;
pub(crate) mod written_cells;

use diacraft_doc::Document;

/// The drawing `doc` as another program reads it aright: without the rows of letters that no words use ([`text_rows`]), and with the cells that the program reads as 0 where a shape holds none, the
/// rest of a text block ([`text_blocks`]) and the local pin of each grouped instance ([`member_pins`]). `None` when no shape needs a change. `held` is the drawing the file reads as, for a save into it.
pub(crate) fn fit_for_readers(doc: &Document, held: Option<&Document>) -> Option<Document> {
    let used = text_rows::text_rows(doc, held);
    let whole = text_blocks::text_blocks(used.as_ref().unwrap_or(doc), held).or(used);
    member_pins::member_pins(whole.as_ref().unwrap_or(doc), held).or(whole)
}
