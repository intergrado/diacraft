//! The pictures of the masters that a save writes: a master DiaCraft made or changed gets an `.ico` of 32 by 32 drawn from its shapes, and a master nothing changed keeps the file's own.
//!
//! Each test names the wrong result it catches.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, box_cells, drawing_with, open};
use crate::{blank_session, run};

// --------------------------------------------------------------------------------------------------------------------- a file that has icons

/// A short icon of a form DiaCraft does not write: kept byte for byte shows as the same text.
const THEIRS: &str = "AAABAAEAAQEAAAEAIAAwAAAAFgAAACgAAAABAAAAAgAAAAEAIAAAAAAACAAAAAAAAAAAAAAAAAAAAAAAAAD/AAAAAA==";

/// The same icon as a whole ICO file: a save has no reason of its own to draw another in its place.
const WHOLE: &str = "AAABAAEAAQEAAAEAIAAwAAAAFgAAACgAAAABAAAAAgAAAAEAIAAAAAAACAAAAAAAAAAAAAAAAAAAAAAAAAD/AAAAAAAAAA==";

/// The six stencils that come as files, in the order the stencil index lists them.
const BUNDLED: [&str; 6] =
    ["crops-flowers", "crops-field-fibre", "crops-kitchen-garden", "crops-vegetables", "crops-fruit", "residential-electrical-clipart"];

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

// ------------------------------------------------------------------------------------------------------------------ a reader of a whole ICO

/// The little-endian 16-bit word of `bytes` at `at`, when those bytes are there.
fn half(bytes: &[u8], at: usize) -> Option<u16> {
    let b: [u8; 2] = bytes.get(at..at + 2)?.try_into().ok()?;
    Some(u16::from_le_bytes(b))
}

/// The little-endian 32-bit word of `bytes` at `at`, when those bytes are there.
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let b: [u8; 4] = bytes.get(at..at + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(b))
}

/// Whether `picture`, the bytes one directory entry gives, is a PNG by its signature or a bitmap whose pixels and mask lie inside it.
fn whole_picture(picture: &[u8], directory_height: u8) -> bool {
    if picture.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return true;
    }
    let Some(header) = picture.get(..40) else { return false };
    if word(header, 0) != Some(40) {
        return false;
    }
    let Some(width) = word(header, 4).and_then(|n| i32::try_from(n).ok()).filter(|w| *w > 0) else { return false };
    let Some(raw_height) = word(header, 8).and_then(|n| i32::try_from(n).ok()) else { return false };
    let Some(bits) = half(header, 14) else { return false };
    let height = if directory_height == 0 { 256_i64 } else { i64::from(directory_height) };
    if i64::from(raw_height) != 2 * height || !matches!(bits, 1 | 4 | 8 | 16 | 24 | 32) {
        return false;
    }
    let used = word(header, 32).map_or(0_usize, |n| usize::try_from(n).unwrap_or(usize::MAX));
    let palette = if bits <= 8 {
        let all = 1_usize << bits;
        let colors = if used == 0 { all } else { used.min(all) };
        4 * colors
    } else {
        0
    };
    let width = u64::try_from(width).unwrap();
    let height = u64::try_from(height).unwrap();
    let stride = (width * u64::from(bits)).div_ceil(32).saturating_mul(4);
    let mask = width.div_ceil(32).saturating_mul(4);
    let need = 40_u64
        .saturating_add(u64::try_from(palette).unwrap_or(u64::MAX))
        .saturating_add(stride.saturating_mul(height))
        .saturating_add(mask.saturating_mul(height));
    need <= u64::try_from(picture.len()).unwrap_or(u64::MAX)
}

/// Whether `bytes` are a whole ICO file, read here and not by the code under test: the header, the directory, and each picture inside the file after the directory.
fn whole_icon(bytes: &[u8]) -> bool {
    if half(bytes, 0) != Some(0) || half(bytes, 2) != Some(1) {
        return false;
    }
    let Some(count) = half(bytes, 4).filter(|n| *n >= 1) else { return false };
    let Some(dir_end) = usize::from(count).checked_mul(16).and_then(|n| n.checked_add(6)) else { return false };
    if bytes.len() < dir_end {
        return false;
    }
    for index in 0..usize::from(count) {
        let Some(at) = index.checked_mul(16).and_then(|n| n.checked_add(6)) else { return false };
        let Some(entry) = bytes.get(at..at + 16) else { return false };
        let Some(planes) = half(entry, 4) else { return false };
        if planes > 1 {
            return false;
        }
        let Some(size) = word(entry, 8).and_then(|n| usize::try_from(n).ok()) else { return false };
        let Some(offset) = word(entry, 12).and_then(|n| usize::try_from(n).ok()) else { return false };
        if offset < dir_end {
            return false;
        }
        let Some(end) = offset.checked_add(size) else { return false };
        let Some(picture) = bytes.get(offset..end) else { return false };
        if !whole_picture(picture, entry[1]) {
            return false;
        }
    }
    true
}

