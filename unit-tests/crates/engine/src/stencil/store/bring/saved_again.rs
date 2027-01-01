//! **A master that a drawing was saved with is found again as its own, no other is taken for it**, **and a shape of it looks in the file as it did in the drawing**, for any small master: pictures of
//! each kind, texts of several runs, arrowheads, paths of any row numbers, open and closed, layers, and members of groups.
//!
//! The masters have no GUID, so what they hold is all that tells them. A drawing that no file holds and one opened from a file get the master, with a shape made from it, and are written and read again.

mod change;
mod made;
mod picture;
mod words;

use std::cell::RefCell;
use std::sync::Arc;

use diacraft_doc::{Cell, Document, Row, Section, Shape, ShapeList, Text};
use diacraft_render::Renderer;
use diacraft_render::export::export_png;
use diacraft_svg::{SvgOptions, export_page};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell};
use diacraft_vsdx::{Limits, OriginalBytes, WriteOptions, read, write_with};
use proptest::prelude::*;

use self::change::change;
use self::made::made;
use self::words::{Piece, parts, pieces};
use super::super::{Identity, bring_master};

const NO_IDS: Identity = Identity { unique_is_unique: false, base_is_unique: false };

/// The most that a colour of a pixel, of 255, can differ by where nobody sees a difference: letters that are drawn as one run and as two differ by 1 at an edge.
const UNSEEN: u8 = 2;

/// What a shape made from the master has of its own: words with marks, and a row of the first path.
#[derive(Clone, Debug)]
struct Own {
    words: Option<Vec<Piece>>,
    row: Option<u32>,
}

/// A drawing that the master was dropped on, before it was written and as its file reads.
struct Saved {
    what: &'static str,
    drawing: Document,
    file: Document,
}

fn own() -> impl Strategy<Value = Own> {
    (prop::option::weighted(0.3, pieces()), prop::option::weighted(0.2, 0..9u32)).prop_map(|(words, row)| Own { words, row })
}

fn read_back(bytes: &[u8]) -> Document {
    read(bytes, &Limits::default()).unwrap_or_else(|why| panic!("the file: {why}")).0
}

/// Brings the master of `from` into `doc`, as a drop does. → whether `doc` had it.
fn is_found(doc: &mut Document, from: &Document) -> bool {
    let masters = doc.masters.len();
    let brought = bring_master(doc, from, 0, NO_IDS).unwrap_or_else(|why| panic!("the drop: {why}"));
    assert_eq!(doc.masters.len(), masters + usize::from(brought.added));
    !brought.added
}

/// Puts a shape made from the first shape of the first master of `doc` on its first page.
fn put_shape(doc: &mut Document, own: &Own) {
    let master = Arc::clone(doc.masters.get(0).unwrap());
    let Some(top) = master.shapes.get(0) else { return };
    let mut next = 1;
    let mut shape = standing_for(top, &mut next);
    (shape.master, shape.master_shape) = (Some(master.id), None);
    shape.text = own.words.as_ref().map(|words| Arc::new(Text { parts: parts(words), ..Text::default() }));
    if let Some(ix) = own.row {
        let mut path = Section::new("Geometry", Some(0));
        path.rows.push(Row::indexed(ix, Some("LineTo"), vec![("X", Cell::number(0.25)), ("Y", Cell::number(0.75))]));
        Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(path));
    }
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(shape));
}

/// A shape that stands for the shape `of` of a master, with one for each of its members.
fn standing_for(of: &Shape, next: &mut u32) -> Shape {
    let id = *next;
    *next += 1;
    let members: Vec<Arc<Shape>> = of.children.iter().map(|member| Arc::new(standing_for(member, next))).collect();
    Shape { kind: of.kind.clone(), master_shape: Some(of.id), children: ShapeList::from_vec(members), ..Shape::new(id) }
}

fn written(doc: &Document, original: Option<&OriginalBytes<'_>>) -> Vec<u8> {
    write_with(doc, original, &WriteOptions::default()).unwrap_or_else(|why| panic!("the save: {why}")).bytes
}

