//! A shape of an `.odg` that is resized is saved with the outline that it shows, as another program draws it from the file: a shape that a save
//! of the same session wrote, one of a file that was opened, a member of a group and a shape of a flat drawing. The frame stretches an outline, and a part of one that is no share of the size along its
//! side, as the round end of a Start/End, is written again. So are the corners that are given another rounding, and the outline of a shape that had no height. DiaCraft's data keeps the formulas beside the
//! path.

use diacraft_doc::{Document, Owner, Resolver, SectionKey, Shape, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_resized_masters::differences;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

/// The view box that a path of DiaCraft's is written in.
const VIEW: f64 = 21_600.0;

/// A page of `shapes` opened from the file `a.odg` of `dir`.
fn opened(dir: &Dir, shapes: &str) -> Session {
    open_bytes_in(dir, "a.odg", &Drawing::new().page(shapes).bytes())
}

/// The shape numbered `id` of the first page, at the top level or in a group of it.
fn shape(doc: &Document, id: u32) -> &Shape {
    let page = doc.pages.get(0).unwrap();
    let members = page.shapes.iter().flat_map(|s| s.children.iter());
    page.shapes.iter().chain(members).find(|s| s.id == id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// The number that the answer of a command gives for the shape it made.
fn made(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A shape of the stencil master `master` dropped on the first page.
fn dropped(s: &mut Session, master: &str, at: (f64, f64)) -> u32 {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    made(&run(s, "shape.drop", json!({ "master": master, "page": page, "x": at.0, "y": at.1 })))
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
}

fn save(s: &mut Session) {
    run(s, "file.save", json!({}));
}

/// The text of a drawing's content, from the file called `name`: the flat document itself, or the part of a package.
fn content(dir: &Dir, name: &str) -> String {
    let bytes = dir.read(name);
    if name.ends_with(".fodg") { String::from_utf8(bytes).unwrap() } else { content_of(&bytes) }
}

/// The texts of `draw:enhanced-path` in the file called `name`, in document order.
fn paths(dir: &Dir, name: &str) -> Vec<String> {
    let content = content(dir, name);
    content.split("draw:enhanced-path=\"").skip(1).map(|rest| rest.split_once('"').unwrap().0.to_owned()).collect()
}

/// The numbers of the first path in the file called `name`, in the view box.
fn numbers(dir: &Dir, name: &str) -> Vec<f64> {
    let paths = paths(dir, name);
    paths.first().unwrap_or_else(|| panic!("no path")).split_ascii_whitespace().filter_map(|token| token.parse().ok()).collect()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

/// Whether two paths have the same commands and draw to the same places.
fn is_one_path(a: &str, b: &str) -> bool {
    let is_one = |a: &str, b: &str| a == b || a.parse::<f64>().ok().zip(b.parse().ok()).is_some_and(|(a, b)| near(a, b));
    a.split(' ').count() == b.split(' ').count() && a.split(' ').zip(b.split(' ')).all(|(a, b)| is_one(a, b))
}

/// The formula of the cell `cell` in the row `row` (from 1) of the first `Geometry` section that the shape draws: its own, or its master's where the outline is the master's.
fn formula(doc: &Document, id: u32, row: usize, cell: &str) -> Option<String> {
    let at = doc.find_shape(Owner::Page(doc.pages.get(0)?.id), id)?;
    let rows = Resolver::new(doc).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Geometry", Some(0)))?;
    let (_, found) = rows.get(row - 1)?.cells.iter().find(|(name, _)| name.as_str() == cell)?;
    found.formula.cell?.formula.text().map(str::to_owned)
}

/// The drawing read again from the file called `name`.
fn again(dir: &Dir, name: &str) -> Session {
    let copy = if name.ends_with(".fodg") { "again.fodg" } else { "again.odg" };
    open_bytes_in(dir, copy, &dir.read(name))
}

/// **Every save of a session writes the outline of the size it saves**: the straight side of a Start/End shape begins half its height from its left side, whatever its width is.
#[test]
fn each_save_of_a_session_writes_the_round_ends_of_the_size_it_saves() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "terminator", (4.0, 4.0));
    save(&mut s);
    for (width, height) in [("5 cm", "1 cm"), ("4 cm", "1 cm"), ("8 cm", "2 cm"), ("6 cm", "3 cm")] {
        set(&mut s, id, "Width", width);
        set(&mut s, id, "Height", height);
        save(&mut s);
        let length = |text: &str| text.trim_end_matches(" cm").parse::<f64>().unwrap();
        let begin = length(height) * 0.5 / length(width) * VIEW;
        assert!(near(numbers(&dir, "a.odg")[0], begin), "{width} by {height} begins at {begin}: {:?}", paths(&dir, "a.odg"));
    }
}

/// A shape of a file that was opened: resized and saved, the file has the ends that the shape shows, and a reading of it has the formulas that the shape had.
#[test]
fn a_resized_shape_of_an_opened_file_is_saved_with_its_ends_and_its_formulas() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "terminator", (4.0, 4.0));
    save(&mut s);
    let mut s = again(&dir, "a.odg");
    let had: Vec<Option<String>> = (1..=4).flat_map(|row| ["X", "Y"].map(|cell| formula(s.document().unwrap(), id, row, cell))).collect();
    assert!(had.iter().flatten().any(|formula| formula.contains("Height")), "the ends are worked out from the height: {had:?}");
    set(&mut s, id, "Width", "5 cm");
    save(&mut s);
    assert!(near(numbers(&dir, "again.odg")[0], 2160.0), "{:?}", paths(&dir, "again.odg"));
    dir.write("b.odg", &dir.read("again.odg"));
    let read = again(&dir, "b.odg");
    let has: Vec<Option<String>> = (1..=4).flat_map(|row| ["X", "Y"].map(|cell| formula(read.document().unwrap(), id, row, cell))).collect();
    assert_eq!(has, had, "the formulas of the outline");
}

/// A shape saved and resized in one session has its formulas in the file too, and not the numbers they came to.
#[test]
fn a_shape_resized_in_the_session_that_made_it_keeps_the_formulas_of_its_outline() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "terminator", (4.0, 4.0));
    save(&mut s);
    let unresized = again(&dir, "a.odg");
    let all = |doc: &Document| -> Vec<Option<String>> { (1..=4).flat_map(|row| ["X", "Y"].map(|cell| formula(doc, id, row, cell))).collect() };
    let had = all(unresized.document().unwrap());
    set(&mut s, id, "Width", "5 cm");
    save(&mut s);
    assert!(near(numbers(&dir, "a.odg")[0], 2160.0), "{:?}", paths(&dir, "a.odg"));
    assert_eq!(all(again(&dir, "a.odg").document().unwrap()), had, "the formulas of the outline");
}

