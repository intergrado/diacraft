//! GIF and TIFF pictures through the engine: an insertion says they are drawn, every export holds their pixels,
//! and a saved drawing keeps their bytes. The files are made in code.

use std::collections::BTreeMap;
use std::io::Cursor;

use base64::Engine as _;
use diacraft_engine::draw::PictureBudget;
use diacraft_testkit::package::{OD, PageSpec, Pkg, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};
use tiff::encoder::{TiffEncoder, colortype};

use super::bmp_alpha::{emf_types, exported_pixel, with_picture, zip_holds};
use crate::draw::copy::clip_picture::readback;
use crate::draw::shapes::edit::doc;
use crate::draw::shapes::edit_foreign::Dir;
use crate::io::clipboard::external_paste::pixels;
use crate::support::odg_build::Drawing;
use crate::{blank_session, run};

const GREEN: [u8; 3] = [0, 255, 0];

/// The record type of an EMF's device-independent bitmap.
const EMR_STRETCHDIBITS: u32 = 81;

/// A GIF of `side` by `side` pixels of one colour, written here by hand: a clear code before every two pixels keeps each LZW code 3 bits wide.
fn solid_gif(side: u16, [r, g, b]: [u8; 3]) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend(side.to_le_bytes());
    out.extend(side.to_le_bytes());
    out.extend([0x80, 0, 0, r, g, b, 0, 0, 0]);
    out.extend([0x2C, 0, 0, 0, 0]);
    out.extend(side.to_le_bytes());
    out.extend(side.to_le_bytes());
    out.extend([0, 2]);
    let pixels = usize::from(side) * usize::from(side);
    let codes = (0..pixels).flat_map(|i| (i % 2 == 0).then_some(4u32).into_iter().chain([0])).chain([5]);
    let (mut held, mut bits, mut data) = (0u32, 0u32, Vec::new());
    for code in codes {
        held |= code << bits;
        bits += 3;
        while bits >= 8 {
            data.push(held.to_le_bytes()[0]);
            held >>= 8;
            bits -= 8;
        }
    }
    if bits > 0 {
        data.push(held.to_le_bytes()[0]);
    }
    for block in data.chunks(255) {
        out.push(u8::try_from(block.len()).unwrap());
        out.extend(block);
    }
    out.extend([0, 0x3B]);
    out
}

pub(crate) fn solid_tiff(side: u32, colour: [u8; 3]) -> Vec<u8> {
    let data: Vec<u8> = colour.iter().copied().cycle().take(side as usize * side as usize * 3).collect();
    let mut out = Cursor::new(Vec::new());
    TiffEncoder::new(&mut out).unwrap().write_image::<colortype::RGB8>(side, side, &data).unwrap();
    out.into_inner()
}