/// The icon text of the one master of the drawing saved at `path`.
fn master_icon_in(path: &str) -> String {
    let (doc, _) = diacraft_vsdx::read(&std::fs::read(path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap();
    doc.masters.iter().next().and_then(|master| master.icon.as_deref()).unwrap_or_else(|| panic!("{path}: a master with an icon")).to_owned()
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

/// A master with no `BaseID` that is renamed and repainted gets the icon of its new look. Catches a save that takes it for a master the file has not, and keeps the picture of the look before.
#[test]
fn a_master_renamed_and_repainted_gets_a_new_icon() {
    let (mut s, id, _dir, path) = editing_a_file_with_icons(WHOLE);
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Process", "name": "Step"}));
    run(&mut s, "stencil.save", json!({"stencil": id}));
    assert_eq!(STANDARD.encode(icon_in_file(&path, "Step")), WHOLE, "a new name alone");
    run(&mut s, "master.rename", json!({"stencil": id, "master": "Step", "name": "Part"}));
    fill_red(&mut s, &id, "Part");
    run(&mut s, "stencil.save", json!({"stencil": id}));
    let middle = pixels(&icon_in_file(&path, "Part"))[16 * 32 + 16];
    assert!(middle[2] > 200 && middle[0] < 60, "red: {middle:?}");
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

/// A master of a stencil file copied into a new stencil and changed in its window is saved with the icon of its new look. Catches a save that takes the icon that came with the copy for the
/// one of the changed shapes.
#[test]
fn a_copy_of_a_master_changed_in_a_new_stencil_gets_the_icon_of_its_new_look() {
    let (mut s, id, dir, _path) = editing_a_file_with_icons(WHOLE);
    let new = run(&mut s, "stencil.new", json!({}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "master.copy_to", json!({"from": id, "masters": ["Process"], "stencil": new}));
    fill_red(&mut s, &new, "Process");
    let path = dir.path("copied.vssx");
    run(&mut s, "stencil.save_as", json!({"stencil": new, "path": path}));
    let middle = pixels(&icon_in_file(&path, "Process"))[16 * 32 + 16];
    assert!(middle[2] > 200 && middle[1] < 60 && middle[0] < 60 && middle[3] == 255, "drawn red: {middle:?}");
}

/// A master changed after its drawing was saved as DiaCraft's own file is saved as `.vsdx` with the icon of its new look. Catches a save that compares with the file the drawing stands on,
/// which does not know the shapes that the icon was made of.
#[test]
fn a_master_changed_after_a_native_save_gets_the_new_icon_in_the_vsdx() {
    let dir = Dir::new();
    let inner = format!(r##"{}<Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#FFFFFF"/>"##, box_cells(1.5, 0.8));
    let mut s = drawing_with(&dir, vec![MasterSpec::new(1, "Process").icon(WHOLE).shapes(&shape_with(5, "", &inner))]);
    run(&mut s, "file.save_as", json!({"path": dir.path("plan.diacraft")}));
    run(&mut s, "master.edit", json!({"master": "Process"}));
    run(&mut s, "sheet.set_cell", json!({"id": 5, "page": 1, "cell": "FillForegnd", "formula": "RGB(255,0,0)"}));
    run(&mut s, "master.close", json!({"update": true}));
    run(&mut s, "file.save", json!({}));
    let path = dir.path("again.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let middle = pixels(&STANDARD.decode(master_icon_in(&path)).unwrap())[16 * 32 + 16];
    assert!(middle[2] > 200 && middle[1] < 60 && middle[0] < 60 && middle[3] == 255, "drawn red: {middle:?}");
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

/// A master's own icon whose directory says no planes keeps its bytes through a `.diacraft` save and a later `.vsdx` save.
#[test]
fn a_master_icon_with_no_planes_is_kept_through_diacraft_and_vsdx() {
    let mut bytes = STANDARD.decode(WHOLE).unwrap();
    bytes[10..12].copy_from_slice(&0_u16.to_le_bytes());
    let icon = STANDARD.encode(&bytes);
    let dir = Dir::new();
    let inner = format!(r##"{}<Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#FFFFFF"/>"##, box_cells(1.5, 0.8));
    let made = VsdxBuilder::new()
        .page(PageSpec::new(1, "Page-1"))
        .master(MasterSpec::new(1, "Drawn").icon(&icon).shapes(&shape_with(5, "", &inner)))
        .build();
    let mut s = blank_session();
    run(&mut s, "file.open", json!({"path": dir.write("made.vsdx", &made)}));
    assert_eq!(doc(&s).masters.iter().next().and_then(|m| m.icon.as_deref()), Some(icon.as_str()), "when opened");
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.diacraft")}));
    let mut native = blank_session();
    run(&mut native, "file.open", json!({"path": dir.path("saved.diacraft")}));
    assert_eq!(doc(&native).masters.iter().next().and_then(|m| m.icon.as_deref()), Some(icon.as_str()), "after a .diacraft save");
    run(&mut native, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    let mut again = blank_session();
    run(&mut again, "file.open", json!({"path": dir.path("saved.vsdx")}));
    assert_eq!(doc(&again).masters.iter().next().and_then(|m| m.icon.as_deref()), Some(icon.as_str()), "after a .vsdx save");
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

/// An odd icon that is no whole ICO file, on a master of a `.vssx` of another program that another master's change does not touch: kept byte for byte.
#[test]
fn an_odd_icon_of_another_programs_vssx_is_kept_when_another_master_changes() {
    let icon = STANDARD.encode(red_png());
    let (mut s, id, _dir, path) = editing_a_file_with_icons(&icon);
    fill_red(&mut s, &id, "Decision");
    run(&mut s, "stencil.save", json!({"stencil": id}));
    let mut again = blank_session();
    let id = open(&mut again, &path)["id"].as_str().unwrap().to_owned();
    let got = run(&mut again, "stencil.icon", json!({"stencil": id, "master": "Process"}));
    assert_eq!((got["format"].as_str(), got["data"].as_str()), (Some("png"), Some(icon.as_str())), "Process was not touched");
}

/// Save As a `.vssx` of each of the six bundled stencils: every master has an icon that is a whole ICO file, read by this test's own reader.
#[test]
fn every_bundled_stencils_master_saved_as_vssx_has_a_whole_icon() {
    let dir = Dir::new();
    let (mut total, mut whole) = (0_usize, 0_usize);
    for stencil in BUNDLED {
        let mut s = blank_session();
        run(&mut s, "stencil.open", json!({"id": stencil}));
        let path = dir.path(&format!("{stencil}.vssx"));
        run(&mut s, "stencil.save_as", json!({"stencil": stencil, "path": path}));
        let (saved, _) = diacraft_vsdx::read(&std::fs::read(&path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap();
        assert!(!saved.masters.is_empty(), "{stencil}: masters");
        for master in saved.masters.iter() {
            total += 1;
            let name = master.name.as_deref().unwrap_or("");
            let text = master.icon.as_deref().unwrap_or_else(|| panic!("{stencil}: {name} has no icon"));
            let bytes = STANDARD.decode(text).unwrap_or_else(|e| panic!("{stencil}: {name}: {e}"));
            if whole_icon(&bytes) {
                whole += 1;
            }
        }
    }
    assert_eq!(total, 261, "the masters of the six bundled stencils");
    assert_eq!(whole, 261, "masters whose saved icon is a whole ICO file");
}

/// A drawing with a dropped crop saved as `.vsdx`: its master has a whole ICO icon, and a second save with no change of the master keeps the icon's bytes.
#[test]
fn a_dropped_crop_is_saved_with_a_whole_icon_that_a_second_save_keeps() {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "crops-flowers"}));
    let listed = run(&mut s, "stencil.list", json!({}));
    let entry = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == "crops-flowers").unwrap();
    let master = entry["masters"][0]["id"].clone();
    run(&mut s, "shape.drop", json!({"page": 1, "stencil": "crops-flowers", "master": master, "x": 3.0, "y": 3.0}));
    let dir = Dir::new();
    let path = dir.path("crop.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let first = master_icon_in(&path);
    assert!(whole_icon(&STANDARD.decode(&first).unwrap()), "the dropped crop's master has a whole ICO icon");
    run(&mut s, "file.save", json!({}));
    let second = master_icon_in(&path);
    assert_eq!(second, first, "a second save without a change of the master keeps the icon's bytes");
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
