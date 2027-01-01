//! The icon of a master through `Session::execute`: `master.update_icon` draws it from the shapes, `master.icon` stores a picture made by hand, `master.icon_pixels` reads either as
//! pixels, and an Update and a save know which of the two an icon is.
//!
//! Each test names the wrong result it catches.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, box_cells, drawing_with, ids, open, stencil_bytes};
use crate::{blank_session, check_session, run, snapshot};

// ------------------------------------------------------------------------------------------------------------------------------- fixtures

/// A solid fill of `colour` with no line.
fn fill(colour: &str) -> String {
    format!(r##"<Cell N="FillForegnd" V="{colour}"/><Cell N="FillPattern" V="1"/><Cell N="LinePattern" V="0"/>"##)
}

/// A master `name` (`ID` `id`) of one solid box `w` by `h` inches in `colour`, its row with `attrs` beside its two GUIDs and the icon text `icon`.
fn boxed(id: u32, name: &str, (w, h): (f64, f64), colour: &str, attrs: &str, icon: Option<&str>) -> MasterSpec {
    let spec = MasterSpec::new(id, name)
        .attrs(&format!("{}{attrs}", ids(100 + id, 200 + id)))
        .shapes(&shape(5, &format!("{}{}", box_cells(w, h), fill(colour))));
    match icon {
        Some(text) => spec.icon(text),
        None => spec,
    }
}

/// A drawing with the masters Red (ID 1), a red square, and Wide (ID 2), twice as wide as high, neither with an icon.
fn drawing(dir: &Dir) -> Session {
    drawing_with(dir, vec![boxed(1, "Red", (1.0, 1.0), "#FF0000", "", None), boxed(2, "Wide", (2.0, 1.0), "#FF0000", "", None)])
}

/// A clear picture of 32 rows of 32 colors.
fn clear_rows() -> Vec<Vec<Value>> {
    vec![vec![Value::Null; 32]; 32]
}

/// A picture with a few colors set, which no drawing of a shape would give.
fn marked_rows() -> Value {
    let mut rows = clear_rows();
    rows[4][3] = json!("#0000FF");
    rows[4][4] = json!("#00FF0080");
    rows[0][0] = json!("#ABCDEF");
    rows[31][31] = json!("#123456");
    json!(rows)
}

/// The pixels `master.icon_pixels` answers for `params`, as rows of strings.
fn pixels(s: &mut Session, params: Value) -> Value {
    run(s, "master.icon_pixels", params)["pixels"].clone()
}

/// The icon text the master `id` of the active document holds, and its `IconUpdate` attribute.
fn held(s: &Session, id: u32) -> (Option<String>, Option<String>) {
    let master = s.document().unwrap().master(id).unwrap();
    (master.icon.as_deref().map(str::to_owned), master.raw.get("IconUpdate").map(str::to_owned))
}

fn unique_id(s: &Session, id: u32) -> Option<String> {
    s.document().unwrap().master(id).unwrap().unique_id.as_deref().map(str::to_owned)
}

/// The words of a command that must be refused, with the session as it was.
fn refused(s: &mut Session, id: &str, params: Value) -> String {
    let before = snapshot(s);
    let words = s.execute(id, &params).err().unwrap_or_else(|| panic!("{id} {params}: not refused")).to_string();
    assert_eq!(snapshot(s), before, "{id} {params}: a refusal changes nothing");
    words
}

fn channels(colour: &Value) -> [u8; 3] {
    let text = colour.as_str().unwrap_or_else(|| panic!("a color, not {colour}"));
    let part = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).unwrap();
    [part(1), part(3), part(5)]
}

fn is_near(colour: &Value, wanted: [u8; 3]) -> bool {
    channels(colour).iter().zip(wanted).all(|(got, want)| got.abs_diff(want) <= 2)
}

/// The box of the pixels that are not clear, as `(wide, high)`.
fn ink(rows: &Value) -> (usize, usize) {
    let marks: Vec<(usize, usize)> = (0..32).flat_map(|y| (0..32).map(move |x| (x, y))).filter(|(x, y)| !rows[*y][*x].is_null()).collect();
    let span =
        |of: &dyn Fn(&(usize, usize)) -> usize| marks.iter().map(of).max().map_or(0, |high| high - marks.iter().map(of).min().unwrap_or(high) + 1);
    (span(&|at| at.0), span(&|at| at.1))
}

// ------------------------------------------------------------------------------------------------------------------------------- set by hand

