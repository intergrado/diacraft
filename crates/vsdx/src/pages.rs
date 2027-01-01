//! What a drawing is given before it is written: the page names and the formulas and links that follow a renamed page, the form of a language cell and of a cell of another page, the rows of letters
//! that the words of a shape use, the whole text block of a shape, the local pin of a grouped instance, the numbers of the rows of a path, and the cells that another program needs and
//! DiaCraft does not.

mod added_cells;
pub(crate) mod common_form;
mod filed;
pub(crate) mod filed_faces;
pub(crate) mod follow;
pub(crate) mod hrefs;
pub(crate) mod layer_cells;
pub(crate) mod member_pins;
pub(crate) mod names;
pub(crate) mod open_paths;
pub(crate) mod own_fills;
pub(crate) mod path_rows;
pub(crate) mod picture_cells;
pub(crate) mod place;
pub(crate) mod plain_languages;
pub(crate) mod table_select;
mod table_words;
pub(crate) mod text_blocks;
pub(crate) mod text_rows;
pub(crate) mod text_runs;
pub(crate) mod written_cells;

pub use added_cells::AddedCells;
use diacraft_doc::{Document, Resolver, Shape};
use diacraft_opc::Package;

use crate::report::Variant;

/// A drawing and the drawing that its file reads as, if the save is into a file.
struct Sides<'d, 'h> {
    now: Resolver<'d>,
    held: Option<Resolver<'h>>,
}

impl<'d, 'h> Sides<'d, 'h> {
    fn of(now: &'d Document, held: Option<&'h Document>) -> Self {
        Sides { now: Resolver::new(now), held: held.map(Resolver::new) }
    }
}

/// The drawing `doc` as another program reads it aright: with the rows of each path numbered 1, 2, 3 and on ([`path_rows`]), without the rows of letters that no words use ([`text_rows`]), and with the
/// cells that the program reads as 0 where a shape holds none, the rest of a text block ([`text_blocks`]) and the local pin of each grouped instance ([`member_pins`]). `None` when no shape needs a
/// change. `held` is the drawing the file reads as, for a save into it.
pub(crate) fn fit_for_readers(doc: &Document, held: Option<&Document>) -> Option<Document> {
    let numbered = path_rows::path_rows(doc, held);
    let used = text_rows::text_rows(numbered.as_ref().unwrap_or(doc), held).or(numbered);
    let whole = text_blocks::text_blocks(used.as_ref().unwrap_or(doc), held).or(used);
    member_pins::member_pins(whole.as_ref().unwrap_or(doc), held).or(whole)
}

/// `doc` as the file `pkg` of the variant `variant` holds it: in the form of its other cells ([`common_form`]) and with the cells that another program needs ([`for_other_programs`]). `base` is the
/// drawing the file reads as. `None` when nothing is needed, and the list of the cells added for another program.
pub(crate) fn as_the_file_holds(doc: &Document, base: &Document, pkg: &Package, variant: Option<Variant>) -> (Option<Document>, AddedCells) {
    let common = common_form::in_file(doc, base, pkg, variant);
    let (with, added) = for_other_programs(common.as_ref().unwrap_or(doc), Some(base));
    (with.or(common), added)
}

/// The drawing `doc` with the cells that another program needs to show and edit it as DiaCraft does, and that DiaCraft itself does without: `NoFill` on an open path with nothing to fill
/// ([`open_paths`]), the whole cells of a layer row ([`layer_cells`]), a table whose cells can be taken ([`table_select`]), the box of a picture ([`picture_cells`]) and the word that a fill colour of a shape's
/// own is no gradient ([`own_fills`]). `None` when nothing is needed. `held` is the drawing the file reads as, for a save into it, which gets back what the file says and adds only what an edit calls for. With it, the list of what was added.
pub(crate) fn for_other_programs(doc: &Document, held: Option<&Document>) -> (Option<Document>, AddedCells) {
    let mut added = AddedCells::default();
    let mut out: Option<Document> = None;
    for pass in [open_paths::open_paths, layer_cells::layer_cells, table_select::table_select, picture_cells::picture_cells, own_fills::own_fills] {
        out = pass(out.as_ref().unwrap_or(doc), held, &mut added).or(out);
    }
    (out, added)
}

/// Whether `shape` says something else than `old`, the shape of the same `ID` that the file holds. A group is not edited by an edit of a member.
fn is_edited(shape: &Shape, old: &Shape) -> bool {
    shape.sheet != old.sheet || shape.text != old.text || shape.foreign != old.foreign
}
