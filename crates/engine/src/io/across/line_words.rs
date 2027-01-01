//! **The text block of a connector's label, in a file for other programs** (of `docs/commands/connectors.md`).
//!
//! A drawing holds a label's block as wide and as high as its connector, in a frame that turns with the line, and turns the words back by a number. Another program that lays the connector out anew
//! gives it a level frame, as wide as the way across and as high as the way up: the block is then a quarter of an inch wide, or has a height below zero, and the number turns the words over.
//! So a VSDX file holds a block that goes by the words and a turn that takes off whatever angle the connector has ([`form`]).
//!
//! * **It is the file's and not the drawing's**, as the wider block of a long word is: [`put_in`] gives it to the copy that is written, and [`taken_out`] takes it off a drawing that is read
//!   ([`back`]). So a label is drawn, routed and saved in any other format by the cells it had.
//! * What the drawing held in each cell stands in a `User` row of the connector ([`rows`]).
//! * A connector that comes back in another program's frame keeps the block of the file, for its own is right only in a frame that turns with the line.
//! * The words stay where they are drawn: a label that wraps at its block goes on wrapping there, and one that stands at a side of its block keeps the size of it as a number.

mod back;
mod fit;
mod form;
mod rows;

use std::collections::{HashMap, HashSet};

use diacraft_calc::Budget;
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, Page, Shape, ShapeList, ShapeRef};

use super::hold::{put_on_page, rewrite_places};
use super::untouched::is_the_same_page;
use crate::draw::Reader;
use fit::Fit;

/// The steps of the evaluator that one save, or one open, may spend on these labels: those of one commit. The labels past them keep the block they have.
const STEPS: u64 = Budget::DEFAULT_STEPS;

/// The connectors that a save gives the block, beside those that its file holds with it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Given<'a> {
    /// Those of every page: a file written from the drawing alone, and a Save As.
    All,
    /// Those of the pages of this drawing that are not as the file has them.
    Edited(&'a Document),
    /// None: a save with no edit writes what its file holds.
    AsFiled,
}

/// The file that a save goes into.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Filed<'a> {
    /// The drawing as the file holds it.
    pub held: &'a Document,
    /// The same without what is the file's alone, as an open gives it.
    pub plain: &'a Document,
}

/// The connectors of a page of the file that hold the block, by their `ID`: each as the file has it and as an open gives it.
type Held<'a> = HashMap<u32, (&'a Shape, &'a Shape)>;

impl<'a> Filed<'a> {
    fn on_page(&self, page: u32) -> Held<'a> {
        let mut held = Held::new();
        if let (Some(filed), Some(plain)) = (self.held.page(page), self.plain.page(page)) {
            held_in(&filed.shapes, &plain.shapes, 0, &mut held);
        }
        held
    }
}

fn held_in<'a>(filed: &'a ShapeList, plain: &'a ShapeList, depth: usize, held: &mut Held<'a>) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    // (An open takes no shape out and moves none.)
    for (filed, plain) in filed.iter().zip(plain.iter()) {
        if rows::has_one(filed) {
            held.entry(filed.id).or_insert((&**filed, &**plain));
        }
        held_in(&filed.children, &plain.children, depth.saturating_add(1), held);
    }
}

/// The drawing as a file for other programs holds it: with the block on each connector of DiaCraft's of the pages that `given` says. `None` when no connector needs one. A connector that is in `file`
/// as it is in the drawing keeps the block it has there, whatever faces this machine measures its words in.
pub(crate) fn put_in(doc: &Document, file: Option<Filed<'_>>, given: Given<'_>) -> Option<Document> {
    let reader = Reader::new(doc);
    let mut fit = Fit::new(&reader, STEPS);
    let edited = edited_pages(given, file);
    let mut walked = 0_u64;
    let mut out: Option<Document> = None;
    for (index, page) in doc.pages.iter().enumerate() {
        let held = file.map(|file| file.on_page(page.id)).unwrap_or_default();
        let is_given = match given {
            Given::All => true,
            Given::Edited(_) => edited.contains(&page.id),
            Given::AsFiled => false,
        };
        if !is_given && held.is_empty() {
            continue;
        }
        let mut change = |shape: &Shape, place: &[u32]| {
            if shape.del {
                return None;
            }
            match held.get(&shape.id) {
                Some((filed, plain)) if !is_given || **plain == *shape => rows::as_filed(shape, filed),
                _ if is_given => fit.dressed(&ShapeRef { owner: Owner::Page(page.id), path: place.to_vec() }),
                _ => None,
            }
        };
        if let Some(shapes) = rewrite_places(&page.shapes, &mut change, &mut walked, &mut Vec::new()).ok().flatten() {
            put_on_page(doc, &mut out, index, shapes);
        }
    }
    out
}

/// The drawing of a file with each connector's label in its own block again: what [`put_in`] put in is taken off. `None` when no connector has one of the file's.
pub(crate) fn taken_out(doc: &Document) -> Option<Document> {
    if !doc.pages.iter().any(|page| page.shapes.walk().any(|(shape, _)| rows::has_one(shape))) {
        return None;
    }
    let reader = Reader::new(doc);
    let mut steps = STEPS;
    let mut walked = 0_u64;
    let mut out: Option<Document> = None;
    for (index, page) in doc.pages.iter().enumerate() {
        let mut change = |shape: &Shape, place: &[u32]| {
            rows::has_one(shape)
                .then(|| back::given_back(&reader, &ShapeRef { owner: Owner::Page(page.id), path: place.to_vec() }, shape, &mut steps))
        };
        if let Some(shapes) = rewrite_places(&page.shapes, &mut change, &mut walked, &mut Vec::new()).ok().flatten() {
            put_on_page(doc, &mut out, index, shapes);
        }
    }
    out
}

/// The pages of the session's drawing that are not as the file has them.
fn edited_pages(given: Given<'_>, file: Option<Filed<'_>>) -> HashSet<u32> {
    let (Given::Edited(session), Some(file)) = (given, file) else { return HashSet::new() };
    let is_filed = |page: &Page| file.plain.page(page.id).is_some_and(|plain| is_the_same_page(page, plain));
    session.pages.iter().filter(|page| !is_filed(page)).map(|page| page.id).collect()
}
