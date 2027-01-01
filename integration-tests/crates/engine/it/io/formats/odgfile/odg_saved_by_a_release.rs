//! **A drawing that an earlier release read from an `.odg` and saved as a VSDX file or as a `.diacraft` file is saved as an `.odg`, and the `.odg` shows what that file shows.** The earlier release kept what the
//! first `.odg` said beside the cells, and this one can read the same words as other cells: a marker as another line end, for one. The cells of the drawing win.
//!
//! The files are 0.3.0's: `<name>-saved-by-0.3.0.vsdx` and `.diacraft`, made by that program from `<name>.fodg`, and those of a drawing with a master from the steps in `master-steps.jsonl`.

use diacraft_container::Work;
use diacraft_container::zip::Archive;
use diacraft_doc::{Document, Shape};
use diacraft_engine::{Session, check};
use diacraft_odg::{Form, Limits, OriginalPackage, WriteOptions, write_with};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

use super::odg_from_vsdx::{Trip, differences};
use crate::run;
use crate::support::native_common::{Dir, opened, status};
use crate::support::odg_build::{content_of, part_of, read_back, without_ours};

/// The two files 0.3.0 saved of the drawing `$name`.
macro_rules! saved {
    ($name:literal) => {
        &[("a.diacraft", include_bytes!(concat!("odg_saved_by_a_release/", $name, "-saved-by-0.3.0.diacraft")))]
    };
}

/// Two lines and a rectangle with the markers of another program that 0.3.0 took for the line end 4 of size 2, and a line whose markers are still read as that.
const LINE_ENDS: Saved = saved!("line-ends");
/// A common style with a marker, stated twice, and the two shapes that follow it.
const STYLE_TWICE: Saved = saved!("style-twice");
/// A group in a group in a group, none with a name. The one in the middle has a glue point of the file.
const GROUPS: Saved = saved!("groups");
/// The first line of [`LINE_ENDS`] as a master, and one shape of it.
const MASTER: Saved = saved!("master");

/// The page of every drawing here.
const PAGE: u32 = 0;

/// The line end 4 of size 2 at both ends, which is what 0.3.0 showed for every marker of another program.
const FOUR: [i64; 4] = [4, 2, 4, 2];

/// The files 0.3.0 saved of one drawing, each with a name that says what it is: the `.diacraft` file first, and the VSDX file where the tree holds it.
pub(super) type Saved = &'static [(&'static str, &'static [u8])];

/// The number and the size of the begin and of the end of each shape on the page, as DiaCraft shows them.
fn ends(s: &mut Session) -> Vec<[Value; 4]> {
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    let shown = run(s, "shape.formatting", json!({ "page": PAGE, "ids": ids }));
    let shapes = shown["shapes"].as_array().unwrap();
    shapes.iter().map(|shape| ["begin_arrow", "begin_arrow_size", "end_arrow", "end_arrow_size"].map(|name| shape[name].clone())).collect()
}

/// The numbers of `ends` without the sizes: a program that knows nothing of DiaCraft's data tells the size by the width of the marker.
fn numbers(ends: Vec<[Value; 4]>) -> Vec<[Value; 2]> {
    ends.into_iter().map(|[begin, _, end, _]| [begin, end]).collect()
}

/// `ends` with the numbers as [`Value`]s.
fn all(ends: &[[i64; 4]]) -> Vec<[Value; 4]> {
    ends.iter().map(|end| end.map(|number| json!(number))).collect()
}

/// The ends that a program shows that knows nothing of DiaCraft's data in the file `bytes`.
fn ends_elsewhere(bytes: &[u8]) -> Vec<[Value; 4]> {
    let dir = Dir::new();
    ends(&mut opened(&dir.write("a.odg", &without_ours(bytes))))
}

