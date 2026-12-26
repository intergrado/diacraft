//! What every kind of file keeps of the settings, what a save leaves out, and what a file may say that was made to do harm.

use diacraft_doc::RawAttrs;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};

use super::*;
use crate::support::odg_build::{Drawing, id_of, rect};
use crate::support::sheet_files_world::parts_of;

/// The first harmful entry: an attribute and elements of the standard and of DiaCraft beside those of another program, under the key `a`.
pub(in crate::io::formats::bpmnfile) const EVIL: &str = concat!(
    r#"<entry xmlns="urn:app.diacraft:extension" key="a"><part of="element"><attributes xmlns:acme="urn:example:acme" id="x" acme:ok="1"/><content>"#,
    r#"<bpmn:task xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" id="evil"/>"#,
    r#"<diacraft:shapeData xmlns:diacraft="urn:app.diacraft:extension"><diacraft:row name="Cost" value="1"/></diacraft:shapeData>"#,
    r#"<acme:ok xmlns:acme="urn:example:acme"/></content></part></entry>"#,
);

/// That of (c): a prefix that nothing declares.
pub(in crate::io::formats::bpmnfile) const UNDECLARED: &str = r#"<entry xmlns="urn:app.diacraft:extension" key="c"><part of="element"><content><nobody:says nobody:so="1"><nobody:more/></nobody:says></content></part></entry>"#;

/// The drawing that the file `name` of `dir` holds, by the reader of its format and with nothing an open does to it.
fn as_filed(dir: &Dir, name: &str) -> Document {
    let bytes = dir.read(name);
    match name.rsplit_once('.').unwrap().1 {
        "vsdx" => diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap().0,
        "diacraft" => diacraft_native::read(&bytes, &diacraft_native::Limits::default()).unwrap().0,
        _ => diacraft_odg::read(&bytes, &diacraft_odg::Limits::default()).unwrap().0,
    }
}

