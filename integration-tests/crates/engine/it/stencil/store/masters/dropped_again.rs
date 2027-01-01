//! **A master that is dropped again is found in the drawing** after a save in each format and an open: what a save writes beside what the stencil holds (a drawn icon, a `CompressionType`, other shape
//! numbers) makes no second copy. A master that shows another picture is another master, whether its picture is on the shape or two groups deep.
//!
//! No master here has a GUID, but where a test says so: a GUID names the master, whatever it holds. Every stencil is built in code.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, MasterSpec, Pkg, VsdxBuilder, shape, shape_with};
use diacraft_testkit::picture::{SVG_RED, webp_2x2};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::pictures::gif_tiff::solid_tiff;
use crate::draw::shapes::edit::doc;
use crate::io::disk::vsdx_master_pictures::{BLUE, RED, coloured, drawn, master_pictures, shows};
use crate::stencil::store::stencil_open::{CT_STENCIL, box_cells, ids, open, refusal};
use crate::stencil::store::stencil_pictures::{held, image, picture};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The shape `id` of 1 by 1 inches that shows the picture of `rel`, whose `ForeignData` says no more than that it is a bitmap.
fn bare_picture(id: u32, rel: &str) -> String {
    let data = format!(r#"<ForeignData ForeignType="Bitmap"><Rel r:id="{rel}"/></ForeignData>"#);
    shape_with(id, r#" Type="Foreign""#, &format!("{}{data}", box_cells(1.0, 1.0)))
}

pub(super) fn group(id: u32, members: &str) -> String {
    shape_with(id, r#" Type="Group""#, &format!(r#"{}<Cell N="DisplayMode" V="1"/><Shapes>{members}</Shapes>"#, box_cells(2.0, 1.0)))
}

/// The shape `id`, twice as wide as a shape 5, which its master does not hold. A save gives the number 5 to the shape numbered 1.
fn names_none(id: u32) -> String {
    let cells = box_cells(0.5, 0.5).replace(r#"<Cell N="Width" V="0.5"/>"#, r#"<Cell N="Width" V="0.5" F="Sheet.5!Width*2"/>"#);
    assert!(cells.contains("Sheet.5!"), "{cells}");
    shape(id, &cells)
}

/// A stencil of the one master `Odd` with the attributes `attrs` and the shapes `shapes`, which name the picture `bytes` of the type `kind` by `rId1`.
fn one(attrs: &str, shapes: &str, kind: &str, bytes: &[u8]) -> Vec<u8> {
    let name = format!("a.{}", kind.rsplit('/').next().unwrap());
    let master = MasterSpec::new(1, "Odd").attrs(attrs).shapes(shapes).rel("rId1", &image(), &format!("../media/{name}"));
    VsdxBuilder::new().document_type(CT_STENCIL).master(master).with(Pkg::new().part(&format!("{DIR}/media/{name}"), kind, bytes)).build()
}

/// The shape 5 with a picture whose box is half said: `ImgWidth` and `ImgHeight` stand after the outline, and a save gives the two others.
fn half_boxed_picture() -> String {
    let cells = r#"<Cell N="ImgWidth" V="1" F="Width"/><Cell N="ImgHeight" V="1" F="Height"/>"#;
    bare_picture(5, "rId1").replace("<ForeignData", &format!("{cells}<ForeignData"))
}

/// The shape 5, one straight open path that says nothing of `NoFill`, as a save gives it the cell.
fn open_line() -> String {
    let cells = r#"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#;
    let path = r#"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1" F="Width"/><Cell N="Y" V="1" F="Height"/></Row></Section>"#;
    shape(5, &format!("{cells}{path}"))
}

/// The box 5 with the words `words`, two rows of looks named by their marks.
fn worded(words: &str) -> String {
    let looks = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.2"/></Row><Row IX="1"><Cell N="Style" V="1"/></Row></Section>"#;
    shape(5, &format!("{}{looks}<Text>{words}</Text>", box_cells(1.0, 1.0)))
}

/// A stencil of one master with a layer on its own sheet, its shape on it, and a layer row that says its name alone.
fn layered() -> Vec<u8> {
    let mut master = MasterSpec::new(1, "Odd").shapes(&shape(5, &format!(r#"<Cell N="LayerMember" V="0"/>{}"#, box_cells(1.0, 1.0))));
    let layer = r#"<Section N="Layer"><Row IX="0"><Cell N="Name" V="Pipes"/></Row></Section>"#;
    master.sheet = Some(format!(r#"<Cell N="PageWidth" V="1"/><Cell N="PageHeight" V="1"/>{layer}"#));
    VsdxBuilder::new().document_type(CT_STENCIL).master(master).build()
}

/// Opens the stencil `bytes` and drops its master `Odd` on the first page.
pub(super) fn drop_odd(s: &mut Session, dir: &Dir, bytes: &[u8]) -> Value {
    let id = open(s, &dir.write("odd.vssx", bytes))["id"].clone();
    let page = doc(s).pages.iter().next().unwrap().id;
    let made = run(s, "shape.drop", json!({"master": "Odd", "stencil": id, "page": page, "x": 3.0, "y": 3.0}));
    run(s, "stencil.close", json!({"id": id}));
    made
}

pub(super) fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The media parts and the master parts of the package at `path`.
fn parts(dir: &Dir, file: &str) -> (usize, usize) {
    let package = diacraft_opc::Package::read(&dir.read(file), &diacraft_opc::Limits::default()).unwrap();
    let count = |word: &str| package.parts().filter(|name| name.contains(word)).count();
    (count("/media/"), count("/masters/master") - count("/masters/masters"))
}

/// What the drawing holds after `stencil` is dropped, the drawing saved as `file` and opened, and the same dropped again, three times over: the masters after each drop, and the pictures the last file holds.
pub(super) fn generations(stencil: &[u8], file: &str) -> (Vec<usize>, Option<(usize, usize)>) {
    let dir = Dir::new();
    let mut s = blank_session();
    let mut masters = Vec::new();
    for _ in 0..3 {
        drop_odd(&mut s, &dir, stencil);
        masters.push(doc(&s).masters.len());
        assert_eq!(check_session(&s), Ok(()), "{file}");
        run(&mut s, "file.save_as", json!({"path": dir.path(file)}));
        s = opened(&dir.path(file));
    }
    (masters, file.contains(".vs").then(|| parts(&dir, file)))
}

/// The masters that are dropped again: what each is told by, its stencil, and how many pictures it shows.
fn cases() -> Vec<(&'static str, Vec<u8>, usize)> {
    let red = coloured(RED);
    let png = |shapes: &str| one("", shapes, "image/png", &red);
    let plain = |shapes: &str| VsdxBuilder::new().document_type(CT_STENCIL).master(MasterSpec::new(1, "Odd").shapes(shapes)).build();
    vec![
        ("a box", plain(&shape(5, &box_cells(1.0, 1.0))), 0),
        ("a box numbered 1", plain(&shape(1, &box_cells(1.0, 1.0))), 0),
        ("a group numbered from 1", plain(&group(1, &format!("{}{}", shape(2, &box_cells(1.0, 1.0)), shape(3, &box_cells(0.5, 0.5))))), 0),
        (
            "a group numbered from 1 that names a shape it does not hold",
            plain(&group(1, &format!("{}{}", shape(2, &box_cells(1.0, 1.0)), names_none(3)))),
            0,
        ),
        ("a PNG that says its compression", png(&picture(5, "rId1")), 1),
        ("a PNG that says no compression", png(&bare_picture(5, "rId1")), 1),
        ("a picture with half of its box", png(&half_boxed_picture()), 1),
        ("a JPEG that says no compression", one("", &bare_picture(5, "rId1"), "image/jpeg", &diacraft_testkit::scenejson_media::jpeg()), 1),
        ("a TIFF that says no compression", one("", &bare_picture(5, "rId1"), "image/tiff", &solid_tiff(4, BLUE)), 1),
        ("an SVG", one("", &bare_picture(5, "rId1"), "image/svg+xml", SVG_RED), 1),
        ("a WebP", one("", &bare_picture(5, "rId1"), "image/webp", &webp_2x2()), 1),
        ("one picture twice, two groups deep", png(&group(5, &group(6, &format!("{}{}", bare_picture(7, "rId1"), bare_picture(8, "rId1"))))), 1),
        ("a master with a prompt", one(r#" Prompt="Drag it" IconSize="1" AlignName="2""#, &bare_picture(5, "rId1"), "image/png", &red), 1),
        ("an open line", plain(&open_line()), 0),
        ("a layer on its sheet", layered(), 0),
        ("formatted words", plain(&worded(r#"<cp IX="0"/>plain <cp IX="1"/>bold"#)), 0),
        ("formatted words with no mark before the first", plain(&worded(r#"plain <cp IX="1"/>bold"#)), 0),
    ]
}

/// Each master of `cases` is dropped three times, with a save as `file` and an open between: the drawing holds one master and one part for it, and one for its picture.
fn found_again_in(file: &str) {
    let mut wrong = Vec::new();
    for (what, stencil, pictures) in cases() {
        let (masters, parts) = generations(&stencil, file);
        if masters != [1, 1, 1] || parts.is_some_and(|parts| parts != (pictures, 1)) {
            wrong.push(format!("{what}: {masters:?} masters after each drop, {parts:?} media and master parts"));
        }
    }
    assert!(wrong.is_empty(), "{file}: {} are copied again:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_master_is_found_again_in_a_saved_vsdx() {
    found_again_in("out.vsdx");
}

#[test]
fn a_master_is_found_again_in_a_saved_vsdm() {
    found_again_in("out.vsdm");
}

#[test]
fn a_master_is_found_again_in_a_saved_vstx() {
    found_again_in("out.vstx");
}

/// The drawing that was saved keeps no cell and no note of a cell that the save gave the file.
#[test]
fn a_master_is_found_again_in_the_session_that_saved_it() {
    let mut wrong = Vec::new();
    for (what, stencil, _) in cases() {
        let dir = Dir::new();
        let mut s = blank_session();
        drop_odd(&mut s, &dir, &stencil);
        run(&mut s, "file.save_as", json!({"path": dir.path("out.vsdx")}));
        drop_odd(&mut s, &dir, &stencil);
        if doc(&s).masters.len() != 1 {
            wrong.push(what);
        }
        assert_eq!(check_session(&s), Ok(()), "{what}");
    }
    assert!(wrong.is_empty(), "copied again: {wrong:?}");
}

#[test]
fn a_master_is_found_again_in_a_saved_native_file() {
    found_again_in("out.diacraft");
}

#[test]
fn a_master_is_found_again_in_a_saved_odg() {
    found_again_in("out.odg");
}

/// A master with no GUID in a drawing that was never saved, with its shapes numbered from 1, and the same in its saved file, where they are numbered from 5: both are pasted into one drawing. Catches
/// a second copy there, in either order.
#[test]
fn a_master_with_no_guid_is_one_whether_it_is_pasted_from_the_drawing_or_from_its_saved_file() {
    let mut wrong = Vec::new();
    for (what, stencil, _) in cases() {
        for file in ["out.vsdx", "out.diacraft", "out.odg"] {
            let dir = Dir::new();
            let mut unsaved = blank_session();
            drop_odd(&mut unsaved, &dir, &stencil);
            let mut writer = blank_session();
            drop_odd(&mut writer, &dir, &stencil);
            run(&mut writer, "file.save_as", json!({"path": dir.path(file)}));
            let mut saved = opened(&dir.path(file));
            let copies: Vec<Vec<u8>> = [&mut unsaved, &mut saved]
                .map(|s| {
                    run(s, "edit.copy", json!({}));
                    fragment_of(s)
                })
                .to_vec();
            for order in [[0, 1, 0], [1, 0, 1]] {
                let mut s = blank_session();
                for at in order {
                    paste_from(&mut s, &copies[at]);
                }
                assert_eq!(check_session(&s), Ok(()), "{what} {file}");
                if doc(&s).masters.len() != 1 {
                    wrong.push(format!("{what}, {file}, {order:?}: {} masters", doc(&s).masters.len()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} are copied again:\n{}", wrong.len(), wrong.join("\n"));
}

/// A picture that is cut short is no reason to refuse its master: it comes as the stencil holds it, and is found again.
#[test]
fn a_picture_that_is_cut_short_comes_as_the_stencil_holds_it() {
    let dir = Dir::new();
    let cut = &coloured(RED)[..40];
    let stencil = one("", &bare_picture(5, "rId1"), "image/png", cut);
    let mut s = blank_session();
    drop_odd(&mut s, &dir, &stencil);
    let shown = doc(&s).masters.get(0).unwrap().shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.clone().unwrap();
    assert_eq!(&*shown.bytes, cut);
    assert_eq!(generations(&stencil, "out.vsdx"), (vec![1, 1, 1], Some((1, 1))));
}

/// What a save adds is all that is overlooked: a master with another icon of its own, another number of its shape or another compression is another master.
#[test]
fn a_master_that_differs_in_what_a_save_would_not_change_is_another_one() {
    let dir = Dir::new();
    let red = coloured(RED);
    let says = |compression: &str| picture(5, "rId1").replace("CompressionType=\"PNG\"", compression);
    let base = one("", &says(""), "image/png", &red);
    for (what, other) in [
        ("another compression than the bytes have", one("", &says("CompressionType=\"JPEG\""), "image/png", &red)),
        ("another shape number", one("", &picture(6, "rId1"), "image/png", &red)),
        ("another attribute", one(r#" Prompt="Other""#, &says(""), "image/png", &red)),
        ("another picture", one("", &says(""), "image/png", &coloured(BLUE))),
        (
            "another box of the picture than a save gives",
            one("", &says("").replace("<ForeignData", r#"<Cell N="ImgWidth" V="0.5" F="Width*0.5"/><ForeignData"#), "image/png", &red),
        ),
    ] {
        for order in [[&base, &other], [&other, &base]] {
            let mut s = blank_session();
            drop_odd(&mut s, &dir, order[0]);
            run(&mut s, "file.save_as", json!({"path": dir.path("two.vsdx")}));
            let mut s = opened(&dir.path("two.vsdx"));
            drop_odd(&mut s, &dir, order[1]);
            assert_eq!(doc(&s).masters.len(), 2, "{what}");
            // Each of the two is found again, whichever came first.
            for stencil in order {
                drop_odd(&mut s, &dir, stencil);
            }
            assert_eq!(doc(&s).masters.len(), 2, "{what}: dropped again");
        }
    }
}

/// The picture is found at any depth, comes once however often the master shows it, and is drawn; undo takes it away.
#[test]
fn a_picture_two_groups_deep_and_shown_twice_comes_once() {
    let dir = Dir::new();
    let deep = group(5, &group(6, &format!("{}{}", bare_picture(7, "rId1"), bare_picture(8, "rId1"))));
    let mut s = blank_session();
    let before = doc(&s).clone();
    drop_odd(&mut s, &dir, &one("", &deep, "image/png", &coloured(RED)));
    let red = ("image/png".to_owned(), coloured(RED));
    assert_eq!(master_pictures(doc(&s)), [red.clone(), red], "both shapes show it");
    assert_eq!(held(doc(&s)).len(), 1, "and the drawing holds it once");
    assert!(shows(&drawn(&mut s, &dir, "page.png"), RED));
    // The same two groups with another picture inside are another master.
    drop_odd(&mut s, &dir, &one("", &deep, "image/png", &coloured(BLUE)));
    assert_eq!((doc(&s).masters.len(), held(doc(&s)).len()), (2, 2));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

/// The file of a stencil is changed between two drops, and holds a master of the same name with another picture. With no GUID the second drop brings its own picture. A GUID names the master:
/// the drawing's own is used as it is, its picture is the one the page shows, and the answer has no note of the other one.
#[test]
fn a_stencil_file_changed_between_two_drops_brings_its_new_picture_unless_a_guid_names_the_master() {
    let of = |d: &Document| master_pictures(d).into_iter().map(|(_, bytes)| bytes).collect::<Vec<_>>();
    for (attrs, expected) in [(String::new(), vec![coloured(RED), coloured(BLUE)]), (ids(301, 401), vec![coloured(RED)])] {
        let dir = Dir::new();
        let mut s = blank_session();
        for colour in [RED, BLUE] {
            let answer = drop_odd(&mut s, &dir, &one(&attrs, &picture(5, "rId1"), "image/png", &coloured(colour)));
            assert_eq!(answer["notes"], json!([]), "{answer}");
        }
        assert_eq!(of(doc(&s)), expected, "{attrs}");
        assert_eq!(shows(&drawn(&mut s, &dir, "page.png"), BLUE), expected.len() == 2, "{attrs}: the page shows what the masters hold");
        assert_eq!(doc(&s).pages.iter().next().unwrap().shapes.len(), 2);
    }
}

/// An object that holds a picture of itself, two groups deep: the master is refused for the object, in words that name it, and no part of it arrives.
#[test]
fn an_object_deep_in_a_master_is_refused_with_its_preview() {
    let dir = Dir::new();
    let data = r#"<ForeignData ForeignType="Object" ObjectType="33280"><Rel r:id="rId2"/></ForeignData>"#;
    let object = shape_with(8, r#" Type="Foreign""#, &format!("{}{data}", box_cells(1.0, 1.0)));
    let part = format!("{DIR}/embeddings/object1.bin");
    let master = MasterSpec::new(1, "Odd")
        .shapes(&group(5, &group(6, &format!("{}{object}", picture(7, "rId1")))))
        .rel("rId1", &image(), "../media/a.png")
        .rel("rId2", &image().replace("image", "oleObject"), "../embeddings/object1.bin");
    let parts = Pkg::new()
        .part(&format!("{DIR}/media/a.png"), "image/png", coloured(RED))
        .part(&part, "application/vnd.openxmlformats-officedocument.oleObject", b"an object")
        .rel(&part, "rId1", &image(), "../media/a.png");
    let mut s = blank_session();
    open(&mut s, &dir.write("odd.vssx", &VsdxBuilder::new().document_type(CT_STENCIL).master(master).with(parts).build()));
    let before = Arc::clone(&doc(&s).pages.iter().next().unwrap().clone());
    let message = refusal(&mut s, "shape.drop", json!({"master": "Odd", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}));
    assert!(message.contains("Odd") && message.contains("an object of another program"), "{message}");
    assert!(doc(&s).masters.is_empty() && held(doc(&s)).is_empty());
    assert_eq!(doc(&s).pages.iter().next().unwrap(), &before);
}