/// `master.icon` stores an `.ico` of one 32 by 32 picture that reads back color for color, writes `IconUpdate` 0 and gives the master a new `UniqueID`, in one step. Catches a picture read back
/// upside down or with its channels swapped, a half-transparent color made solid, an icon that the next Update draws over, and a master that a next drop takes for the old one.
#[test]
fn an_icon_set_by_hand_reads_back_color_for_color_and_is_marked_by_hand() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    let (old, steps) = (unique_id(&s, 1), snapshot(&s).undo_steps);
    let answer = run(&mut s, "master.icon", json!({"master": "Red", "pixels": marked_rows()}));
    assert_eq!((answer["master"].as_u64(), answer["changed"].as_bool()), (Some(1), Some(true)), "{answer}");
    assert_eq!(answer["icon"], json!({"format": "ico", "bytes": 4286}));
    let read = pixels(&mut s, json!({"master": "Red"}));
    assert_eq!(read, marked_rows());
    let (icon, update) = held(&s, 1);
    let bytes = STANDARD.decode(icon.unwrap()).unwrap();
    assert_eq!((bytes.len(), &bytes[..8]), (4286, [0, 0, 1, 0, 1, 0, 32, 32].as_slice()));
    assert_eq!(update.as_deref(), Some("0"));
    assert_ne!(unique_id(&s, 1), old, "another version of the master");
    let now = snapshot(&s);
    assert_eq!((now.undo_steps, now.next_undo.as_deref()), (steps + 1, Some("Edit Icon")));
    check_session(&s).unwrap();
}

/// The bytes of a picture of one color, by the layout of the format: the header, the directory, a bitmap header that gives twice the height, the pixels as blue, green, red and alpha from the
/// bottom row, and a mask whose set bits are the clear pixels. Catches a picture written top down, swapped channels and a mask that is not the clear pixels'.
#[test]
fn the_bytes_of_an_icon_are_one_picture_with_its_mask() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    let mut rows = vec![vec![json!("#102030"); 32]; 32];
    rows[0] = vec![Value::Null; 32];
    run(&mut s, "master.icon", json!({"master": "Red", "pixels": rows}));
    let bytes = STANDARD.decode(held(&s, 1).0.unwrap()).unwrap();
    assert_eq!(&bytes[..22], [0, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0, 0xA8, 0x10, 0, 0, 22, 0, 0, 0].as_slice());
    assert_eq!(&bytes[22..34], [40, 0, 0, 0, 32, 0, 0, 0, 64, 0, 0, 0].as_slice(), "twice the height");
    let pixels = &bytes[62..62 + 4096];
    assert_eq!(&pixels[..4], [0x30, 0x20, 0x10, 0xFF].as_slice(), "the first row written is the bottom one, blue first");
    assert_eq!(&pixels[31 * 128..31 * 128 + 4], [0, 0, 0, 0].as_slice(), "the top row is the last one written, clear");
    let mask = &bytes[62 + 4096..];
    assert_eq!((mask.len(), &mask[..4], &mask[124..]), (128, [0, 0, 0, 0].as_slice(), [0xFF, 0xFF, 0xFF, 0xFF].as_slice()));
}

/// A second call with the same picture changes nothing and records nothing. Catches an empty step and a new `UniqueID` for no change.
#[test]
fn storing_the_same_picture_is_no_step() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    run(&mut s, "master.icon", json!({"master": "Red", "pixels": marked_rows()}));
    let before = snapshot(&s);
    let answer = run(&mut s, "master.icon", json!({"master": "Red", "pixels": marked_rows()}));
    assert_eq!(answer["changed"].as_bool(), Some(false));
    let after = snapshot(&s);
    assert_eq!((after.document, after.undo_steps), (before.document, before.undo_steps));
}

/// A picture that is not 32 rows of 32 colors is refused, with the row and column of a color that cannot be read, and nothing changes. Catches a picture cut to size, a color taken for black,
/// and a half-written icon.
#[test]
fn a_picture_that_is_not_32_rows_of_32_colors_is_refused_and_changes_nothing() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    let mut long = clear_rows();
    long[2].push(Value::Null);
    let mut word = clear_rows();
    word[0][4] = json!("red");
    let mut number = clear_rows();
    number[31][31] = json!(255);
    let mut nested = clear_rows();
    nested[1][0] = json!([1, 2]);
    let cases = [
        (json!(clear_rows()[..31]), ""),
        (json!(long), ""),
        (json!("#000000"), ""),
        (json!(word), "row 1, column 5"),
        (json!(number), "row 32, column 32"),
        (json!(nested), "row 2, column 1"),
    ];
    for (rows, place) in cases {
        let words = refused(&mut s, "master.icon", json!({"master": "Red", "pixels": rows}));
        assert!(words.contains("An icon is 32 rows of 32 colors.") && words.contains(place), "{words}");
    }
    let missing = refused(&mut s, "master.icon", json!({"master": "Red"}));
    assert!(missing.contains("An icon is 32 rows of 32 colors."), "{missing}");
}

