//! **A master that shows a picture comes out of a stencil file with it**: dropped, undone, saved in each format and read back, exported, and taken by
//! each other command that brings a master. What is no picture of the file is refused in words, and nothing outside the file is opened.
//!
//! Every stencil is built in code.

use std::net::TcpListener;
use std::sync::Arc;

use diacraft_doc::{Document, Media, Owner};
use diacraft_engine::Session;
use diacraft_engine::prefs::{MemoryStore, MyShapesName, MyShapesStore};
use diacraft_testkit::package::{DIR, MasterSpec, OD, Pkg, VsdxBuilder, shape, shape_with};
use diacraft_testkit::picture::SVG_RED;
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::io::disk::vsdx_master_pictures::{BLUE, RED, coloured, drawn, master_pictures, master_rels, shows};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

use super::stencil_open::{CT_STENCIL, box_cells, ids, master_named, open, refusal};

/// The masters of `stencil()` that a drop brings, with the colour each shows.
const PICTURED: [(&str, [u8; 3]); 4] = [("Photo", RED), ("Photo again", RED), ("Card", RED), ("Sky", BLUE)];

pub(super) fn image() -> String {
    format!("{OD}image")
}

/// The shape `id` of 1 by 1 inches whose `ForeignData` has the attributes `attrs` and names the relationship `rel`.
fn foreign(id: u32, attrs: &str, rel: &str) -> String {
    let cells = r#"<Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="1" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/><Cell N="FillPattern" V="0"/><Cell N="LinePattern" V="0"/>"#;
    let data = format!(r#"<ForeignData {attrs}><Rel r:id="{rel}"/></ForeignData>"#);
    shape_with(id, r#" Type="Foreign""#, &format!("{}{cells}{data}", box_cells(1.0, 1.0)))
}

pub(super) fn picture(id: u32, rel: &str) -> String {
    foreign(id, r#"ForeignType="Bitmap" CompressionType="PNG""#, rel)
}

/// A stencil: `Photo`, `Photo again` and the group `Card` show one red picture, and `Sky` shows a blue one. The group's own box is behind its members (`DisplayMode` 1): in front it
/// would hide the picture.
pub(super) fn stencil() -> Vec<u8> {
    let card = shape_with(
        5,
        r#" Type="Group""#,
        &format!(r#"{}<Cell N="DisplayMode" V="1"/><Shapes>{}{}</Shapes>"#, box_cells(2.0, 1.0), picture(6, "rId4"), shape(7, &box_cells(0.5, 0.5))),
    );
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(MasterSpec::new(1, "Photo").attrs(&ids(301, 401)).shapes(&picture(5, "rId1")).rel("rId1", &image(), "../media/red.png"))
        .master(MasterSpec::new(2, "Photo again").attrs(&ids(302, 402)).shapes(&picture(5, "rId7")).rel("rId7", &image(), "../media/red.png"))
        .master(MasterSpec::new(3, "Card").attrs(&ids(303, 403)).shapes(&card).rel("rId4", &image(), "../media/red.png"))
        .master(MasterSpec::new(4, "Sky").attrs(&ids(304, 404)).shapes(&picture(5, "rId1")).rel("rId1", &image(), "../media/blue.png"))
        .with(Pkg::new().part(&format!("{DIR}/media/red.png"), "image/png", coloured(RED)).part(
            &format!("{DIR}/media/blue.png"),
            "image/png",
            coloured(BLUE),
        ))
        .build()
}

/// A session with a blank drawing and `bytes` open as the stencil `file-1`.
fn with(dir: &Dir, bytes: &[u8]) -> Session {
    let mut s = blank_session();
    assert_eq!(open(&mut s, &dir.write("photos.vssx", bytes))["id"], "file-1");
    s
}

/// A stencil of one master, `Odd`, that holds `shapes`, with the relationships `rels` and the parts of `more`.
fn odd(shapes: &str, rels: &[(&str, &str, &str)], more: Pkg) -> Vec<u8> {
    let master =
        rels.iter().fold(MasterSpec::new(1, "Odd").shapes(shapes), |master, (id, kind, target)| master.rel(id, &format!("{OD}{kind}"), target));
    VsdxBuilder::new().document_type(CT_STENCIL).master(master).with(more).build()
}

/// Drops `master` of the stencil `file-1` on the first page, whose id an `.odg` numbers from 0.
fn drop_master(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = doc(s).pages.iter().next().unwrap().id;
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": "file-1", "page": page, "x": x, "y": y})))
}

/// Whether `master` of the stencil `file-1` shows `colour` when it is the one shape of the page. The drawing is as it was after.
fn alone_shows(s: &mut Session, dir: &Dir, master: &str, colour: [u8; 3]) -> bool {
    assert!(!shows(&drawn(s, dir, "empty.png"), colour), "nothing of the page shows it before");
    drop_master(s, master, 4.0, 4.0);
    let shown = shows(&drawn(s, dir, "alone.png"), colour);
    run(s, "edit.undo", json!({}));
    shown
}

/// The pictures of the drawing's masters, each allocation once.
pub(super) fn held(d: &Document) -> Vec<Arc<Media>> {
    let mut out: Vec<Arc<Media>> = Vec::new();
    for master in d.masters.iter() {
        let mut lists = vec![&master.shapes];
        while let Some(list) = lists.pop() {
            for shape in list.iter() {
                if let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref())
                    && !out.iter().any(|held| Arc::ptr_eq(held, media))
                {
                    out.push(Arc::clone(media));
                }
                lists.push(&shape.children);
            }
        }
    }
    out
}

/// What the masters of `PICTURED` show, as `master_pictures` gives it.
fn expected() -> Vec<(String, Vec<u8>)> {
    PICTURED.iter().map(|(_, colour)| ("image/png".to_owned(), coloured(*colour))).collect()
}

/// The names of the media parts of a package.
fn media_parts(bytes: &[u8]) -> Vec<String> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    package.parts().filter(|name| name.contains("/media/")).map(str::to_owned).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------- a drop

#[test]
fn masters_of_one_picture_bring_it_once_and_the_page_shows_it() {
    let dir = Dir::new();
    let mut s = with(&dir, &stencil());
    for (name, colour) in PICTURED {
        assert!(alone_shows(&mut s, &dir, name, colour), "{name}: the page shows the picture");
    }
    for (at, (name, _)) in PICTURED.iter().enumerate() {
        drop_master(&mut s, name, 1.5 + at as f64 * 1.5, 3.0);
    }
    assert_eq!(master_pictures(doc(&s)), expected());
    let held = held(doc(&s));
    assert_eq!(held.len(), 2, "one red picture for three masters, and a blue one");
    assert!(held.iter().all(|media| media.part.starts_with("media/image") && media.part.ends_with(".png")), "{held:?}");
    // The same master again adds nothing.
    let before = doc(&s).masters.len();
    drop_master(&mut s, "Photo", 3.0, 6.0);
    assert_eq!(doc(&s).masters.len(), before);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn undo_takes_the_master_and_its_picture_away_and_redo_brings_them_back() {
    let dir = Dir::new();
    let mut s = with(&dir, &stencil());
    let before = doc(&s).clone();
    drop_master(&mut s, "Photo", 3.0, 3.0);
    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "no master and no picture is left");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
    assert!(shows(&drawn(&mut s, &dir, "page.png"), RED));
}

/// The step that takes two masters of one picture away holds the picture for both, and is charged its bytes once.
#[test]
fn the_history_is_charged_a_picture_of_two_masters_once() {
    const BYTES: usize = 3_000_000;
    let dir = Dir::new();
    let mut png = coloured(RED);
    png.resize(BYTES, 0);
    let master = |id: u32, name: &str| {
        MasterSpec::new(id, name).attrs(&ids(300 + id, 400 + id)).shapes(&picture(5, "rId1")).rel("rId1", &image(), "../media/red.png")
    };
    let bytes = VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(master(1, "Photo"))
        .master(master(2, "Photo again"))
        .with(Pkg::new().part(&format!("{DIR}/media/red.png"), "image/png", png))
        .pkg()
        .stored()
        .build();
    let mut s = with(&dir, &bytes);
    run(&mut s, "master.copy_to", json!({"from": "file-1", "masters": ["Photo", "Photo again"], "stencil": "document"}));
    assert_eq!(held(doc(&s)).len(), 1);
    run(&mut s, "edit.undo", json!({}));
    let charged = s.history().unwrap().redo_bytes();
    assert!((BYTES as u64..BYTES as u64 * 3 / 2).contains(&charged), "the step to do again is charged {charged} bytes for one picture of {BYTES}");
    run(&mut s, "edit.redo", json!({}));
    let before = s.history().unwrap().undo_bytes();
    run(&mut s, "master.delete", json!({"stencil": "document", "masters": ["Photo", "Photo again"]}));
    let charged = s.history().unwrap().undo_bytes() - before;
    assert!((BYTES as u64..BYTES as u64 * 3 / 2).contains(&charged), "the step to undo is charged {charged} bytes for one picture of {BYTES}");
}

// ------------------------------------------------------------------------------------------------------------------ saves and exports

#[test]
fn each_format_keeps_the_pictures_on_the_masters_and_the_page_is_drawn_as_it_was() {
    for file in ["out.vsdx", "out.odg", "out.diacraft"] {
        let dir = Dir::new();
        let mut s = with(&dir, &stencil());
        for (at, (name, _)) in PICTURED.iter().enumerate() {
            drop_master(&mut s, name, 1.5 + at as f64 * 1.5, 3.0);
        }
        let before = drawn(&mut s, &dir, "before.png");
        run(&mut s, "file.save_as", json!({"path": dir.path(file)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(file)}));
        assert_eq!(master_pictures(doc(&back)), expected(), "{file}");
        let after = drawn(&mut back, &dir, "after.png");
        assert!(shows(&after, RED) && shows(&after, BLUE), "{file}: the shapes show the pictures");
        // An .odg file keeps its lengths in centimetres, so the edge of a picture can fall on another share of a pixel.
        assert!(after == before || file == "out.odg", "{file}: the page is drawn as before");
        assert_eq!(check_session(&back), Ok(()), "{file}");
        // The masters of the file that was read are the stencil's: a drop adds nothing.
        run(&mut back, "stencil.open", json!({"path": dir.path("photos.vssx")}));
        for (name, _) in PICTURED {
            drop_master(&mut back, name, 4.0, 6.0);
        }
        assert_eq!(doc(&back).masters.len(), PICTURED.len(), "{file}");
    }
}

#[test]
fn a_new_vsdx_file_and_a_save_into_an_opened_one_hold_one_part_for_one_picture() {
    let dir = Dir::new();
    let mut s = with(&dir, &stencil());
    drop_master(&mut s, "Photo", 3.0, 3.0);
    run(&mut s, "file.save_as", json!({"path": dir.path("drawing.vsdx")}));
    assert_eq!(media_parts(&dir.read("drawing.vsdx")).len(), 1);
    // The file is open now, and the next save is into it.
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("drawing.vsdx")}));
    run(&mut s, "stencil.open", json!({"path": dir.path("photos.vssx")}));
    drop_master(&mut s, "Photo again", 5.0, 3.0);
    drop_master(&mut s, "Sky", 7.0, 3.0);
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!((&saved["checked"]["done"], &saved["checked"]["classes"]), (&json!(true), &json!([])), "{saved}");
    let bytes = dir.read("drawing.vsdx");
    assert_eq!(media_parts(&bytes).len(), 2, "red and blue: {:?}", media_parts(&bytes));
    let red = || Some(coloured(RED));
    assert_eq!(master_rels(&bytes), [red(), red(), Some(coloured(BLUE))]);
}