/// The drawings that the master of `from` is dropped on: one that no file held, that one written into its own file, and one opened from a file without the master.
fn saved(from: &Document, own: &Own) -> [Saved; 3] {
    let mut new = Document::new_blank();
    assert!(!is_found(&mut new, from));
    put_shape(&mut new, own);
    let first = written(&new, None);
    let once = read_back(&first);

    let mut edited = once.clone();
    Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.push(Arc::new(Shape::new(900)));
    let twice = read_back(&written(&edited, Some(&OriginalBytes { bytes: &first, baseline: Some(&once) })));

    let size = cell("PageWidth", "8.5") + &cell("PageHeight", "11");
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(&size)).build();
    let empty = read_back(&bytes);
    let mut opened = empty.clone();
    assert!(!is_found(&mut opened, from));
    put_shape(&mut opened, own);
    let into = read_back(&written(&opened, Some(&OriginalBytes { bytes: &bytes, baseline: Some(&empty) })));
    [
        Saved { what: "written new", drawing: new, file: once },
        Saved { what: "written new and saved again", drawing: edited, file: twice },
        Saved { what: "saved into a file", drawing: opened, file: into },
    ]
}

/// The colours of the pixels of `png`.
fn pixels(png: &[u8]) -> Vec<u8> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap_or_else(|why| panic!("the picture: {why}"));
    let mut pixels = vec![0; reader.output_buffer_size().expect("a small picture")];
    reader.next_frame(&mut pixels).unwrap_or_else(|why| panic!("the picture: {why}"));
    pixels
}

/// Whether a person sees the same on the first page of both. Two drawings that are written alike look alike; else the pictures tell, for a drawing also says what nobody sees (the fill of a straight
/// line).
fn look_alike(one: &Document, other: &Document) -> bool {
    thread_local! {
        static RENDERER: RefCell<Renderer> = RefCell::new(Renderer::new());
    }
    RENDERER.with_borrow_mut(|renderer| {
        let mut drawn = |doc| export_page(renderer, doc, 1, &SvgOptions::default()).unwrap_or_else(|why| panic!("the drawing: {why}")).bytes;
        if drawn(one) == drawn(other) {
            return true;
        }
        let mut pictured = |doc| pixels(&export_png(renderer, doc, 1, 48.0).unwrap_or_else(|why| panic!("the picture: {why}")).bytes);
        let (one, other) = (pictured(one), pictured(other));
        one.len() == other.len() && one.iter().zip(&other).all(|(one, other)| one.abs_diff(*other) <= UNSEEN)
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_master_is_found_again_in_each_file_that_it_was_saved_in(made in made(), own in own()) {
        let from = made.stencil();
        for Saved { what, mut file, .. } in saved(&from, &own) {
            prop_assert!(is_found(&mut file, &from), "{what}: a second copy of {:#?}", from.masters.get(0));
        }
    }

    /// The drawing holds one master, and the other that is dropped differs from it in one place. Where a person sees that, the drawing gets it too.
    #[test]
    fn a_master_that_looks_otherwise_is_never_taken_for_the_one_that_was_saved((made, change, own) in (made(), change(), own())) {
        let (from, other) = (made.stencil(), change.made_to(&made).stencil());
        for Saved { what, mut file, .. } in saved(&from, &own) {
            if is_found(&mut file, &other) {
                prop_assert!(look_alike(&from, &other), "{what}: the drawing holds another master than the one that is dropped");
            }
        }
    }

    /// What a save adds for other programs changes nothing that a person sees: neither of the master nor of what the shape has of its own.
    #[test]
    fn a_shape_of_a_master_looks_in_the_file_as_in_the_drawing((made, own) in (made(), own())) {
        for Saved { what, drawing, file } in saved(&made.stencil(), &own) {
            prop_assert!(look_alike(&drawing, &file), "{what}: the file shows another picture");
        }
    }
}
