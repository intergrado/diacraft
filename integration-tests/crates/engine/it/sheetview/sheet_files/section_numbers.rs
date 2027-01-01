//! The row numbers of a section (`IX`) in a VSDX file that a save rewrites: which it drops, which it keeps, and the numbering of a long section.

use serde_json::json;

use super::{P1, SH10, SH11, add_row, call, open, set};
use crate::io::check::save_check_splice::names_nothing;
use crate::support::odg_build::Dir;
use crate::support::sheet_files_world as world;
use crate::support::sheet_files_world::{changed_parts, parts_of, sheets_differ};

/// The text of a part of a package.
fn text_of(bytes: &[u8], part: &str) -> String {
    String::from_utf8(parts_of(bytes).remove(part).unwrap_or_else(|| panic!("no part {part}"))).unwrap()
}

/// **A section a save rewrites has no `IX` but a Geometry section's, and a section no edit reaches keeps the file's own**. The drawing holds
/// an `IX` on the Connection section of shape 11 and on the User section of shape 10 (a file written by another program may), and on every Geometry section; an edit that reaches the first
/// takes it off, the second stays as the file had it, and every Geometry section keeps its `IX`; the sheets read back as they were edited (the model keeps the attribute until the file is read).
#[test]
fn a_section_a_sheet_edit_reaches_loses_its_ix_but_a_geometry_section_and_a_section_no_edit_reaches_keep_theirs() {
    let count = |xml: &str, tag: &str| xml.matches(tag).count();
    let original = world::package("vsdx");
    let before = text_of(&original, P1);
    let (connection, user, geometry) = ("<Section N=\"Connection\" IX=\"0\"", "<Section N=\"User\" IX=\"0\"", "<Section N=\"Geometry\" IX=\"");
    assert_eq!((count(&before, connection), count(&before, user)), (1, 1), "the drawing holds both");
    let dir = Dir::new();
    let path = dir.write("world.vsdx", &original);
    let mut s = open(&path, "vsdx").unwrap();
    add_row(&mut s, SH11, "Connections", json!({}));
    names_nothing(&s.execute("file.save", &json!({})).unwrap()).unwrap();
    let saved = dir.read("world.vsdx");
    let after = text_of(&saved, P1);
    assert_eq!(count(&after, connection), 0, "the section the edit reached has no IX");
    assert!(after.contains("<Section N=\"Connection\">"), "{after}");
    assert_eq!(count(&after, user), 1, "the section no edit reached keeps the file's");
    assert_eq!(count(&after, geometry), count(&before, geometry), "every Geometry section keeps its IX");
    let mut back = open(&path, "vsdx").unwrap();
    assert!(sheets_differ(s.document().unwrap(), back.document().unwrap(), false).is_empty());
    // An edit that reaches the User section of shape 10 takes its number off too, and keeps the other as it was.
    set(&mut back, SH10, "User.Rate", "9");
    names_nothing(&back.execute("file.save", &json!({})).unwrap()).unwrap();
    let last = text_of(&dir.read("world.vsdx"), P1);
    assert_eq!((count(&last, connection), count(&last, user)), (0, 0));
    assert_eq!(count(&last, geometry), count(&before, geometry));
}

/// A section of 31,273 rows (the most a file of the sample set holds in one) takes an insert near its start: every row after it is numbered again, the save patches each row's `IX` and no
/// other part of the file is touched, and the file reads back the rows as they are numbered. **The cost is held to counts** in the patcher's own test (`integration-tests/crates/sheetxml/it/sheet/patch_moved.rs`):
/// here the save and the reopen end, in the size of the file.
#[test]
fn a_section_of_31273_rows_numbered_again_is_saved_and_read_back() {
    let n = 31_273u32;
    let rows: String = (1..=n)
        .map(|k| {
            let t = if k == 1 { "MoveTo" } else { "RelLineTo" };
            format!(r#"<Row T="{t}" IX="{k}"><Cell N="X" V="0.001"/><Cell N="Y" V="0"/></Row>"#)
        })
        .collect();
    let shape = format!(
        r#"<Shape ID="11" Type="Shape"><Cell N="Width" V="3"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/>{rows}</Section><Section N="Scratch"><Row IX="0"><Cell N="A" V="1"/></Row></Section></Shape>"#
    );
    let original = diacraft_testkit::package::VsdxBuilder::new().page(diacraft_testkit::package::PageSpec::new(1, "Page-1").shapes(&shape)).build();
    let dir = Dir::new();
    let path = dir.write("big.vsdx", &original);
    let mut s = open(&path, "vsdx").unwrap();
    let started = std::time::Instant::now();
    call(&mut s, "sheet.add_row", SH11, json!({"section": "Geometry1", "after": 2}));
    s.execute("file.save", &json!({})).unwrap();
    eprintln!("an insert in 31,273 rows, renumbered and saved: {:?}", started.elapsed());
    let saved = dir.read("big.vsdx");
    let (changed, removed, added) = changed_parts(&original, &saved);
    let changed: Vec<String> = changed.into_iter().filter(|n| !n.starts_with("/docProps/")).collect();
    assert_eq!((changed, removed, added), (vec![P1.to_owned()], Vec::new(), Vec::new()));
    let back = open(&path, "vsdx").unwrap();
    let doc = back.document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    assert_eq!(section.rows.len(), n as usize + 1);
    assert_eq!(section.rows.iter().map(|r| r.ix).collect::<Vec<_>>(), (1..=n + 1).map(Some).collect::<Vec<_>>());
    assert!(sheets_differ(s.document().unwrap(), back.document().unwrap(), false).is_empty());
}