/// Undo of a resize that was saved, and a save: the file has the outline of the size that came back.
#[test]
fn a_resize_that_is_undone_after_its_save_is_saved_with_the_ends_it_had() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "terminator", (4.0, 4.0));
    save(&mut s);
    let first = paths(&dir, "a.odg");
    set(&mut s, id, "Width", "5 cm");
    save(&mut s);
    assert!(near(numbers(&dir, "a.odg")[0], 2160.0), "{:?}", paths(&dir, "a.odg"));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(paths(&dir, "a.odg"), first);
    let content = content(&dir, "a.odg");
    assert!(content.contains(r#"svg:width="2.5cm""#), "{content}");
}

/// A shape that is resized and flipped before one save has both in the file: the ends of its size, and the mirror.
#[test]
fn a_shape_resized_and_flipped_before_one_save_has_both_in_the_file() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "data", (4.0, 4.0));
    save(&mut s);
    let slant = |dir: &Dir| numbers(dir, "a.odg").into_iter().find(|n| *n > 0.01 && *n < VIEW - 0.01).unwrap();
    let was = slant(&dir);
    // Twice the width that the master has.
    set(&mut s, id, "Width", "5 cm");
    run(&mut s, "shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
    save(&mut s);
    // The slant is a quarter of the height, so it is half the share of the width that it was; a corner beside the right side is that far from it.
    let share = |n: f64| n.min(VIEW - n);
    assert!((share(slant(&dir)) - share(was) / 2.0).abs() < 0.01, "{was}: {:?}", paths(&dir, "a.odg"));
    let content = content(&dir, "a.odg");
    assert!(content.contains(r#"draw:mirror-horizontal="true""#), "{content}");
}

/// The members of a group that is resized are written with the outlines of their new sizes.
#[test]
fn the_members_of_a_resized_group_are_saved_with_the_ends_they_show() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let ids = [dropped(&mut s, "terminator", (3.0, 4.0)), dropped(&mut s, "terminator", (5.0, 6.0))];
    let group = made(&run(&mut s, "shape.group", json!({ "ids": ids, "page": page })));
    save(&mut s);
    let number =
        |s: &Session, id: u32, cell: &str| shape(s.document().unwrap(), id).sheet.cell(cell).unwrap().value.as_ref().unwrap().number().unwrap();
    let width = number(&s, group, "Width");
    set(&mut s, group, "Width", &format!("{} in", width * 2.0));
    save(&mut s);
    let begin = number(&s, ids[0], "Height") * 0.5 / number(&s, ids[0], "Width") * VIEW;
    assert!(begin < 4000.0, "the members are wider than they were: {begin}");
    let ends = paths(&dir, "a.odg");
    let begins: Vec<f64> = ends.iter().filter_map(|path| path.split_ascii_whitespace().nth(1)?.parse().ok()).collect();
    assert!(begins.len() == 2 && begins.iter().all(|at| near(*at, begin)), "each begins at {begin}: {ends:?}");
}

/// A flat drawing, whose content is its own document: a shape of the file and one that the session drew.
#[test]
fn a_resized_shape_of_a_flat_drawing_is_saved_with_the_outline_it_shows() {
    let dir = Dir::new();
    let of_file = Drawing::new().page(&rect("A", (1.0, 1.0, 4.0, 2.0), "a")).flat_bytes();
    for (is_drawn, bytes) in [(false, of_file), (true, Drawing::new().page("").flat_bytes())] {
        let mut s = open_bytes_in(&dir, "a.fodg", &bytes);
        let id = if is_drawn {
            made(&run(&mut s, "shape.draw", json!({ "page": 0, "tool": "rectangle", "points": [[2, 2], [4, 3]] })))
        } else {
            id_of(s.document().unwrap(), 0, "A")
        };
        set(&mut s, id, "Width", "4 cm");
        set(&mut s, id, "Height", "2 cm");
        let row =
            shape(s.document().unwrap(), id).sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap().rows.get(1).unwrap().row_type.clone();
        // A corner half the height from the right side, as a length or as a share of the width.
        let corner = if row.as_deref() == Some("LineTo") { "Width-Height*0.5" } else { "1-Height*0.5/Width" };
        set(&mut s, id, "Geometry1.X2", corner);
        save(&mut s);
        assert!(numbers(&dir, "a.fodg").iter().any(|n| near(*n, 0.75 * VIEW)), "{:?}", paths(&dir, "a.fodg"));
        set(&mut s, id, "Width", "8 cm");
        save(&mut s);
        let now = numbers(&dir, "a.fodg");
        assert!(now.iter().any(|n| near(*n, 0.875 * VIEW)) && !now.iter().any(|n| near(*n, 0.75 * VIEW)), "drawn {is_drawn}: {now:?}");
        assert_eq!(formula(again(&dir, "a.fodg").document().unwrap(), id, 2, "X").as_deref(), Some(corner), "drawn {is_drawn}");
    }
}

/// A formula put in the outline of a shape after the save that wrote the shape is in the next file, and a resize after it writes the corner again.
#[test]
fn a_formula_put_in_an_outline_after_the_save_that_wrote_the_shape_is_kept() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "legacy.rectangle", (4.0, 4.0));
    set(&mut s, id, "Width", "4 cm");
    set(&mut s, id, "Height", "2 cm");
    save(&mut s);
    set(&mut s, id, "Geometry1.X2", "Width-Height*0.5");
    save(&mut s);
    let kept = |dir: &Dir| formula(again(dir, "a.odg").document().unwrap(), id, 2, "X");
    assert_eq!(kept(&dir).as_deref(), Some("Width-Height*0.5"));
    assert!(numbers(&dir, "a.odg").iter().any(|n| near(*n, 0.75 * VIEW)), "{:?}", paths(&dir, "a.odg"));
    set(&mut s, id, "Width", "8 cm");
    save(&mut s);
    assert!(numbers(&dir, "a.odg").iter().any(|n| near(*n, 0.875 * VIEW)), "{:?}", paths(&dir, "a.odg"));
    assert_eq!(kept(&dir).as_deref(), Some("Width-Height*0.5"));
}

