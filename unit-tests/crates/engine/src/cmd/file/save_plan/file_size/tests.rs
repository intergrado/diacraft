//! The size of the file of a drawing, known before it is made, beside the file that a save then makes.

use std::path::Path;
use std::sync::Arc;

use diacraft_container::zip::Archive;
use diacraft_sheetxml::model::SaveFigures;
use diacraft_testkit::package::{PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::ContentSize;
use serde_json::json;

use super::{BY_SHAPE_FROM, FileSize, PAGE_BYTES, PAGE_ITEMS, SHAPE_ITEMS, TREE_ITEM_BYTES, TREE_ITEM_TEXT, largest_taken};
use crate::{Session, memfs};

const CT_OLE: &str = "application/vnd.openxmlformats-officedocument.oleObject";

/// The file of one page of a part of its own that a drawing keeps, `kept` bytes of it.
fn file_with_a_part(kept: usize) -> Vec<u8> {
    let pkg = Pkg::new().part("/visio/embeddings/oleObject1.bin", CT_OLE, vec![7u8; kept]);
    VsdxBuilder::new().page(PageSpec::new(1, "Page").shapes(&shape(1, &cell("PinX", "1")))).with(pkg).build()
}

/// A session with the file `bytes` open.
fn opened(bytes: Vec<u8>) -> Session {
    memfs::use_on_this_thread(true);
    memfs::put(Path::new("/web/1/a.vsdx"), bytes, memfs::Keep::Held).unwrap();
    let mut s = Session::isolated();
    let read = s.execute("file.open", &json!({ "path": "/web/1/a.vsdx" }));
    memfs::use_on_this_thread(false);
    read.unwrap();
    s
}

/// What the entries of the package in `bytes` hold.
fn inflated(bytes: &[u8]) -> u64 {
    Archive::read(bytes, &diacraft_container::Limits::default()).unwrap().entries().iter().map(|entry| entry.size).sum()
}

/// The size of a file of one page.
fn of_a_page(items: u64, bytes: u64, row_items: u64, row_bytes: u64) -> FileSize {
    FileSize { parts: vec![ContentSize { items, bytes, row_items, row_bytes }], ..FileSize::default() }
}

/// A page is made and read back one shape at a time: what its tree takes is that of its largest shape. A page too small for that is one tree.
#[test]
fn a_large_page_takes_the_tree_of_its_largest_shape_and_a_small_page_its_own_tree() {
    // A page of 160 MB of shapes of 30,000 bytes.
    let (items, bytes) = (19_000_000, 160_000_000);
    let of_small_shapes = of_a_page(items, bytes, 3_800, 30_000);
    assert!(of_small_shapes.by_shape(0));
    assert_eq!(of_small_shapes.tree(0), 3_800 * TREE_ITEM_BYTES);
    // One of its shapes is a third of it.
    assert_eq!(
        of_a_page(items, bytes, items / 4, bytes / 3).tree(0),
        items / 4 * TREE_ITEM_BYTES + (bytes / 3).saturating_sub(items / 4 * TREE_ITEM_TEXT)
    );
    // A shape of one long text has the rest of the text besides.
    assert_eq!(of_a_page(1_000, bytes, 10, bytes / 3).tree(0), 10 * TREE_ITEM_BYTES + bytes / 3 - 10 * TREE_ITEM_TEXT);
    // The first page that is read shape by shape, and the last that is one tree.
    assert_eq!(of_a_page(100_000, BY_SHAPE_FROM, 100, 1_000).tree(0), 100 * TREE_ITEM_BYTES);
    let one_tree = of_a_page(100_000, BY_SHAPE_FROM - 1, 100, 1_000);
    assert!(!one_tree.by_shape(0));
    assert_eq!(one_tree.tree(0), 100_000 * TREE_ITEM_BYTES + BY_SHAPE_FROM - 1 - 100_000 * TREE_ITEM_TEXT);
}

#[test]
fn a_page_past_what_a_file_may_have_is_counted_as_the_largest_page_that_the_writer_makes() {
    let of = |page: u64, bytes: u64| SaveFigures {
        part_items: PAGE_ITEMS * page,
        part_bytes: PAGE_BYTES * bytes,
        child_items: SHAPE_ITEMS * page,
        child_bytes: PAGE_BYTES * bytes,
        ..SaveFigures::default()
    };
    let (largest, past) = (largest_taken(&of(1, 1)), largest_taken(&of(300, 900)));
    assert_eq!(largest, past);
    assert_eq!((past.items, past.bytes, past.row_items), (PAGE_ITEMS, PAGE_BYTES, SHAPE_ITEMS));
    // Every page of such a drawing is taken for that one.
    let size = FileSize { parts: vec![past], ..FileSize::default() };
    assert!(size.by_shape(0) && size.by_shape(7));
    assert_eq!(size.tree(7), size.tree(0));
}

/// The text is the writer's own count and the parts that every file has are counted with room, so no file is larger than it was said to be.
#[test]
fn the_file_that_a_save_makes_is_no_larger_than_it_was_said_to_be() {
    memfs::use_on_this_thread(true);
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    for n in 0..40 {
        s.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": f64::from(n % 8), "y": f64::from(n / 8) })).unwrap();
    }
    for splice in [false, true] {
        let doc = s.document().unwrap();
        let said = FileSize::of(doc, s.source().map(crate::file::OpenFile::bytes), (!splice).then_some(false));
        if splice {
            let stands_on = s.source().unwrap().bytes();
            assert_eq!(said.stands_on, stands_on.len() as u64);
            // (Some of the small parts of the file are the drawing's own bytes.)
            let kept: u64 = doc.parts.iter().map(|part| part.bytes.len() as u64).sum();
            assert!(said.before <= inflated(stands_on) && said.before + kept >= inflated(stands_on), "{said:?}, and {kept} bytes kept");
        } else {
            assert_eq!((said.stands_on, said.before), (0, 0), "a new drawing stands on no file");
        }
        let packed = said.packed(0);
        s.execute("file.save_as", &json!({ "path": "/web/1/a.vsdx" })).unwrap();
        let made = s.source().unwrap().bytes();
        assert!(inflated(made) <= said.text + said.pictures, "{} bytes in the parts, and {said:?}", inflated(made));
        assert!(made.len() as u64 <= packed, "a file of {} bytes, and {packed} said", made.len());
        let first = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        s.execute("shape.move", &json!({ "ids": [first], "dx": 0.5, "dy": 0.0 })).unwrap();
    }
    memfs::use_on_this_thread(false);
}

/// The parts that a drawing keeps as they are stand once in memory, whatever package holds them: only the file has them again.
#[test]
fn a_part_that_the_drawing_keeps_is_counted_in_the_file_and_in_no_package() {
    const KEPT: usize = 3 << 20;
    let s = opened(file_with_a_part(KEPT));
    let doc = s.document().unwrap();
    assert!(doc.parts.iter().any(|part| part.bytes.len() == KEPT), "the drawing keeps the object");
    let said = FileSize::of(doc, s.source().map(crate::file::OpenFile::bytes), None);
    assert!(said.blobs >= KEPT as u64 && said.packed(0) >= KEPT as u64, "{said:?}");
    assert!(said.pictures < 1 << 20 && said.before < 1 << 20 && said.text < 1 << 20, "{said:?}");
    // The same object again in the list takes no more, and one of its own does.
    let mut twice = doc.clone();
    let part = doc.parts.iter().find(|part| part.bytes.len() == KEPT).unwrap().clone();
    twice.parts.push(part.clone());
    assert_eq!(FileSize::of(&twice, None, Some(false)).blobs, said.blobs);
    let mut own = part;
    let bytes: Vec<u8> = own.bytes.iter().map(|byte| byte ^ 1).collect();
    Arc::make_mut(&mut own).bytes = Arc::from(bytes);
    twice.parts.push(own);
    assert_eq!(FileSize::of(&twice, None, Some(false)).blobs, said.blobs + KEPT as u64);
}