// ------------------------------------------------------------------------------------------------------------------------------- drawn from the shapes

/// `master.update_icon` draws a red square in the middle of a clear ground, whole, and a master twice as wide as high keeps its proportions. Catches a blank icon, a stretched one and one that
/// fills its corners.
#[test]
fn update_icon_draws_the_master_whole_in_its_proportions() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    let steps = snapshot(&s).undo_steps;
    let answer = run(&mut s, "master.update_icon", json!({"master": "Red"}));
    assert_eq!((answer["changed"].as_bool(), answer["icon"]["bytes"].as_u64()), (Some(true), Some(4286)));
    let now = snapshot(&s);
    assert_eq!((now.undo_steps, now.next_undo.as_deref()), (steps + 1, Some("Update Icon")));
    let square = pixels(&mut s, json!({"master": "Red"}));
    assert!(is_near(&square[16][16], [255, 0, 0]), "the middle: {}", square[16][16]);
    assert!(square[0][0].is_null() && square[0][31].is_null() && square[31][0].is_null() && square[31][31].is_null(), "the corners are clear");
    run(&mut s, "master.update_icon", json!({"master": "Wide"}));
    let wide = pixels(&mut s, json!({"master": "Wide"}));
    let (across, down) = ink(&wide);
    assert!(across >= 28 && (12..=17).contains(&down), "twice as wide as high: {across} by {down}");
}

/// `master.update_icon` takes the `IconUpdate` 0 of an icon set by hand away, also when the drawn picture is the one that stands. Catches an icon that no Update draws again for good.
#[test]
fn update_icon_takes_the_mark_of_a_picture_set_by_hand_away() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    run(&mut s, "master.icon", json!({"master": "Red", "pixels": marked_rows()}));
    run(&mut s, "master.update_icon", json!({"master": "Red"}));
    assert_eq!(held(&s, 1).1, None);
    assert!(is_near(&pixels(&mut s, json!({"master": "Red"}))[16][16], [255, 0, 0]));
    // The same picture again, and the mark set again by hand: Update Icon takes the mark away and is a step for that alone.
    let drawn = pixels(&mut s, json!({"master": "Red"}));
    run(&mut s, "master.icon", json!({"master": "Red", "pixels": clear_rows()}));
    run(&mut s, "master.icon", json!({"master": "Red", "pixels": drawn}));
    assert_eq!(held(&s, 1).1.as_deref(), Some("0"));
    let answer = run(&mut s, "master.update_icon", json!({"master": "Red"}));
    assert_eq!((answer["changed"].as_bool(), held(&s, 1).1), (Some(true), None));
    let again = snapshot(&s);
    let answer = run(&mut s, "master.update_icon", json!({"master": "Red"}));
    assert_eq!((answer["changed"].as_bool(), snapshot(&s).undo_steps), (Some(false), again.undo_steps), "nothing left to draw or to take away");
}

/// `master.icon_pixels` reads the drawn shapes and the stored icon and writes nothing. Catches a query that stores what it draws, one that fails for a master with no icon and one that fails for
/// an icon that is no picture.
#[test]
fn icon_pixels_reads_the_shapes_or_the_icon_and_writes_nothing() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    let before = snapshot(&s);
    assert!(pixels(&mut s, json!({"master": "Red"})).is_null(), "no icon yet");
    assert!(pixels(&mut s, json!({"master": "Red", "from": "icon"})).is_null());
    let shapes = pixels(&mut s, json!({"master": "Red", "from": "shapes"}));
    assert!(is_near(&shapes[16][16], [255, 0, 0]) && shapes[0][0].is_null(), "what Update Icon would draw");
    assert_eq!(snapshot(&s), before);
    let words = refused(&mut s, "master.icon_pixels", json!({"master": "Red", "from": "picture"}));
    assert!(words.contains("`from`"), "{words}");
    // Bytes that are no picture: none, and no error.
    let broken = Dir::new();
    let mut s = drawing_with(&broken, vec![boxed(1, "Red", (1.0, 1.0), "#FF0000", "", Some("aWNvbg=="))]);
    assert!(pixels(&mut s, json!({"master": "Red"})).is_null());
}

