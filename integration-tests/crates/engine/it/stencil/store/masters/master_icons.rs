//! The pictures of the masters that a save writes: a master DiaCraft made or changed gets an `.ico` of 32 by 32 drawn from its shapes, and a master nothing changed keeps the file's own.
//!
//! Each test names the wrong result it catches.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, box_cells, open};
use crate::{blank_session, run};

// --------------------------------------------------------------------------------------------------------------------- a file that has icons

/// A short icon of a form DiaCraft does not write: kept byte for byte shows as the same text.
const THEIRS: &str = "AAABAAEAAQEAAAEAIAAwAAAAFgAAACgAAAABAAAAAgAAAAEAIAAAAAAACAAAAAAAAAAAAAAAAAAAAAAAAAD/AAAAAA==";

// ---------------------------------------------------------------------------------------------------------------------------------- the pictures

/// The pixels (blue, green, red, alpha; the bottom row first) of the one 32 by 32 picture of an `.ico` as DiaCraft writes it: the directory, a header of twice the height, the
/// pixels and the 1-bit mask under them.
fn pixels(ico: &[u8]) -> Vec<[u8; 4]> {
    let le16 = |at: usize| u16::from_le_bytes([ico[at], ico[at + 1]]);
    let le32 = |at: usize| u32::from_le_bytes([ico[at], ico[at + 1], ico[at + 2], ico[at + 3]]);
    assert_eq!((le16(0), le16(2), le16(4)), (0, 1, 1), "an icon of one picture");
    assert_eq!((ico[6], ico[7]), (32, 32), "32 by 32 in the directory");
    assert_eq!((le16(10), le16(12)), (1, 32), "one plane, 32 bits");
    assert_eq!((le32(14), le32(18)), (u32::try_from(ico.len() - 22).unwrap(), 22), "the picture's size and place");
    assert_eq!((le32(22), le32(26), le32(30), le16(34), le16(36), le32(38)), (40, 32, 64, 1, 32, 0), "an uncompressed bitmap with its mask");
    assert_eq!(ico.len(), 22 + 40 + 32 * 32 * 4 + 32 * 4, "the header, the pixels and the mask");
    ico[62..62 + 32 * 32 * 4].as_chunks::<4>().0.to_vec()
}

/// The box of the pixels that are not clear, as `(width, height)`.
fn ink(pixels: &[[u8; 4]]) -> (usize, usize) {
    let drawn = |at: &usize| pixels[*at][3] != 0;
    let columns: Vec<usize> = (0..pixels.len()).filter(drawn).map(|at| at % 32).collect();
    let rows: Vec<usize> = (0..pixels.len()).filter(drawn).map(|at| at / 32).collect();
    let span = |all: &[usize]| all.iter().max().map_or(0, |most| most + 1 - all.iter().min().copied().unwrap_or(0));
    (span(&columns), span(&rows))
}

/// What `stencil.icon` answers for a master of the stencil `id`: the bytes of the picture.
fn icon_bytes(s: &mut Session, id: &str, master: &str) -> Vec<u8> {
    let got = run(s, "stencil.icon", json!({"stencil": id, "master": master}));
    assert_eq!(got["format"], "ico", "{got}");
    STANDARD.decode(got["data"].as_str().unwrap()).unwrap()
}

/// The icon of `master` as the file at `path` holds it, asked of a session of its own.
fn icon_in_file(path: &str, master: &str) -> Vec<u8> {
    let mut s = blank_session();
    let id = open(&mut s, path)["id"].as_str().unwrap().to_owned();
    icon_bytes(&mut s, &id, master)
}

/// Whether the file at `path` has a master with an icon of this name.
fn has_icon(path: &str, master: &str) -> bool {
    let mut s = blank_session();
    let id = open(&mut s, path)["id"].as_str().unwrap().to_owned();
    s.execute("stencil.icon", &json!({"stencil": id, "master": master})).is_ok()
}

/// A PNG of 16 by 8 pixels of one red.
fn red_png() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, 16, 8);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&[200u8, 30, 30, 255].repeat(16 * 8)).unwrap();
    }
    out
}

// ----------------------------------------------------------------------------------------------------------------------------- the three commands

/// A drawing whose page holds a rectangle 2 by 1 inches → the session, a new stencil's id and the shape's.
fn rectangle_and_stencil() -> (Session, String, u64) {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.resize", json!({"ids": [shape], "x": 2.0, "y": 2.5, "width": 2.0, "height": 1.0}));
    let id = run(&mut s, "stencil.new", json!({}))["id"].as_str().unwrap().to_owned();
    (s, id, u64::from(shape))
}