#[test]
fn a_stencil_of_each_format_takes_the_masters_and_gives_them_back() {
    for file in ["mine.vssx", "mine.diacraft-stencil"] {
        let dir = Dir::new();
        let mut s = with(&dir, &stencil());
        let mine = run(&mut s, "stencil.new", json!({}))["id"].as_str().unwrap().to_owned();
        let names: Vec<&str> = PICTURED.iter().map(|(name, _)| *name).collect();
        run(&mut s, "master.copy_to", json!({"from": "file-1", "masters": names, "stencil": mine}));
        run(&mut s, "stencil.save_as", json!({"stencil": mine, "path": dir.path(file)}));
        let mut back = blank_session();
        assert_eq!(open(&mut back, &dir.path(file))["id"], "file-1");
        for (name, colour) in PICTURED {
            assert!(alone_shows(&mut back, &dir, name, colour), "{file}: {name}");
        }
        for (name, _) in PICTURED {
            drop_master(&mut back, name, 4.0, 4.0);
        }
        assert_eq!(master_pictures(doc(&back)), expected(), "{file}");
        assert_eq!(held(doc(&back)).len(), 2, "{file}");
    }
}

#[test]
fn an_export_to_svg_and_pdf_holds_the_picture() {
    let dir = Dir::new();
    let mut s = with(&dir, &stencil());
    drop_master(&mut s, "Photo", 3.0, 3.0);
    for (file, mark) in [("page.svg", &b"<image"[..]), ("page.pdf", &b"/Image"[..])] {
        let made = run(&mut s, "file.export", json!({"path": dir.path(file)}));
        assert_eq!(made["skipped"], json!([]), "{file}: {made}");
        let bytes = dir.read(file);
        assert!(bytes.windows(mark.len()).any(|w| w == mark), "{file} holds a picture");
    }
}