/// **What the element is, the file says**: a rectangle element that a flip makes a custom shape is one for the saves after it, though the session read it as a rectangle.
#[test]
fn a_rectangle_element_that_a_flip_made_a_custom_shape_is_saved_as_one() {
    let dir = Dir::new();
    let mut s = opened(&dir, r#"<draw:rect draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#);
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
    save(&mut s);
    assert_eq!(paths(&dir, "a.odg").len(), 1, "the rectangle is a custom shape: {}", content(&dir, "a.odg"));
    let corner = "1-Height*0.5/Width";
    set(&mut s, id, "Geometry1.X2", corner);
    save(&mut s);
    let kept = |dir: &Dir| formula(again(dir, "a.odg").document().unwrap(), id, 2, "X");
    assert_eq!(kept(&dir).as_deref(), Some(corner));
    set(&mut s, id, "Width", "8 cm");
    save(&mut s);
    assert!(numbers(&dir, "a.odg").iter().any(|n| near(*n, 0.875 * VIEW)), "{:?}", paths(&dir, "a.odg"));
    assert_eq!(kept(&dir).as_deref(), Some(corner));
}

/// The rounded corners of a rectangle keep their radius: 2 mm are a twentieth of 4 cm and a fortieth of 8 cm. An edit of the outline keeps them too.
#[test]
fn a_resized_rectangle_with_rounded_corners_is_saved_with_the_radius_it_has() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "legacy.rectangle", (4.0, 4.0));
    for (cell, formula) in [("Width", "4 cm"), ("Height", "2 cm"), ("Rounding", "2 mm")] {
        set(&mut s, id, cell, formula);
    }
    save(&mut s);
    // The bottom side begins where the first corner ends.
    let begins = |dir: &Dir, share: f64| near(numbers(dir, "a.odg")[0], share * VIEW);
    assert!(begins(&dir, 0.05), "{:?}", paths(&dir, "a.odg"));
    set(&mut s, id, "Width", "8 cm");
    save(&mut s);
    assert!(begins(&dir, 0.025), "{:?}", paths(&dir, "a.odg"));
    set(&mut s, id, "Geometry1.X2", "Width*0.7");
    save(&mut s);
    let is_sharp = numbers(&dir, "a.odg").iter().any(|n| near(*n, 0.7 * VIEW));
    assert!(begins(&dir, 0.025) && !is_sharp, "the corner at seven tenths is rounded: {:?}", paths(&dir, "a.odg"));
    let read = again(&dir, "a.odg");
    assert_eq!(formula(read.document().unwrap(), id, 2, "X").as_deref(), Some("Width*0.7"));
    let radius = shape(read.document().unwrap(), id).sheet.cell("Rounding").unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((radius - 0.2 / 2.54).abs() < 1.0e-6, "{radius}");
}