/// An icon of another size is scaled to 32 by 32, each pixel from the one under its middle. Catches a corner of a large icon, and a small one set in a corner.
#[test]
fn an_icon_of_another_size_is_scaled_to_32_by_32() {
    let mut png = Vec::new();
    let mut encoder = ::png::Encoder::new(&mut png, 16, 16);
    encoder.set_color(::png::ColorType::Rgba);
    encoder.set_depth(::png::BitDepth::Eight);
    let mut rgba = vec![0_u8; 16 * 16 * 4];
    rgba.as_chunks_mut::<4>().0.iter_mut().enumerate().for_each(|(at, pixel)| {
        *pixel = if at % 16 < 8 { [255, 0, 0, 255] } else { [0, 0, 255, 255] };
    });
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&rgba).unwrap();
    writer.finish().unwrap();
    let dir = Dir::new();
    let mut s = drawing_with(&dir, vec![boxed(1, "Red", (1.0, 1.0), "#FF0000", "", Some(&STANDARD.encode(png)))]);
    let read = pixels(&mut s, json!({"master": "Red"}));
    assert_eq!((read[0][0].as_str(), read[31][15].as_str()), (Some("#FF0000"), Some("#FF0000")));
    assert_eq!((read[0][16].as_str(), read[31][31].as_str()), (Some("#0000FF"), Some("#0000FF")));
}

/// A master of more shapes than an icon draws is refused in words and nothing changes; reading its shapes as pixels answers none. Catches an empty icon stored, and a crash.
#[test]
fn a_master_too_large_to_draw_is_refused_in_words() {
    let dir = Dir::new();
    let shapes: String = (1..=2_001).map(|id| shape(id, &format!("{}{}", box_cells(0.1, 0.1), fill("#FF0000")))).collect();
    let many = MasterSpec::new(1, "Many").attrs(&ids(101, 201)).shapes(&shapes);
    let mut s = drawing_with(&dir, vec![many]);
    let words = refused(&mut s, "master.update_icon", json!({"master": "Many"}));
    assert!(words.contains("cannot be drawn as an icon"), "{words}");
    assert!(pixels(&mut s, json!({"master": "Many", "from": "shapes"})).is_null());
}

// ------------------------------------------------------------------------------------------------------------------------------- Update

/// Changes the fill of the shape 5 of the master window in front to blue and closes it with an Update.
fn update_blue(s: &mut Session, master: &str) -> Value {
    run(s, "master.edit", json!({"master": master}));
    run(s, "sheet.set_cell", json!({"id": 5, "page": 1, "cell": "FillForegnd", "formula": "RGB(0,0,255)"}));
    run(s, "master.close", json!({"update": true}))
}

/// An Update of a master with an icon draws it again in the Update's one step, and undo gives the old icon back. Catches an icon that keeps the old look, one drawn in a second step, and one
/// that undo leaves.
#[test]
fn an_update_draws_the_icon_again_in_its_one_step() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    run(&mut s, "master.update_icon", json!({"master": "Red"}));
    let (red, steps) = (held(&s, 1).0, snapshot(&s).undo_steps);
    let answer = update_blue(&mut s, "Red");
    assert_eq!(answer.get("icon_kept"), None, "{answer}");
    assert!(is_near(&pixels(&mut s, json!({"master": "Red"}))[16][16], [0, 0, 255]), "the new look");
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Master Changes")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(held(&s, 1).0, red, "the old icon, byte for byte");
}

/// An Update leaves an icon set by hand byte for byte, and gives a master with no icon none. Catches a hand-made picture drawn over, and an icon grown on a master that had none.
#[test]
fn an_update_leaves_a_picture_set_by_hand_and_a_master_with_none() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    run(&mut s, "master.icon", json!({"master": "Red", "pixels": marked_rows()}));
    let by_hand = held(&s, 1);
    update_blue(&mut s, "Red");
    assert_eq!(held(&s, 1), by_hand);
    update_blue(&mut s, "Wide");
    assert_eq!(held(&s, 2).0, None);
}

// ------------------------------------------------------------------------------------------------------------------------------- stencils and files