/// A VSDX file with one page and a box on it for each of `values`, numbered from 1, whose row `User.bpmn_settings` has a value with these attributes. Its data holds `entries`, and without them the
/// file has no part for the data.
fn file_of(values: &[&str], entries: Option<&str>) -> Vec<u8> {
    let of = |(at, value): (usize, &&str)| {
        let id = u32::try_from(at).unwrap() + 1;
        let cells = [("PinX", 1.5 * f64::from(id)), ("PinY", 5.0), ("Width", 1.0), ("Height", 0.75), ("LocPinX", 0.5), ("LocPinY", 0.375)];
        let cells: String = cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect();
        let path = concat!(
            r#"<Section N="Geometry" IX="0"><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#,
            r#"<Row T="RelLineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row></Section>"#
        );
        shape(id, &format!(r#"{cells}<Section N="User"><Row N="{ROW}"><Cell N="Value" {value}/></Row></Section>{path}"#))
    };
    let shapes: String = values.iter().enumerate().map(of).collect();
    let letter = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    let file = VsdxBuilder::new().page(PageSpec::new(0, "Process").sheet(letter).shapes(&shapes));
    match entries {
        Some(entries) => file.solution("DiaCraft", &format!(r#"<SolutionXML Name="DiaCraft">{}</SolutionXML>"#, data(entries))).build(),
        None => file.build(),
    }
}

/// The parts of the VSDX file `name` of `dir` that hold data of programs.
fn data_parts(dir: &Dir, name: &str) -> Vec<(String, Vec<u8>)> {
    let parts: Vec<(String, Vec<u8>)> = parts_of(&dir.read(name)).into_iter().filter(|(name, _)| name.contains("/solutions/")).collect();
    assert!(!parts.is_empty(), "the file has a part for the data");
    parts
}

/// The page of `s` as an SVG file.
fn drawn(s: &mut Session, dir: &Dir) -> String {
    run(s, "file.export", json!({"path": dir.path("page.svg")}));
    String::from_utf8(dir.read("page.svg")).unwrap()
}

/// Every kind of package keeps the rows and the entries, with no BPMN file written.
#[test]
fn bpmnkeep_v3_every_kind_of_package_keeps_the_rows_and_the_entries() {
    let dir = Dir::new();
    let (mut s, task) = with_every_holder();
    let there = (rows(doc(&s)), text(doc(&s)));
    for name in NAMES {
        let answer = run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert!(!answer.to_string().contains(SECRET), "{name}: the answer names no value of a setting");
        let mut again = opened(&dir.path(name));
        assert_eq!((rows(doc(&again)), text(doc(&again))), there, "{name}");
        assert!(!again.is_dirty(), "{name}: the open is no edit");
        let compared = run(&mut again, "drawing.compare", json!({"other": dir.path(name)}));
        assert_eq!(compared["same"], true, "{name}: {compared}");
        // And a save into that file after an edit.
        run(&mut again, "shape.move", json!({"page": 1, "ids": [task], "dx": 1, "dy": 0}));
        run(&mut again, "file.save", json!({}));
        let again = opened(&dir.path(name));
        assert_eq!((rows(doc(&again)), text(doc(&again))), there, "{name}, saved into");
    }
}

/// A flat drawing has no place for the rows of the document, so its shape alone has one.
#[test]
fn bpmnkeep_v3_a_flat_drawing_keeps_the_row_and_the_entry_of_its_shape() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.fodg", &Drawing::new().page(&rect("A", (1.0, 1.0, 4.0, 2.0), "")).flat_bytes()));
    let (page, shape) = (doc(&s).pages.get(0).unwrap().id, id_of(doc(&s), 0, "A"));
    hold(&mut s, &["a"]);
    name(&mut s, shape, "a");
    run(&mut s, "file.save", json!({}));
    let there = (vec![(format!("p{page}.s{shape}"), "a".to_owned())], text(doc(&s)));
    let mut again = opened(&dir.path("a.fodg"));
    assert_eq!((rows(doc(&again)), text(doc(&again))), there);
    run(&mut again, "shape.move", json!({"page": page, "ids": [shape], "dx": 1, "dy": 0}));
    run(&mut again, "file.save", json!({}));
    let mut again = opened(&dir.path("a.fodg"));
    assert_eq!((rows(doc(&again)), text(doc(&again))), there, "saved into");
    run(&mut again, "shape.delete", json!({"page": page, "ids": [shape]}));
    run(&mut again, "file.save", json!({}));
    assert!(!String::from_utf8(dir.read("a.fodg")).unwrap().contains(SECRET), "what the deleted shape held is not in the file");
    assert_eq!(keys(doc(&again)), ["a"], "the open drawing keeps it for Undo");
}

#[test]
fn bpmnkeep_v5_what_a_deleted_shape_held_is_in_no_file_and_undo_with_a_save_brings_it_back() {
    let dir = Dir::new();
    for name in NAMES {
        let (mut s, task) = with_a_task();
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert!(!holding(&dir, name, SECRET).is_empty(), "{name}: the search finds what is there");
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [task]}));
        run(&mut s, "file.save", json!({}));
        assert_eq!(holding(&dir, name, SECRET), Vec::<String>::new(), "{name}");
        assert_eq!(keys(doc(&s)), ["t"], "{name}: the open drawing keeps it for Undo");
        // No later save writes it back: into the file with no edit, into a new one, and into that with no edit.
        run(&mut s, "file.save", json!({}));
        assert_eq!(holding(&dir, name, SECRET), Vec::<String>::new(), "{name}, saved again");
        let copy = &format!("copy-{name}");
        run(&mut s, "file.save_as", json!({"path": dir.path(copy)}));
        assert_eq!(holding(&dir, copy, SECRET), Vec::<String>::new(), "{copy}");
        run(&mut s, "file.save", json!({}));
        assert_eq!(holding(&dir, copy, SECRET), Vec::<String>::new(), "{copy}, saved again");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "file.save", json!({}));
        let filed = as_filed(&dir, copy);
        assert_eq!((rows(&filed), keys(&filed)), (vec![(format!("p1.s{task}"), "t".to_owned())], vec!["t".to_owned()]), "{copy}, undone");
        assert_eq!(text(&filed), text(doc(&s)), "{copy}, undone");
    }
}

#[test]
fn a_save_leaves_out_the_entry_of_a_deleted_shape_alone() {
    let dir = Dir::new();
    for name in NAMES {
        let (mut s, task) = with_every_holder();
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [task]}));
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let filed = as_filed(&dir, name);
        assert_eq!(keys(&filed), ["d", "r", "p"], "{name}");
        assert_eq!(rows(&filed), rows(doc(&s)), "{name}");
    }
}

/// The recovery copy is for a drawing that goes on where it was, so nothing is taken out of it.
#[test]
fn the_recovery_copy_has_every_entry() {
    let dir = Dir::new();
    let (mut s, task) = with_a_task();
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [task]}));
    let path = dir.path("copy.diacraft");
    s.recovery_capture().unwrap().write(std::path::Path::new(&path)).unwrap();
    assert_eq!(text(&as_filed(&dir, "copy.diacraft")), text(doc(&s)));
}