/// `stencil.new`, `master.from_shapes` and `stencil.save_as` a `.vssx` write a file whose master has an icon of 32 by 32 that shows the rectangle: twice as wide as high, filled and
/// outlined, in the middle. Catches a file with no icon (the tile stays blank where the file is opened), a blank one and one that is a plain box.
#[test]
fn a_stencil_made_by_three_commands_is_saved_with_the_drawn_icon_of_its_master() {
    let (mut s, id, shape) = rectangle_and_stencil();
    run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [shape], "name": "Crate"}));
    let dir = Dir::new();
    let path = dir.path("Parts.vssx");
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": path}));
    let got = pixels(&icon_in_file(&path, "Crate"));
    let (wide, high) = ink(&got);
    assert!(wide >= 28 && (13..=19).contains(&high), "a rectangle of two by one fills the width: {wide} by {high}");
    let middle = got[16 * 32 + 16];
    assert_eq!(middle[3], 255, "the middle is filled: {middle:?}");
    assert!(got.iter().any(|p| p[3] > 64 && p[0] < 200 && p[1] < 200 && p[2] < 200), "the outline is darker than the white fill");
}

/// A group and a picture each get an icon of their own, and the three masters of one stencil have different pictures. Catches an icon made once and given to every master.
#[test]
fn a_group_and_a_picture_are_drawn_each_as_itself() {
    let (mut s, id, rectangle) = rectangle_and_stencil();
    run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [rectangle], "name": "Box"}));
    let a = drop_shape(&mut s, "ellipse", 6.0, 6.0);
    let b = drop_shape(&mut s, "pentagon", 7.0, 6.0);
    let group = run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap();
    run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [group], "name": "Pair"}));
    let dir = Dir::new();
    let picture = dir.write("dot.png", &red_png());
    let placed = run(&mut s, "insert.picture", json!({"path": picture, "x": 2.0, "y": 8.0, "width": 1.0, "height": 0.5}))["id"].as_u64().unwrap();
    run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [placed], "name": "Dot"}));
    let path = dir.path("Three.vssx");
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": path}));
    let (crate_, pair, dot) = (pixels(&icon_in_file(&path, "Box")), pixels(&icon_in_file(&path, "Pair")), pixels(&icon_in_file(&path, "Dot")));
    assert!(crate_ != pair && pair != dot && dot != crate_, "three masters, three pictures");
    let red = dot[16 * 32 + 16];
    assert!(red[2] > 150 && red[1] < 80 && red[0] < 80, "the picture's own colour: {red:?}");
}

/// A stencil kept as DiaCraft's own file, opened again and saved as a `.vssx`, has icons. Catches a save that takes a master nothing changed for one that came with its icon.
#[test]
fn a_native_stencil_opened_again_and_saved_as_vssx_has_icons() {
    let (mut s, id, shape) = rectangle_and_stencil();
    run(&mut s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [shape], "name": "Crate"}));
    let dir = Dir::new();
    let (native, path) = (dir.path("Parts.diacraft-stencil"), dir.path("Parts.vssx"));
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": native}));
    let mut again = blank_session();
    let held = open(&mut again, &native)["id"].as_str().unwrap().to_owned();
    run(&mut again, "stencil.edit", json!({"stencil": held}));
    run(&mut again, "stencil.save_as", json!({"stencil": held, "path": path}));
    let (wide, _) = ink(&pixels(&icon_in_file(&path, "Crate")));
    assert!(wide >= 28, "the icon is there: {wide} wide");
}