/// The icon commands act on a stencil open for editing, each call a step of the drawing that changes the stencil alone, and refuse a stencil open to read only. Catches an icon written into the drawing, and a write into a file
/// that was opened to read.
#[test]
fn the_icon_commands_act_on_a_stencil_open_for_editing_and_on_no_other() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    let id = open(&mut s, &dir.write("shapes.vssx", &stencil_bytes()))["id"].as_str().unwrap().to_owned();
    let names = json!({"stencil": id, "master": "Process"});
    let set = json!({"stencil": id, "master": "Process", "pixels": marked_rows()});
    for (command, params) in [("master.icon", set), ("master.update_icon", names.clone()), ("master.icon_pixels", names)] {
        let words = refused(&mut s, command, params);
        assert!(words.contains("not open for editing"), "{command}: {words}");
    }
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    let before = snapshot(&s);
    run(&mut s, "master.icon", json!({"stencil": id, "master": "Process", "pixels": marked_rows()}));
    assert_eq!(snapshot(&s).document, before.document, "the drawing is as it was");
    assert_eq!(pixels(&mut s, json!({"stencil": id, "master": "Process"})), marked_rows());
    // A change of a stencil is a step of the drawing, which Undo takes back from there.
    run(&mut s, "edit.undo", json!({}));
    assert!(pixels(&mut s, json!({"stencil": id, "master": "Process"})).is_null(), "undone");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(pixels(&mut s, json!({"stencil": id, "master": "Process"})), marked_rows());
}

/// A master whose icon was set by hand keeps it through a change of its shapes and a save of its stencil, and the file opened again shows it. Catches a save that draws over a hand-made picture,
/// and one that writes the file's old icon instead.
#[test]
fn a_picture_set_by_hand_is_in_the_saved_stencil_file() {
    let dir = Dir::new();
    let path = dir.write("mine.vssx", &stencil_bytes());
    let mut s = drawing(&dir);
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    run(&mut s, "master.icon", json!({"stencil": id, "master": "Process", "pixels": marked_rows()}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    let mut again = blank_session();
    let id = open(&mut again, &path)["id"].as_str().unwrap().to_owned();
    run(&mut again, "stencil.edit", json!({"stencil": id}));
    assert_eq!(pixels(&mut again, json!({"stencil": id, "master": "Process"})), marked_rows(), "as saved");
    run(&mut again, "master.edit", json!({"stencil": id, "master": "Process"}));
    run(&mut again, "sheet.set_cell", json!({"id": 5, "page": 1, "cell": "FillForegnd", "formula": "RGB(0,0,255)"}));
    run(&mut again, "master.close", json!({"update": true}));
    run(&mut again, "stencil.save", json!({"stencil": id}));
    let mut last = blank_session();
    let id = open(&mut last, &path)["id"].as_str().unwrap().to_owned();
    run(&mut last, "stencil.edit", json!({"stencil": id}));
    assert_eq!(pixels(&mut last, json!({"stencil": id, "master": "Process"})), marked_rows(), "after a change of the shapes");
}

/// A drawing's master keeps a picture set by hand through a save as `.vsdx`, `.odg` and DiaCraft's own file, and an open of each. Catches a format that drops the icon or draws it again.
#[test]
fn a_picture_set_by_hand_is_kept_by_every_format_of_a_drawing() {
    for name in ["plan.vsdx", "plan.odg", "plan.diacraft"] {
        let dir = Dir::new();
        let mut s = drawing(&dir);
        run(&mut s, "shape.drop", json!({"master": "Red", "stencil": "document", "page": 1, "x": 3, "y": 3}));
        run(&mut s, "master.icon", json!({"master": "Red", "pixels": marked_rows()}));
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        let found = again.document().unwrap().masters.iter().find(|m| m.name.as_deref() == Some("Red")).map(|m| m.id);
        let id = found.unwrap_or_else(|| panic!("{name}: the master Red"));
        assert_eq!(pixels(&mut again, json!({"master": id})), marked_rows(), "{name}");
    }
}

/// A master whose row already said `IconUpdate` 0 keeps its icon when its shapes change and the file is saved. Catches a save that takes a mark it did not write for no mark.
#[test]
fn a_file_master_marked_by_hand_keeps_its_icon_through_a_save() {
    let dir = Dir::new();
    let mut s = drawing(&dir);
    run(&mut s, "master.icon", json!({"master": "Red", "pixels": marked_rows()}));
    let text = held(&s, 1).0.unwrap();
    let bytes =
        VsdxBuilder::new().document_type(CT_STENCIL).master(boxed(1, "Red", (1.0, 1.0), "#FF0000", r#" IconUpdate="0""#, Some(&text))).build();
    let path = dir.write("marked.vssx", &bytes);
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    run(&mut s, "master.edit", json!({"stencil": id, "master": "Red"}));
    run(&mut s, "sheet.set_cell", json!({"id": 5, "page": 1, "cell": "FillForegnd", "formula": "RGB(0,0,255)"}));
    run(&mut s, "master.close", json!({"update": true}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    let mut again = blank_session();
    let id = open(&mut again, &path)["id"].as_str().unwrap().to_owned();
    run(&mut again, "stencil.edit", json!({"stencil": id}));
    assert_eq!(pixels(&mut again, json!({"stencil": id, "master": "Red"})), marked_rows());
}