/// A stencil that DiaCraft writes keeps an SVG beside the PNG that stands for it. The drop takes both, and the drawing's file gives the SVG back.
#[test]
fn an_svg_picture_comes_with_the_png_that_stands_for_it() {
    let dir = Dir::new();
    let mut maker = blank_session();
    let svg = dir.write("badge.svg", SVG_RED);
    let shape = id_of(&run(&mut maker, "insert.picture", json!({"path": svg, "page": 1})));
    let mine = run(&mut maker, "stencil.new", json!({}))["id"].as_str().unwrap().to_owned();
    run(&mut maker, "master.from_shapes", json!({"stencil": mine, "page": 1, "shapes": [shape], "name": "Badge"}));
    run(&mut maker, "stencil.save_as", json!({"stencil": mine, "path": dir.path("badges.vssx")}));
    let mut s = blank_session();
    assert_eq!(open(&mut s, &dir.path("badges.vssx"))["id"], "file-1");
    drop_master(&mut s, "Badge", 3.0, 3.0);
    let pictures = held(doc(&s));
    assert_eq!(pictures.iter().map(|media| media.bytes.to_vec()).collect::<Vec<_>>(), [SVG_RED.to_vec()]);
    assert!(doc(&s).stand_ins.png(&pictures[0]).is_some(), "the drawing has a PNG for it");
    assert!(shows(&drawn(&mut s, &dir, "page.png"), [255, 0, 0]));
    run(&mut s, "file.save_as", json!({"path": dir.path("out.vsdx")}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("out.vsdx")}));
    let bytes: Vec<Vec<u8>> = master_pictures(doc(&back)).into_iter().map(|(_, bytes)| bytes).collect();
    assert_eq!(bytes, [SVG_RED.to_vec()], "the original comes back");
}