#[test]
fn bpmnkeep_e10_an_entry_that_nothing_names_stays_in_its_file_until_the_first_edit() {
    let dir = Dir::new();
    let path = dir.write("a.vsdx", &file_of(&[r#"V="t" U="STR""#], Some(&(entry("t") + &entry("stray")))));
    let (parts, before) = (data_parts(&dir, "a.vsdx"), as_filed(&dir, "a.vsdx").diacraft);
    let mut s = opened(&path);
    assert_eq!(keys(doc(&s)), ["t", "stray"]);
    run(&mut s, "file.save", json!({}));
    assert_eq!(as_filed(&dir, "a.vsdx").diacraft, before);
    assert_eq!(data_parts(&dir, "a.vsdx"), parts, "not a byte of the data is another");
    run(&mut s, "shape.move", json!({"page": 0, "ids": [1], "dx": 0, "dy": 1}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(keys(&as_filed(&dir, "a.vsdx")), ["t"]);
    assert_eq!(holding(&dir, "a.vsdx", "stray"), Vec::<String>::new());
    run(&mut s, "file.save", json!({}));
    assert_eq!(keys(&as_filed(&dir, "a.vsdx")), ["t"], "nor does the next save write it back");
}

/// A file with harmful entries opens and is saved as it is, with no BPMN file written.
#[test]
fn bpmnkeep_v12_a_file_with_entries_made_to_do_harm_opens_and_is_saved_as_it_is() {
    let dir = Dir::new();
    let long = format!(r#"V="{}" U="STR""#, "k".repeat(1 << 20));
    let values = [r#"V="a" U="STR""#, r#"V="c" U="STR""#, r#"V="ab" F="&quot;a&quot;&amp;&quot;b&quot;""#, long.as_str()];
    let entries = format!("{EVIL}{}{UNDECLARED}{}", entry("a"), entry("ab"));
    let path = dir.write("a.vsdx", &file_of(&values, Some(&entries)));
    let (parts, before) = (data_parts(&dir, "a.vsdx"), as_filed(&dir, "a.vsdx").diacraft);
    let mut s = opened(&path);
    assert_eq!(keys(doc(&s)), ["a", "a", "c", "ab"]);
    assert!(drawn(&mut s, &dir).contains("<svg"));
    assert!(!s.is_dirty());
    run(&mut s, "file.save", json!({}));
    assert_eq!(as_filed(&dir, "a.vsdx").diacraft, before);
    assert_eq!(data_parts(&dir, "a.vsdx"), parts, "not a byte of the data is another");
    // An edit of the drawing: the second entry of a key, and the one that a formula seems to name, are named by nothing.
    run(&mut s, "shape.move", json!({"page": 0, "ids": [1], "dx": 0, "dy": 1}));
    run(&mut s, "file.save", json!({}));
    let filed = as_filed(&dir, "a.vsdx");
    assert_eq!(keys(&filed), ["a", "c"]);
    assert!(text(&filed).contains(r#"id="evil""#) && !text(&filed).contains(SECRET), "the first of two entries with one key is the one that stays");
}

/// The name of a kept element is a text in a `.diacraft` file, so it can be one that XML does not allow.
#[test]
fn bpmnkeep_v12_an_element_with_a_blank_in_its_name_stays_in_a_native_file() {
    let dir = Dir::new();
    let (mut s, _) = with_a_task();
    s.edit("test: a name with a blank", |doc| {
        let mut entries = element(doc).unwrap().children.clone();
        let Some(RawNode::Element(entry)) = entries.first_mut() else { panic!("no entry") };
        entry.children.push(RawNode::Element(RawElement { name: Arc::from("acme:no name"), attrs: RawAttrs::new(), children: Vec::new() }));
        assert!(doc.set_diacraft_child_as_given("bpmn_settings", Some(entries)));
        Ok(())
    })
    .unwrap();
    let given = element(doc(&s)).cloned();
    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    let mut again = opened(&dir.path("a.diacraft"));
    assert_eq!(element(doc(&again)).cloned(), given);
    assert!(drawn(&mut again, &dir).contains("<svg"));
    run(&mut again, "file.save", json!({}));
    assert_eq!(element(&as_filed(&dir, "a.diacraft")).cloned(), given);
}

/// A drawing whose data is gone opens with its rows and draws the same, with no BPMN file written.
#[test]
fn bpmnkeep_v17_a_drawing_whose_data_is_gone_opens_with_its_rows_and_draws_the_same() {
    let (with, without) = (Dir::new(), Dir::new());
    let values = [r#"V="t" U="STR""#];
    let mut whole = opened(&with.write("a.vsdx", &file_of(&values, Some(&entry("t")))));
    let mut bare = opened(&without.write("a.vsdx", &file_of(&values, None)));
    assert_eq!((keys(doc(&whole)), keys(doc(&bare))), (vec!["t".to_owned()], Vec::new()));
    assert_eq!(rows(doc(&bare)), rows(doc(&whole)));
    assert_eq!(drawn(&mut bare, &without), drawn(&mut whole, &with));
    run(&mut bare, "shape.move", json!({"page": 0, "ids": [1], "dx": 0, "dy": 1}));
    run(&mut bare, "file.save", json!({}));
    assert_eq!(rows(&as_filed(&without, "a.vsdx")), rows(doc(&whole)), "a key whose entry is lost stays");
}

#[test]
fn a_drawing_without_settings_has_no_word_of_them_in_any_file() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    for name in NAMES {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        run(&mut s, "shape.move", json!({"page": 1, "ids": [task], "dx": 0.1, "dy": 0}));
        run(&mut s, "file.save", json!({}));
        assert_eq!(holding(&dir, name, ROW), Vec::<String>::new(), "{name}");
        assert_eq!(as_filed(&dir, name).diacraft, doc(&s).diacraft, "{name}");
    }
}