/// The automatic style that the shape called `name` has in the content `xml`.
fn style_of<'x>(xml: &'x str, name: &str) -> &'x str {
    let named = xml.find(&format!(r#"draw:name="{name}""#)).unwrap_or_else(|| panic!("no shape {name}: {xml}"));
    let element = &xml[xml[..named].rfind('<').unwrap()..];
    let start = element.find(r#"draw:style-name=""#).unwrap() + r#"draw:style-name=""#.len();
    let style = &element[start..start + element[start..].find('"').unwrap()];
    let from = xml.find(&format!(r#"<style:style style:name="{style}""#)).unwrap_or_else(|| panic!("no style {style}: {xml}"));
    &xml[from..from + xml[from..].find("</style:style>").unwrap()]
}

/// Saves the drawing of `s` as an `.odg`, whose check finds nothing, and which holds the drawing when it is opened again: its bytes.
#[track_caller]
pub(super) fn saved_whole(s: &mut Session, dir: &Dir, what: &str) -> Vec<u8> {
    let path = dir.path("saved.odg");
    let said = s.execute("file.save_as", &json!({ "path": path })).unwrap_or_else(|e| panic!("{what}: {e}"));
    let again = opened(&path);
    let differs = check::explain_odg(s.document().unwrap(), again.document().unwrap());
    assert_eq!(said["checked"]["classes"], json!([]), "{what}: {differs:#?}");
    assert_eq!(differs, Vec::<String>::new(), "{what}");
    dir.read("saved.odg")
}

/// Every shape of the page, the members of groups after their group.
fn shapes(doc: &Document) -> Vec<Arc<Shape>> {
    let mut left: Vec<Arc<Shape>> = doc.pages.get(0).unwrap().shapes.iter().rev().cloned().collect();
    let mut found = Vec::new();
    while let Some(shape) = left.pop() {
        left.extend(shape.children.iter().rev().cloned());
        found.push(shape);
    }
    found
}

/// The connection points of each group of the page: the `ID` of the group, and the place and the direction of each point, with a direction the file does not say as `None`.
fn points(doc: &Document) -> Vec<(u32, Vec<[Option<f64>; 4]>)> {
    let groups = shapes(doc).into_iter().filter(|shape| !shape.children.is_empty());
    let of = |shape: Arc<Shape>| {
        let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Connection").flat_map(|section| section.rows.iter());
        let number = |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).and_then(|cell| cell.value.as_ref()?.number());
        (shape.id, rows.map(|row| ["X", "Y", "DirX", "DirY"].map(|cell| number(row, cell))).collect())
    };
    groups.map(of).collect()
}

/// The drawings, saved as they are: the `.odg` holds what the file shows, a save of it with no change leaves its bytes, and one after a shape was moved holds the drawing. Of what the earlier release kept for its
/// style sheets only the marker is gone that is read as another line end now, with the flag that centres it.
#[test]
fn a_drawing_of_an_earlier_release_is_saved_as_an_odg_and_saved_again() {
    let of_a_style = [
        "line-ends: a held value of the style did not come back",
        r#"style-content: the style's properties no cell reads: ["style:graphic-properties/draw:marker-start-center"]"#,
    ];
    let of_the_styles: Vec<String> =
        [1, 2].iter().flat_map(|id| of_a_style.map(|gone| format!("style sheet {id} Some(\"arrowed\"): {gone}"))).collect();
    for (drawing, gone) in [(LINE_ENDS, &[][..]), (STYLE_TWICE, &of_the_styles), (GROUPS, &[]), (MASTER, &[])] {
        for &(name, bytes) in drawing {
            let trip = Trip::try_of_file(name, bytes).unwrap_or_else(|words| panic!("{name}: {words}"));
            assert_eq!(trip.classes(), Vec::<String>::new(), "{name}: the check after the save: {}", trip.said["checked"]);
            assert_eq!(differences(&trip.before, &trip.after()), gone, "{name}");
            trip.saves_again();
        }
    }
}

/// The ends are those the earlier release showed, here and in a program that knows nothing of DiaCraft's data: the markup says them.
#[test]
fn the_line_ends_are_the_ones_the_earlier_release_showed() {
    for (drawing, shown) in [(LINE_ENDS, vec![FOUR; 4]), (STYLE_TWICE, vec![[4, 2, 0, 2]; 2])] {
        for &(name, bytes) in drawing {
            let trip = Trip::try_of_file(name, bytes).unwrap_or_else(|words| panic!("{name}: {words}"));
            let before = ends(&mut trip.first());
            assert_eq!(before, all(&shown), "{name}: the premise");
            assert_eq!(ends(&mut trip.open()), before, "{name}");
            assert_eq!(numbers(ends_elsewhere(&trip.bytes())), numbers(before), "{name}: elsewhere");
        }
    }
}

/// Only what is read otherwise goes: of a line with a marker at each end, one that is still read as 4 and one that is not, the first keeps its marker with its width, and the second end is DiaCraft's own.
#[test]
fn a_marker_that_is_read_as_the_end_shown_stays_beside_one_that_is_not() {
    for &(name, bytes) in LINE_ENDS {
        let trip = Trip::try_of_file(name, bytes).unwrap_or_else(|words| panic!("{name}: {words}"));
        let content = content_of(&trip.bytes());
        for (shape, kept) in [("rings", 0), ("box", 0), ("even", 2), ("both", 1)] {
            let style = style_of(&content, shape);
            assert_eq!(style.matches(r#"="Even""#).count(), kept, "{name}, {shape}: {style}");
            assert_eq!(style.matches(r#"-width="0.26cm""#).count(), kept, "{name}, {shape}: {style}");
            assert_eq!(style.matches(r#"="DiaCraft_20_end_"#).count(), 2 - kept, "{name}, {shape}: {style}");
        }
        assert!(!content.contains(r#"="Ring""#) && !content.contains(r#"="Open""#), "{name}: {content}");
    }
}

/// The same two markers on two shapes of one style, one that 0.3.0 read and one that this DiaCraft read: only the first goes.
#[test]
fn a_marker_that_this_release_read_stays_beside_the_same_one_of_an_earlier_release() {
    let (mut doc, _) = diacraft_native::read(LINE_ENDS[0].1, &diacraft_native::Limits::default()).unwrap();
    let today = read_back(include_bytes!("odg_saved_by_a_release/line-ends.fodg")).0;
    let box_of_today = Arc::clone(today.pages.get(0).unwrap().shapes.get(1).unwrap());
    *Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(1).unwrap() = box_of_today;
    let bytes = diacraft_native::write(&doc, &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap().bytes;
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.diacraft", &bytes));
    let shown = all(&[FOUR, [20, 5, 3, 4], FOUR, FOUR]);
    assert_eq!(ends(&mut s), shown, "the premise");
    let saved = saved_whole(&mut s, &dir, "both releases");
    let content = content_of(&saved);
    let of_today = style_of(&content, "box");
    for said in
        [r#"draw:marker-start="Ring""#, r#"draw:marker-start-width="0.5cm""#, r#"draw:marker-start-center="true""#, r#"draw:marker-end="Open""#]
    {
        assert!(of_today.contains(said), "{said}: {of_today}");
    }
    assert!(!style_of(&content, "rings").contains(r#"="Ring""#), "{content}");
    assert_eq!(ends(&mut opened(&dir.path("saved.odg"))), shown);
}

/// A drawing that this DiaCraft read keeps every marker through a `.diacraft` file and through a VSDX file.
#[test]
fn a_drawing_of_this_release_keeps_the_markers_of_its_odg() {
    for between in ["between.diacraft", "between.vsdx"] {
        let dir = Dir::new();
        let mut first = opened(&dir.write("a.fodg", include_bytes!("odg_saved_by_a_release/line-ends.fodg")));
        run(&mut first, "file.save_as", json!({ "path": dir.path(between) }));
        let content = content_of(&saved_whole(&mut opened(&dir.path(between)), &dir, between));
        for shape in ["rings", "box"] {
            let style = style_of(&content, shape);
            for said in
                [r#"draw:marker-start="Ring""#, r#"draw:marker-start-center="true""#, r#"draw:marker-end="Open""#, r#"draw:marker-end-width="0.5cm""#]
            {
                assert!(style.contains(said), "{between}, {shape}, {said}: {style}");
            }
        }
    }
}

/// A shape is moved before the first save.
#[test]
fn a_drawing_of_an_earlier_release_is_saved_after_a_shape_was_moved() {
    for (name, bytes) in [LINE_ENDS, STYLE_TWICE, GROUPS, MASTER].concat() {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, bytes));
        let before = ends(&mut s);
        let first = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        run(&mut s, "shape.move", json!({ "page": PAGE, "ids": [first], "dx": 0.5, "dy": 0.25 }));
        saved_whole(&mut s, &dir, name);
        assert_eq!(ends(&mut opened(&dir.path("saved.odg"))), before, "{name}");
    }
}

/// The drawing goes on in the same window after the save: a line that is given another width is written into the `.odg`, and so is one of the version from before the save, which Undo brings back with what
/// the earlier release kept.
#[test]
fn a_drawing_of_an_earlier_release_is_changed_and_undone_after_the_save() {
    for &(name, bytes) in LINE_ENDS {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, bytes));
        run(&mut s, "shape.move", json!({ "page": PAGE, "ids": [1], "dx": 0.5, "dy": 0.25 }));
        saved_whole(&mut s, &dir, name);
        for (what, steps) in [("after the save", 0), ("the version from before it", 3)] {
            for _ in 0..steps {
                run(&mut s, "edit.undo", json!({}));
            }
            for id in [1, 2] {
                run(&mut s, "sheet.set_cell", json!({ "page": PAGE, "id": id, "cell": "LineWeight", "formula": "3 pt" }));
            }
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{name}, {what}: {said}");
            assert_eq!(ends(&mut opened(&dir.path("saved.odg"))), all(&[FOUR; 4]), "{name}, {what}");
        }
    }
}

/// The parts of a file by name. The manifest of a `.diacraft` file names the release that wrote it: the name of this one stands for each.
fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut archive = Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|entry| entry.name.clone()).collect();
    let mut inflated = |at| archive.inflate(at, &mut Work::default()).unwrap();
    let mut parts: BTreeMap<String, Vec<u8>> = names.into_iter().enumerate().map(|(at, name)| (name, inflated(at))).collect();
    if let Some(manifest) = parts.get_mut("manifest.xml") {
        let text = String::from_utf8(manifest.clone()).unwrap();
        *manifest = text.replace("DiaCraft 0.3.0", concat!("DiaCraft ", env!("CARGO_PKG_VERSION"))).into_bytes();
    }
    parts
}

/// **To open a file is no edit**: there is nothing to save, and a save leaves the bytes of each part of the file. Of a file that this release wrote it leaves the whole file.
#[test]
fn a_file_of_an_earlier_release_that_is_opened_and_saved_keeps_its_bytes() {
    for (name, bytes) in [LINE_ENDS, STYLE_TWICE, GROUPS, MASTER].concat() {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, bytes));
        assert_eq!(status(&mut s)["dirty"], json!(false), "{name}");
        run(&mut s, "file.save", json!({}));
        let saved = dir.read(name);
        assert!(name != "a.vsdx" || saved == bytes, "{name}: a save with no change leaves the file as it is");
        assert!(parts(&saved) == parts(bytes), "{name}: a save with no change leaves each part as it is");
        let mut again = opened(&dir.path(name));
        assert_eq!(status(&mut again)["dirty"], json!(false), "{name}");
        run(&mut again, "file.save", json!({}));
        assert!(dir.read(name) == saved, "{name}: the save after it leaves the file as it is");
    }
}

/// An edit is written into the file itself, which holds the drawing as it is shown.
#[test]
fn a_file_of_an_earlier_release_is_saved_into_itself_after_an_edit() {
    for &(name, bytes) in LINE_ENDS {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, bytes));
        run(&mut s, "shape.move", json!({ "page": PAGE, "ids": [1], "dx": 0.5, "dy": 0.25 }));
        let said = run(&mut s, "file.save", json!({}));
        assert!(name != "a.vsdx" || said["checked"]["classes"] == json!([]), "{name}: {said}");
        let mut again = opened(&dir.path(name));
        assert_eq!(ends(&mut again), all(&[FOUR; 4]), "{name}");
        saved_whole(&mut again, &dir, name);
    }
}

/// A master holds the marker as a shape does. A copy of the master's own shape on the page is a shape with the marker.
#[test]
fn the_shape_of_a_master_of_an_earlier_release_is_saved_when_it_is_copied_to_the_page() {
    for &(name, bytes) in MASTER {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, bytes));
        run(&mut s, "master.edit", json!({ "master": "Ringed line" }));
        let (page, shape) = {
            let page = s.document().unwrap().pages.get(0).unwrap();
            (page.id, page.shapes.get(0).unwrap().id)
        };
        run(&mut s, "edit.copy", json!({ "page": page, "ids": [shape] }));
        run(&mut s, "master.close", json!({ "update": false }));
        run(&mut s, "edit.paste", json!({ "page": PAGE }));
        assert_eq!(ends(&mut s), all(&[FOUR; 2]), "{name}: the premise");
        let saved = saved_whole(&mut s, &dir, name);
        assert_eq!(ends_elsewhere(&saved), all(&[FOUR; 2]), "{name}: elsewhere");
    }
}

/// Each group keeps its points, those with a direction and the file's own, which has none.
#[test]
fn the_points_of_groups_in_groups_keep_their_places_and_directions() {
    for &(name, bytes) in GROUPS {
        let trip = Trip::try_of_file(name, bytes).unwrap_or_else(|words| panic!("{name}: {words}"));
        let before = points(&trip.before);
        assert_eq!(before.iter().map(|(id, points)| (*id, points.len())).collect::<Vec<_>>(), [(1, 4), (2, 5), (3, 4)], "{name}: the premise");
        for ((id, points), (_, again)) in before.iter().zip(points(&trip.after())) {
            assert_eq!(points.len(), again.len(), "{name}, group {id}");
            for (point, again) in points.iter().flatten().zip(again.iter().flatten()) {
                let same = match (point, again) {
                    (Some(point), Some(again)) => (point - again).abs() < 1.0e-6,
                    (point, again) => point.unwrap_or(0.0).abs() < 1.0e-6 && again.unwrap_or(0.0).abs() < 1.0e-6,
                };
                assert!(same, "{name}, group {id}: {point:?} and {again:?}");
            }
        }
    }
}

/// The same with no earlier release: a lock on the group inside is data of its own, and that group has no name and stands in one that keeps the file's data.
#[test]
fn a_lock_on_a_group_inside_a_group_with_a_glue_point_is_saved() {
    for id in [1, 2, 3] {
        let dir = Dir::new();
        let mut first = opened(&dir.write("a.fodg", include_bytes!("odg_saved_by_a_release/groups.fodg")));
        run(&mut first, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
        let mut s = opened(&dir.path("between.diacraft"));
        run(&mut s, "sheet.set_cell", json!({ "page": PAGE, "id": id, "cell": "LockDelete", "formula": "1" }));
        saved_whole(&mut s, &dir, &format!("a lock on group {id}"));
    }
}

/// A group is named for its data and for no other reason: groups in groups that hold none are written with no name, in a save of the whole model and in the one after it.
#[test]
fn groups_in_groups_with_no_data_are_written_with_no_name() {
    let source = include_str!("odg_saved_by_a_release/groups.fodg");
    let glue = r#"<draw:glue-point draw:id="4" svg:x="-4.99cm" svg:y="-3cm"/>"#;
    assert!(source.contains(glue), "the premise");
    for (what, drawing) in [("a glue point in the middle", source.to_owned()), ("no glue point", source.replace(glue, ""))] {
        let dir = Dir::new();
        let mut first = opened(&dir.write("a.fodg", drawing.as_bytes()));
        run(&mut first, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
        let mut s = opened(&dir.path("between.diacraft"));
        let saved = saved_whole(&mut s, &dir, what);
        let content = content_of(&saved);
        let groups: Vec<&str> = content
            .match_indices("<draw:g")
            .map(|(at, _)| &content[at..at + content[at..].find('>').unwrap()])
            .filter(|tag| !tag.contains("glue"))
            .collect();
        assert_eq!(groups.len(), 3, "{what}: {content}");
        assert!(groups.iter().all(|group| !group.contains("draw:name")), "{what}: {groups:?}");
        let mut again = opened(&dir.path("saved.odg"));
        run(&mut again, "file.save", json!({}));
        assert!(dir.read("saved.odg") == saved, "{what}: a save with no change leaves the file as it is");
    }
}

/// A line end that a style sheet is given in DiaCraft is a marker of DiaCraft's own, and the file defines it: a program that knows nothing of DiaCraft's data draws it on each shape of the style.
#[test]
fn a_line_end_given_to_a_style_sheet_is_defined_in_the_file() {
    let dir = Dir::new();
    let mut first = opened(&dir.write("a.fodg", include_bytes!("odg_saved_by_a_release/style-twice.fodg")));
    let style = first.document().unwrap().styles.iter().find(|style| style.name.as_deref() == Some("arrowed")).unwrap().id;
    run(&mut first, "sheet.set_cell", json!({ "style": style, "cell": "EndArrow", "formula": "13" }));
    run(&mut first, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
    let mut s = opened(&dir.path("between.diacraft"));
    let shown = numbers(ends(&mut s));
    assert!(shown.iter().all(|[_, end]| *end == json!(13)), "the premise: {shown:?}");
    run(&mut s, "file.save_as", json!({ "path": dir.path("saved.odg") }));
    assert_eq!(numbers(ends(&mut opened(&dir.path("saved.odg")))), shown);
    assert_eq!(numbers(ends_elsewhere(&dir.read("saved.odg"))), shown, "elsewhere");
}

/// The saved file as one flat document, which the format's own writer makes of the package, shows the same. A flat document has no place for DiaCraft's data, so it is the file as another program has it.
#[test]
fn the_saved_file_written_flat_shows_the_same() {
    for (name, bytes) in [LINE_ENDS, STYLE_TWICE, GROUPS].concat() {
        let trip = Trip::try_of_file(name, bytes).unwrap_or_else(|words| panic!("{name}: {words}"));
        let saved = without_ours(&trip.bytes());
        let (doc, report) = read_back(&saved);
        let original = OriginalPackage { bytes: &saved, index: &report.index };
        let flat = write_with(&doc, Some(&original), &WriteOptions { form: Some(Form::Flat), ..WriteOptions::default() })
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(Form::of(&flat.bytes), Form::Flat, "{name}");
        let (again, _) = diacraft_odg::read(&flat.bytes, &Limits::default()).unwrap();
        assert_eq!(check::explain_odg(&doc, &again), Vec::<String>::new(), "{name}");
        let dir = Dir::new();
        assert_eq!(numbers(ends(&mut opened(&dir.write("a.fodg", &flat.bytes)))), numbers(ends(&mut trip.first())), "{name}");
    }
}

/// The definition of a marker that no shape names any more stays in the file: it is the drawing's, and another program can offer it.
#[test]
fn the_markers_of_the_file_stay_defined() {
    for &(name, bytes) in LINE_ENDS {
        let trip = Trip::try_of_file(name, bytes).unwrap_or_else(|words| panic!("{name}: {words}"));
        let styles = part_of(&trip.bytes(), "styles.xml");
        for marker in ["Ring", "Open", "Even"] {
            assert!(styles.contains(&format!(r#"<draw:marker draw:name="{marker}""#)), "{name}, {marker}: {styles}");
        }
    }
}