// ---------------------------------------------------------------------------------------------------------------- what else brings a master

#[test]
fn every_command_that_brings_a_master_brings_its_picture() {
    let dir = Dir::new();
    let red = || vec![("image/png".to_owned(), coloured(RED))];
    // AutoConnect.
    let mut s = with(&dir, &stencil());
    let from = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right", "master": "Photo", "stencil": "file-1"}));
    assert_eq!(master_pictures(doc(&s)), red(), "AutoConnect");
    // Change Shape, and a copy of the instance it makes.
    let mut s = with(&dir, &stencil());
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let changed = run(&mut s, "shape.change", json!({"ids": [id], "master": "Photo", "stencil": "file-1"}));
    assert_eq!(master_pictures(doc(&s)), red(), "Change Shape");
    assert!(shows(&drawn(&mut s, &dir, "changed.png"), RED));
    let now = u32::try_from(changed["changed"][0].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.duplicate", json!({"ids": [now]}));
    assert_eq!((doc(&s).page(1).unwrap().shapes.len(), held(doc(&s)).len()), (2, 1), "Duplicate");
    // A copy of the master, pasted on the page and into the Document Stencil.
    let mut s = with(&dir, &stencil());
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Photo", "stencil": "file-1"}], "page": 1}));
    let pasted = run(&mut s, "edit.paste", json!({"page": 1}));
    assert_eq!(master_pictures(doc(&s)), red(), "Copy and Paste: {pasted}");
    let mut s = with(&dir, &stencil());
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Photo", "stencil": "file-1"}], "page": 1}));
    run(&mut s, "master.paste", json!({"stencil": "document"}));
    assert_eq!(master_pictures(doc(&s)), red(), "a paste into the Document Stencil");
}

#[test]
fn my_shapes_takes_a_master_with_its_picture() {
    let dir = Dir::new();
    let mut s = with(&dir, &stencil());
    let store = Arc::new(MemoryStore::new());
    s.set_my_shapes_store(store.clone());
    run(&mut s, "master.add_to_my_shapes", json!({"stencil": "file-1", "masters": ["Photo", "Card"], "to": {"new": "Mine.vssx"}}));
    let bytes = store.read(&MyShapesName::parse("Mine.vssx").unwrap(), u64::MAX).unwrap().unwrap();
    assert_eq!(media_parts(&bytes).len(), 1, "one part for one picture");
    let other = Dir::new();
    let mut back = with(&other, &bytes);
    drop_master(&mut back, "Card", 3.0, 3.0);
    assert_eq!(master_pictures(doc(&back)), [("image/png".to_owned(), coloured(RED))]);
}

// ---------------------------------------------------------------------------------------------------- pictures of kinds no drawing format of its own has

/// A stencil of another program whose master `Odd` shows the SVG `svg`.
pub(super) fn vector_stencil(svg: &[u8]) -> Vec<u8> {
    let part = Pkg::new().part(&format!("{DIR}/media/a.svg"), "image/svg+xml", svg);
    odd(&foreign(5, r#"ForeignType="Bitmap""#, "rId1"), &[("rId1", "image", "../media/a.svg")], part)
}

#[test]
fn an_svg_part_of_another_program_drops_and_is_drawn() {
    let dir = Dir::new();
    let mut s = with(&dir, &vector_stencil(SVG_RED));
    drop_master(&mut s, "Odd", 3.0, 3.0);
    let pictures = held(doc(&s));
    assert_eq!(pictures.iter().map(|media| media.bytes.to_vec()).collect::<Vec<_>>(), [SVG_RED.to_vec()]);
    assert!(doc(&s).stand_ins.png(&pictures[0]).is_some(), "the drawing has a PNG for it");
    assert!(shows(&drawn(&mut s, &dir, "page.png"), [255, 0, 0]));
}

/// A master holds the picture and the instance shows it: a paste into another drawing brings the master with the PNG that stands for it, and shows it at once.
#[test]
fn a_paste_of_an_instance_whose_master_holds_an_svg_shows_its_png_at_once() {
    let dir = Dir::new();
    let mut s = with(&dir, &vector_stencil(SVG_RED));
    let id = drop_master(&mut s, "Odd", 3.0, 3.0);
    run(&mut s, "edit.copy", json!({"ids": [id]}));
    let bytes = fragment_of(&s);
    let mut other = blank_session();
    paste_from(&mut other, &bytes);
    let pictures = held(doc(&other));
    assert!(doc(&other).stand_ins.png(&pictures[0]).is_some(), "the other drawing has a PNG for it");
    assert!(shows(&drawn(&mut other, &dir, "pasted.png"), [255, 0, 0]));
}

/// Two masters with one name, the same cells and no GUID are told apart by the pictures they show.
#[test]
fn the_same_name_with_another_picture_is_another_master() {
    let dir = Dir::new();
    let file = |colour: [u8; 3]| {
        odd(
            &picture(5, "rId1"),
            &[("rId1", "image", "../media/a.png")],
            Pkg::new().part(&format!("{DIR}/media/a.png"), "image/png", coloured(colour)),
        )
    };
    let mut s = with(&dir, &file(RED));
    for (name, colour) in [("same.vssx", RED), ("other.vssx", BLUE)] {
        open(&mut s, &dir.write(name, &file(colour)));
    }
    for (stencil, masters) in [("file-1", 1), ("file-2", 1), ("file-3", 2), ("file-1", 2), ("file-3", 2)] {
        run(&mut s, "shape.drop", json!({"master": "Odd", "stencil": stencil, "page": 1, "x": 3.0, "y": 3.0}));
        assert_eq!(doc(&s).masters.len(), masters, "after a drop from {stencil}");
    }
    let shows: Vec<Vec<u8>> = master_pictures(doc(&s)).into_iter().map(|(_, bytes)| bytes).collect();
    assert_eq!(shows, [coloured(RED), coloured(BLUE)]);
}

// --------------------------------------------------------------------------------------------------------------------------- refusals

#[test]
fn a_master_with_an_object_is_refused_for_the_object_and_nothing_is_changed() {
    let dir = Dir::new();
    let parts = || {
        Pkg::new().part(&format!("{DIR}/media/a.png"), "image/png", coloured(RED)).part(
            &format!("{DIR}/embeddings/object1.bin"),
            "application/vnd.openxmlformats-officedocument.oleObject",
            b"an object",
        )
    };
    let embedded = foreign(6, r#"ForeignType="Object" ObjectType="33280""#, "rId2");
    let control = foreign(6, r#"ForeignType="Object" ObjectType="33792""#, "rId2");
    for (shapes, kind, words) in [
        (embedded.clone(), "oleObject", "an object of another program"),
        (format!("{}{embedded}", picture(5, "rId1")), "oleObject", "an object of another program"),
        (control, "control", "a control"),
    ] {
        let mut s = with(&dir, &odd(&shapes, &[("rId1", "image", "../media/a.png"), ("rId2", kind, "../embeddings/object1.bin")], parts()));
        let message = refusal(&mut s, "shape.drop", json!({"master": "Odd", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}));
        assert!(message.contains(words) && message.contains("Odd") && !message.contains("picture"), "{message}");
    }
}

#[test]
fn a_picture_at_a_web_address_is_refused_and_nothing_is_fetched() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/a.png", listener.local_addr().unwrap());
    let dir = Dir::new();
    let outside = Pkg::new().rel_external(&format!("{DIR}/masters/master1.xml"), "rId1", &image(), &url);
    let mut s = with(&dir, &odd(&picture(5, "rId1"), &[], outside));
    let message = refusal(&mut s, "shape.drop", json!({"master": "Odd", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0}));
    assert!(message.contains("kept outside the stencil's file") && message.contains("does not fetch"), "{message}");
    assert_eq!(listener.accept().map(|_| ()).unwrap_err().kind(), std::io::ErrorKind::WouldBlock, "nobody asked for it");
}

#[test]
fn a_part_that_is_missing_or_no_picture_and_a_picture_over_the_limit_are_refused() {
    let dir = Dir::new();
    let drop = json!({"master": "Odd", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0});
    let mut s = with(&dir, &odd(&picture(5, "rId1"), &[("rId1", "image", "../media/none.png")], Pkg::new()));
    let message = refusal(&mut s, "shape.drop", drop.clone());
    assert!(message.contains("missing from the stencil's file"), "{message}");
    let chart = Pkg::new().part(&format!("{DIR}/charts/chart1.xml"), "application/xml", b"<chart/>");
    let mut s = with(&dir, &odd(&picture(5, "rId1"), &[("rId1", "chart", "../charts/chart1.xml")], chart));
    let message = refusal(&mut s, "shape.drop", drop.clone());
    assert!(message.contains("no picture"), "{message}");
    // A picture that says it has 60,000 by 60,000 pixels.
    let mut wide = coloured(RED);
    wide[16..20].copy_from_slice(&60_000_u32.to_be_bytes());
    wide[20..24].copy_from_slice(&60_000_u32.to_be_bytes());
    let wide = Pkg::new().part(&format!("{DIR}/media/a.png"), "image/png", wide);
    let mut s = with(&dir, &odd(&picture(5, "rId1"), &[("rId1", "image", "../media/a.png")], wide));
    let message = refusal(&mut s, "shape.drop", drop);
    assert!(message.contains("60000 by 60000 pixels"), "{message}");
}

/// A drawing with no room left for the picture is as it was, and says how much a drawing holds.
#[test]
fn a_drop_past_what_a_drawing_holds_of_pictures_changes_nothing() {
    const PIECE: usize = 1024 * 1024;
    let dir = Dir::new();
    let mut s = with(&dir, &stencil());
    let bytes: Arc<[u8]> = Arc::from(vec![7_u8; PIECE]);
    // 512 pictures that share their bytes: the drawing counts each, and the test holds one.
    let base = crate::draw::pictures::pictures::real_png(1, 1);
    let picture = dir.write("dot.png", &base);
    let id = id_of(&run(&mut s, "insert.picture", json!({"path": picture, "page": 1})));
    s.edit("test: a drawing full of pictures", |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let first = (**d.shape(&at).unwrap()).clone();
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        for n in 0..512_u32 {
            let mut shape = first.clone();
            shape.id = id + 1 + n;
            let mut foreign = (**shape.foreign.as_ref().unwrap()).clone();
            foreign.picture = Some(Arc::new(Media {
                part: Arc::from(format!("media/full{n}.png").as_str()),
                content_type: Arc::from("image/png"),
                bytes: Arc::clone(&bytes),
            }));
            shape.foreign = Some(Arc::new(foreign));
            page.shapes.push(Arc::new(shape));
        }
        Ok(())
    })
    .unwrap();
    let before = snapshot(&s);
    let refused: Value = json!({"master": "Photo", "stencil": "file-1", "page": 1, "x": 3.0, "y": 3.0});
    let message = s.execute("shape.drop", &refused).unwrap_err().to_string();
    assert!(message.contains("512 MiB") && message.contains("Photo"), "{message}");
    // Not `assert_eq!`: a failure would print 512 MiB of bytes.
    assert!(snapshot(&s) == before, "the drawing is as it was");
    assert!(master_named(doc(&s), "Photo").is_none());
}