/// A shape that is only moved keeps its outline byte for byte, in the session that made it and after.
#[test]
fn a_moved_shape_keeps_its_path_in_the_file() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "terminator", (4.0, 4.0));
    save(&mut s);
    let first = paths(&dir, "a.odg");
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": 0.0 }));
    save(&mut s);
    assert_eq!(paths(&dir, "a.odg"), first);
}

/// **A shape with no height is saved in every size it is given**: a gate and the doors of a plan are lines of no height. After each edit the file has the path that the first save of such a shape writes, the
/// outline that a door draws as soon as it has a height, and it reads back as the session has it. The gate has posts and a bar of sizes of their own: it draws them with no height too, and each width is
/// another path.
#[test]
fn a_door_with_no_height_is_saved_wider_and_higher_as_its_first_save_writes_it() {
    let edits = [("Width", "7 cm"), ("Height", "1 cm"), ("Width", "5 cm"), ("Height", "0 cm")];
    for door in ["gate", "insulated-door", "swing-door-1", "swing-door-2"] {
        let dir = Dir::new();
        let drawn = |s: &mut Session| {
            run(s, "stencil.open", json!({ "id": "warehouse-shipping" }));
            dropped(s, &format!("warehouse-shipping.{door}"), (4.0, 4.0))
        };
        let mut s = opened(&dir, "");
        let id = drawn(&mut s);
        save(&mut s);
        let first = paths(&dir, "a.odg").remove(0);
        let mut s = again(&dir, "a.odg");
        for (at, (cell, size)) in edits.iter().enumerate() {
            set(&mut s, id, cell, size);
            save(&mut s);
            let here = paths(&dir, "again.odg").remove(0);
            let anew = Dir::new();
            let mut fresh = opened(&anew, "");
            let of_fresh = drawn(&mut fresh);
            edits.iter().take(at + 1).for_each(|(cell, size)| set(&mut fresh, of_fresh, cell, size));
            save(&mut fresh);
            let what = format!("{door}, {cell} {size}");
            assert!(is_one_path(&here, &paths(&anew, "a.odg").remove(0)), "{what}: {here}");
            let has_no_outline = door != "gate" && (at == 0 || at == 3);
            assert_eq!(is_one_path(&here, &first), has_no_outline, "{what} draws its own outline only where it has a height: {here}");
            let read = open_bytes_in(&dir, "read.odg", &dir.read("again.odg"));
            let faults = differences(s.document().unwrap(), read.document().unwrap(), |id| format!("{what}, shape {id}"));
            assert!(faults.is_empty(), "{}", faults.join("\n"));
        }
    }
}