/// A stencil file whose masters Process (ID 1) has the icon `icon` and Decision (ID 2) has none, opened for editing → the session, the id, the folder and the file's path.
fn editing_a_file_with_icons(icon: &str) -> (Session, String, Dir, String) {
    let dir = Dir::new();
    let inner = format!(r##"{}<Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#FFFFFF"/>"##, box_cells(1.5, 0.8));
    let bytes = VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(MasterSpec::new(1, "Process").icon(icon).shapes(&shape_with(5, "", &inner)))
        .master(MasterSpec::new(2, "Decision").shapes(&shape_with(5, "", &inner)))
        .build();
    let path = dir.write("theirs.vssx", &bytes);
    let mut s = blank_session();
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    (s, id, dir, path)
}

/// The master whose window is opened, filled red and closed with an update.
fn fill_red(s: &mut Session, id: &str, master: &str) {
    run(s, "master.edit", json!({"stencil": id, "master": master}));
    run(s, "sheet.set_cell", json!({"id": 5, "page": 1, "cell": "FillForegnd", "formula": "RGB(255,0,0)"}));
    run(s, "master.close", json!({"update": true}));
}

/// A master that nothing changed keeps the icon of the file, when a master beside it changes and the file is saved. Catches a save that draws every master again.
#[test]
fn a_master_nothing_changed_keeps_the_icon_of_the_file() {
    let (mut s, id, _dir, path) = editing_a_file_with_icons(THEIRS);
    fill_red(&mut s, &id, "Decision");
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(STANDARD.encode(icon_in_file(&path, "Process")), THEIRS, "Process was not touched");
    let got = pixels(&icon_in_file(&path, "Decision"));
    let middle = got[16 * 32 + 16];
    assert!(middle[2] > 200 && middle[1] < 60 && middle[0] < 60 && middle[3] == 255, "Decision is drawn red: {middle:?}");
}

/// A new name is no change of the shape: the icon stays, byte for byte. Catches a rename that draws the master again.
#[test]
fn a_renamed_master_keeps_its_icon() {
    let (mut s, id, _dir, path) = editing_a_file_with_icons(THEIRS);
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Step"}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(STANDARD.encode(icon_in_file(&path, "Step")), THEIRS);
}

/// A change of the shape of a master that has an icon makes a new one, and another change after the save makes another: the session holds the old icon after a save. Catches a stale picture,
/// and a save that is refused for a change to the icon.
#[test]
fn a_changed_master_gets_a_new_icon_each_time_it_changes() {
    let (mut s, id, _dir, path) = editing_a_file_with_icons(THEIRS);
    fill_red(&mut s, &id, "Process");
    run(&mut s, "stencil.save", json!({"stencil": id}));
    let first = icon_in_file(&path, "Process");
    let red = pixels(&first)[16 * 32 + 16];
    assert!(red[2] > 200 && red[0] < 60, "red: {red:?}");
    run(&mut s, "master.edit", json!({"stencil": id, "master": "Process"}));
    run(&mut s, "sheet.set_cell", json!({"id": 5, "page": 1, "cell": "FillForegnd", "formula": "RGB(0,0,255)"}));
    run(&mut s, "master.close", json!({"update": true}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    let blue = pixels(&icon_in_file(&path, "Process"))[16 * 32 + 16];
    assert!(blue[0] > 200 && blue[2] < 60, "blue: {blue:?}");
}

/// A save with no edit leaves the masters as the file had them, those with no icon among them. Catches a save that draws masters nothing changed.
#[test]
fn a_save_with_no_edit_writes_nothing_new() {
    let (mut s, id, _dir, path) = editing_a_file_with_icons(THEIRS);
    let masters = |path: &str| diacraft_vsdx::read(&std::fs::read(path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap().0.masters;
    let before = masters(&path);
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(masters(&path), before);
    assert!(!has_icon(&path, "Decision"), "a master with no icon that nothing touched has none");
}

/// An icon that is no picture and larger than a stencil lists is carried as it is through an edit elsewhere and a save. Catches a save that reads it, drops it or draws over it.
#[test]
fn a_hostile_icon_is_carried_and_not_read() {
    let hostile = "!".repeat(600_000);
    let (mut s, id, _dir, path) = editing_a_file_with_icons(&hostile);
    fill_red(&mut s, &id, "Decision");
    run(&mut s, "stencil.save", json!({"stencil": id}));
    let (kept, _) = diacraft_vsdx::read(&std::fs::read(&path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap();
    let process = kept.masters.iter().find(|m| m.name.as_deref() == Some("Process")).unwrap();
    assert_eq!(process.icon.as_deref(), Some(hostile.as_str()));
}

// ------------------------------------------------------------------------------------------------------------------------------- the drawing

/// The masters of a drawing that two drops made are saved with icons in the `.vsdx` too, and a master with no shapes gets none while the save goes on. Catches a drawing whose Document
/// Stencil is blank in another program, and a save that fails for a master that cannot be drawn.
#[test]
fn the_masters_of_a_drawing_are_saved_with_icons_and_one_with_nothing_to_draw_is_left_out() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    drop_shape(&mut s, "ellipse", 5.0, 5.0);
    run(&mut s, "master.new", json!({"name": "Empty"}));
    let dir = Dir::new();
    let path = dir.path("two.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = blank_session();
    run(&mut again, "file.open", json!({"path": path}));
    let icons: Vec<(String, bool)> = doc(&again).masters.iter().map(|m| (m.name.as_deref().unwrap_or("").to_owned(), m.icon.is_some())).collect();
    assert_eq!(icons.iter().filter(|(_, has)| *has).count(), 2, "{icons:?}");
    assert!(icons.iter().any(|(name, has)| name == "Empty" && !has), "{icons:?}");
    let listed = run(&mut again, "stencil.list", json!({"document": true}));
    let stencil = listed["stencils"].as_array().unwrap().iter().find(|x| x["id"] == "document").unwrap().clone();
    let first = stencil["masters"].as_array().unwrap()[0]["name"].as_str().unwrap().to_owned();
    pixels(&icon_bytes(&mut again, "document", &first));
}