/// The two files, by the name each is written under.
fn both() -> [(&'static str, Vec<u8>); 2] {
    [("g.gif", solid_gif(4, GREEN)), ("t.tif", solid_tiff(4, GREEN))]
}

/// The text of the part `name` of a VSDX package.
fn part_of(bytes: &[u8], name: &str) -> String {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let part = package.part(name).unwrap_or_else(|| panic!("no part {name}"));
    String::from_utf8(part.to_vec()).unwrap()
}

/// The element of the shape `id` in a page or master part.
fn shape_block(part: &str, id: u32) -> String {
    let open = format!(r#"<Shape ID="{id}""#);
    let start = part.find(&open).unwrap_or_else(|| panic!("no shape {id}: {part}"));
    let end = start + part[start..].find("</Shape>").unwrap_or_else(|| panic!("shape {id} has no end")) + "</Shape>".len();
    part[start..end].to_owned()
}

#[test]
fn an_insertion_of_a_gif_or_a_tiff_says_it_is_drawn_and_says_no_more() {
    for (name, bytes) in both() {
        let dir = Dir::new();
        let (_, _, answer) = with_picture(&dir, name, &bytes);
        assert_eq!(answer["drawn"], json!(true), "{name}: {answer}");
        assert!(answer.get("note").is_none_or(Value::is_null), "{name}: {answer}");
    }
}

#[test]
fn a_png_export_holds_the_colour_of_a_gif_and_of_a_tiff() {
    for (name, bytes) in both() {
        let dir = Dir::new();
        let (mut s, _, _) = with_picture(&dir, name, &bytes);
        let out = dir.path("out.png");
        run(&mut s, "file.export", json!({"path": out, "dpi": 96}));
        let png = std::fs::read(&out).unwrap();
        assert_eq!(exported_pixel(&png, 2.0, 2.0), [0, 255, 0, 255], "{name}");
    }
}

#[test]
fn an_svg_and_a_pdf_export_hold_the_pixels_of_a_gif_and_of_a_tiff() {
    for (name, bytes) in both() {
        let dir = Dir::new();
        let (mut s, _, _) = with_picture(&dir, name, &bytes);
        let out = dir.path("out.svg");
        run(&mut s, "file.export", json!({"path": out}));
        let svg = std::fs::read_to_string(&out).unwrap();
        let at = svg.find("data:image/png;base64,").unwrap_or_else(|| panic!("{name}: an image of PNG")) + "data:image/png;base64,".len();
        let encoded: String = svg[at..].chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')).collect();
        let (_, _, seen) = pixels(&base64::engine::general_purpose::STANDARD.decode(encoded).unwrap());
        assert!(seen.iter().all(|p| *p == [0, 255, 0, 255]), "{name}: {seen:?}");
        let out = dir.path("out.pdf");
        run(&mut s, "file.export", json!({"path": out}));
        let pdf = readback::read(&std::fs::read(&out).unwrap());
        assert!(pdf.every_picture().iter().any(|p| p.samples.starts_with(&GREEN)), "{name}: a picture of green pixels");
    }
}

#[test]
fn an_emf_copy_draws_the_pixels_of_a_gif_and_of_a_tiff() {
    for (name, bytes) in both() {
        let dir = Dir::new();
        let (mut s, id, _) = with_picture(&dir, name, &bytes);
        run(&mut s, "edit.copy", json!({"ids": [id]}));
        let budget = PictureBudget { deadline: std::time::Instant::now() + std::time::Duration::from_secs(120), max_bytes: 64 * 1024 * 1024 };
        let emf = s.clipboard_picture().expect("the copy has pictures").emf(&budget).unwrap();
        assert!(emf_types(&emf).contains(&EMR_STRETCHDIBITS), "{name}: {:?}", emf_types(&emf));
        let mut at = 0;
        let mut drawn = false;
        while at + 8 <= emf.len() {
            let word = |from: usize| u32::from_le_bytes(emf[at + from..at + from + 4].try_into().unwrap()) as usize;
            let (kind, size) = (word(0), word(4));
            if kind == EMR_STRETCHDIBITS as usize {
                let bits = at + word(56);
                drawn |= emf[bits..bits + 3] == [0, 255, 0];
            }
            at += size;
        }
        assert!(drawn, "{name}: a bitmap of green pixels");
    }
}

#[test]
fn a_saved_drawing_keeps_the_bytes_of_a_gif_and_of_a_tiff() {
    for (name, bytes) in both() {
        let dir = Dir::new();
        let (mut s, _, _) = with_picture(&dir, name, &bytes);
        for out in ["a.vsdx", "a.diacraft"] {
            let out = dir.path(out);
            run(&mut s, "file.save_as", json!({"path": out}));
            assert!(zip_holds(&std::fs::read(&out).unwrap(), &bytes), "{name}: {out} holds the bytes unchanged");
        }
    }
    let dir = Dir::new();
    let gif = solid_gif(4, GREEN);
    let (mut s, _, _) = with_picture(&dir, "g.gif", &gif);
    let out = dir.path("a.odg");
    run(&mut s, "file.save_as", json!({"path": out}));
    assert!(zip_holds(&std::fs::read(&out).unwrap(), &gif), "an .odg holds the GIF's bytes unchanged");
}

/// The parts of an `.odg` package, by name.
fn odg_parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = diacraft_odg::package::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

/// The entries that the pictures of the first frame of a package's `content.xml` name, in order.
fn frame_images(parts: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let content = std::str::from_utf8(&parts["content.xml"]).unwrap();
    let frame = content.split("<draw:frame").nth(1).unwrap().split("</draw:frame>").next().unwrap();
    frame.split("<draw:image").skip(1).map(|tag| tag.split("xlink:href=\"").nth(1).unwrap().split('"').next().unwrap().to_owned()).collect()
}

/// The bytes of the picture of the first shape of the drawing open at `path`.
fn first_picture(path: &str) -> Vec<u8> {
    let mut s = blank_session();
    run(&mut s, "file.open", json!({"path": path}));
    let shape = doc(&s).pages.get(0).unwrap().shapes.get(0).unwrap();
    shape.foreign.as_ref().unwrap().picture.as_ref().unwrap().bytes.to_vec()
}

#[test]
fn a_tiff_is_saved_in_an_odg_with_a_png_beside_it_and_opens_with_the_same_bytes() {
    let tiff = solid_tiff(4, GREEN);
    // No Save As writes a flat file: a TIFF goes into one when a drawing opened from it is saved.
    let dir = Dir::new();
    std::fs::write(dir.path("t.tif"), &tiff).unwrap();
    let flat = dir.path("a.fodg");
    std::fs::write(&flat, Drawing::new().page("").flat_bytes()).unwrap();
    let mut s = blank_session();
    run(&mut s, "file.open", json!({"path": flat}));
    run(&mut s, "insert.picture", json!({"path": dir.path("t.tif"), "x": 2.0, "y": 2.0, "width": 2.0, "height": 2.0}));
    let saved = run(&mut s, "file.save", json!({}));
    assert!(!saved["warnings"].to_string().contains("could not be drawn"), "a.fodg: {saved}");
    assert_eq!(first_picture(&flat), tiff, "a.fodg: the TIFF comes back as it was");
    let dir = Dir::new();
    let (mut s, _, _) = with_picture(&dir, "t.tif", &tiff);
    let out = dir.path("a.odg");
    let saved = run(&mut s, "file.save_as", json!({"path": out}));
    assert!(!saved["warnings"].to_string().contains("could not be drawn"), "a.odg: {saved}");
    assert_eq!(first_picture(&out), tiff, "a.odg: the TIFF comes back as it was");
    let parts = odg_parts(&std::fs::read(&out).unwrap());
    let images = frame_images(&parts);
    let ends: Vec<&str> = images.iter().map(|n| n.rsplit('.').next().unwrap()).collect();
    assert_eq!(ends, ["tif", "png"], "the frame names the TIFF and then the PNG that stands for it");
    assert_eq!(parts[&images[0]], tiff);
    let (w, h, seen) = pixels(&parts[&images[1]]);
    assert_eq!((w, h), (4, 4), "the PNG is of the TIFF's own size");
    assert!(seen.iter().all(|p| *p == [0, 255, 0, 255]), "{seen:?}");
}

#[test]
fn a_tiff_that_does_not_decode_is_saved_in_an_odg_beside_a_placeholder_and_the_save_says_so() {
    let mut cmyk = Cursor::new(Vec::new());
    TiffEncoder::new(&mut cmyk).unwrap().write_image::<colortype::CMYK8>(4, 4, &[128u8; 64]).unwrap();
    let cmyk = cmyk.into_inner();
    let dir = Dir::new();
    let (mut s, _, _) = with_picture(&dir, "c.tif", &cmyk);
    let out = dir.path("c.odg");
    let saved = run(&mut s, "file.save_as", json!({"path": out}));
    let said = saved["warnings"].to_string();
    assert!(said.contains("could not be drawn for an .odg file: a placeholder stands beside its TIFF"), "{said}");
    assert_eq!(first_picture(&out), cmyk);
}

#[test]
fn a_tiff_read_from_an_odg_is_written_as_a_tiff_in_a_vsdx() {
    let tiff = solid_tiff(4, GREEN);
    let dir = Dir::new();
    let (mut s, _, _) = with_picture(&dir, "t.tif", &tiff);
    let odg = dir.path("a.odg");
    run(&mut s, "file.save_as", json!({"path": odg}));
    let mut r = blank_session();
    run(&mut r, "file.open", json!({"path": odg}));
    let vsdx = dir.path("b.vsdx");
    run(&mut r, "file.save_as", json!({"path": vsdx}));
    let bytes = std::fs::read(&vsdx).unwrap();
    assert!(zip_holds(&bytes, &tiff), "the TIFF is the picture's part");
    let page = part_of(&bytes, "/visio/pages/page1.xml");
    assert!(page.contains(r#"CompressionType="TIFF""#), "the page part names the TIFF's compression: {page}");
    assert!(!page.contains("CompressionType='PNG'") && !page.contains("CompressionType=\"PNG\""), "no PNG stands in for it: {page}");
}

#[test]
fn a_tiff_is_saved_in_a_vsdx_with_its_word_and_the_same_page_part_again() {
    let dir = Dir::new();
    let tiff = solid_tiff(4, GREEN);
    let (mut s, _, _) = with_picture(&dir, "t.tif", &tiff);
    let out = dir.path("a.vsdx");
    run(&mut s, "file.save_as", json!({"path": out}));
    let first = std::fs::read(&out).unwrap();
    assert!(zip_holds(&first, &tiff), "the TIFF is the picture's part");
    let page = part_of(&first, "/visio/pages/page1.xml");
    assert!(page.contains(r#"CompressionType="TIFF""#), "the page part names the TIFF's compression: {page}");
    let mut r = blank_session();
    run(&mut r, "file.open", json!({"path": out}));
    run(&mut r, "file.save", json!({}));
    let again = std::fs::read(&out).unwrap();
    assert_eq!(part_of(&again, "/visio/pages/page1.xml"), page, "a save after opening writes the same page part byte for byte");
}

#[test]
fn a_tiff_in_a_vssx_stencil_master_is_saved_with_its_word() {
    let dir = Dir::new();
    let tiff = solid_tiff(4, GREEN);
    let path = dir.path("t.tif");
    std::fs::write(&path, &tiff).unwrap();
    let mut s = blank_session();
    let picture =
        u32::try_from(run(&mut s, "insert.picture", json!({"path": path, "x": 2.0, "y": 2.0, "width": 2.0, "height": 2.0}))["id"].as_u64().unwrap())
            .unwrap();
    let stencil = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "master.from_shapes", json!({"stencil": stencil, "page": 1, "shapes": [picture], "name": "Photo"}));
    let out = dir.path("t.vssx");
    run(&mut s, "stencil.save_as", json!({"stencil": stencil, "path": out}));
    let bytes = std::fs::read(&out).unwrap();
    assert!(zip_holds(&bytes, &tiff), "the TIFF is the master's picture part");
    let master = part_of(&bytes, "/visio/masters/master1.xml");
    assert!(master.contains(r#"CompressionType="TIFF""#), "the master part names the TIFF's compression: {master}");
}

/// A drawing whose page holds a TIFF picture that names no compression word, beside a box.
fn tiff_drawing_without_word(tiff: &[u8]) -> Vec<u8> {
    let cells = r#"<Cell N="PinX" V="2" U="IN"/><Cell N="PinY" V="2" U="IN"/><Cell N="Width" V="1" U="IN"/><Cell N="Height" V="1" U="IN"/>"#;
    let foreign = r#"<ForeignData ForeignType="Bitmap"><Rel r:id="rId1"/></ForeignData>"#;
    let picture = shape_with(7, r#" Type="Foreign""#, &format!("{cells}{foreign}"));
    let other = shape(8, &cells.replace("V=\"2\"", "V=\"4\""));
    let page = PageSpec::new(1, "P").shapes(&format!("{picture}{other}")).rel("rId1", &format!("{OD}image"), "../media/image1.tiff");
    VsdxBuilder::new().page(page).with(Pkg::new().part("/visio/media/image1.tiff", "image/tiff", tiff)).build()
}

#[test]
fn a_vsdx_tiff_that_names_no_word_keeps_the_files_bytes_and_its_picture_shape() {
    let tiff = solid_tiff(4, GREEN);
    let bytes = tiff_drawing_without_word(&tiff);
    let before = part_of(&bytes, "/visio/pages/page1.xml");
    let dir = Dir::new();
    let path = dir.path("theirs.vsdx");
    std::fs::write(&path, &bytes).unwrap();
    let unedited = dir.path("unedited.vsdx");
    std::fs::write(&unedited, &bytes).unwrap();
    let mut saved = blank_session();
    run(&mut saved, "file.open", json!({"path": unedited}));
    run(&mut saved, "file.save", json!({}));
    let kept = std::fs::read(&unedited).unwrap();
    assert!(zip_holds(&kept, &tiff), "the file's own TIFF bytes stay");
    assert_eq!(part_of(&kept, "/visio/pages/page1.xml"), before, "an unedited save keeps the page part byte for byte");
    let mut s = blank_session();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "shape.move", json!({"ids": [8], "dx": 1.0, "dy": 0.5}));
    run(&mut s, "file.save", json!({}));
    let page = part_of(&std::fs::read(&path).unwrap(), "/visio/pages/page1.xml");
    assert_eq!(shape_block(&page, 7), shape_block(&before, 7), "the picture's shape stays as the file has it");
}