/// **Corners that are rounded after the first save are round in the file, and sharp again when the rounding is taken off**, in the session that made the shape and in one that opened the file: 2 mm are a
/// twentieth of 4 cm. The rows of the outline and the rounding read back as they are.
#[test]
fn corners_that_are_rounded_after_the_first_save_are_arcs_in_the_file_until_they_are_sharp_again() {
    for is_opened in [false, true] {
        let dir = Dir::new();
        let mut s = opened(&dir, "");
        let id = dropped(&mut s, "legacy.rectangle", (4.0, 4.0));
        set(&mut s, id, "Width", "4 cm");
        set(&mut s, id, "Height", "2 cm");
        save(&mut s);
        let sharp = paths(&dir, "a.odg").remove(0);
        let name = if is_opened { "again.odg" } else { "a.odg" };
        let mut s = if is_opened { again(&dir, "a.odg") } else { s };
        let read_back = |s: &Session| {
            let read = open_bytes_in(&dir, "read.odg", &dir.read(name));
            assert_eq!(differences(s.document().unwrap(), read.document().unwrap(), |id| format!("shape {id}")), Vec::<String>::new());
            let rounding = shape(read.document().unwrap(), id).sheet.cell("Rounding").and_then(|c| c.value.as_ref()?.number());
            (rounding.unwrap_or(0.0), formula(read.document().unwrap(), id, 2, "X"))
        };
        let (_, corner) = read_back(&s);
        set(&mut s, id, "Rounding", "2 mm");
        save(&mut s);
        let round = paths(&dir, name).remove(0);
        assert_eq!(round.matches(" A ").count(), 4, "an arc at each corner: {round}");
        assert!(near(numbers(&dir, name)[0], 0.05 * VIEW), "the first side begins where the corner ends: {round}");
        let (rounding, formula) = read_back(&s);
        assert!((rounding - 0.2 / 2.54).abs() < 1.0e-6 && formula == corner, "{rounding}, {formula:?}");
        set(&mut s, id, "Rounding", "0 mm");
        save(&mut s);
        assert!(is_one_path(&paths(&dir, name).remove(0), &sharp), "{:?}", paths(&dir, name));
        assert_eq!(read_back(&s), (0.0, corner));
    }
}

/// A shape with no corner draws the same with any rounding: its path stays, and the file keeps the rounding.
#[test]
fn a_rounding_of_a_circle_writes_no_new_path() {
    let dir = Dir::new();
    let mut s = opened(&dir, "");
    let id = dropped(&mut s, "circle", (4.0, 4.0));
    save(&mut s);
    let first = paths(&dir, "a.odg");
    assert_eq!(first.len(), 1, "the circle is a path of the file");
    let mut s = again(&dir, "a.odg");
    set(&mut s, id, "Rounding", "2 mm");
    save(&mut s);
    assert_eq!(paths(&dir, "again.odg"), first);
    let read = open_bytes_in(&dir, "read.odg", &dir.read("again.odg"));
    let rounding = shape(read.document().unwrap(), id).sheet.cell("Rounding").unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((rounding - 0.2 / 2.54).abs() < 1.0e-6, "{rounding}");
}
