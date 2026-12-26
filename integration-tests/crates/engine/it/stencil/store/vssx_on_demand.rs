//! **An open `.vssx` keeps its file and no master**: each master is read once for the listing and let go, and is read again when a drop, a tile or an icon
//! asks for it. What is listed, found, drawn and refused is what a whole read of the file gives.
//!
//! Every stencil is built in code.

use std::sync::Arc;

use diacraft_engine::memory::Budget;
use diacraft_engine::stencil::OpenedStencil;
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::{DIR, MasterSpec, Pkg, VsdxBuilder, typical_shape};
use diacraft_testkit::picture::SVG_RED;
use diacraft_vsdx::{Limits, ReadReport};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::io::disk::vsdx_master_pictures::{coloured, shows};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

use super::stencil_open::{CT_STENCIL, open, stencil_bytes};
use super::stencil_patterns::{framed_stencil, own_ids, styled_stencil};
use super::stencil_pictures::{held, image, picture, stencil, vector_stencil};

/// The colour of the picture that the master `id` of [`pictured`] shows.
fn colour_of(id: u32) -> [u8; 3] {
    let part = u8::try_from(id % 251).unwrap();
    [part, 255 - part, 90]
}

/// A stencil of `n` masters, `Picture 1` and on, each with a picture of its own. `more` zeros follow the end of each picture: they are bytes of the picture in the memory, and next to none
/// in the file.
fn pictured(n: u32, more: usize) -> Vec<u8> {
    let mut masters = VsdxBuilder::new().document_type(CT_STENCIL);
    let mut parts = Pkg::new();
    for id in 1..=n {
        let row = MasterSpec::new(id, &format!("Picture {id}")).attrs(&own_ids(id, 10_000 + id));
        masters = masters.master(row.shapes(&picture(5, "rId1")).rel("rId1", &image(), &format!("../media/i{id}.png")));
        let mut bytes = coloured(colour_of(id));
        bytes.resize(bytes.len() + more, 0);
        parts = parts.part(&format!("{DIR}/media/i{id}.png"), "image/png", bytes);
    }
    masters.with(parts).build()
}

/// A stencil of `n` masters of one shape of a diagram each.
fn typical(n: u32) -> Vec<u8> {
    let masters = (1..=n).map(|id| MasterSpec::new(id, &format!("Box {id}")).attrs(&own_ids(id, 10_000 + id)).shapes(&typical_shape(id)));
    masters.fold(VsdxBuilder::new().document_type(CT_STENCIL), VsdxBuilder::master).build()
}

/// What a whole read of `bytes` says.
fn whole_read(bytes: &[u8]) -> ReadReport {
    diacraft_vsdx::read(bytes, &Limits::default()).unwrap().1
}

/// A session with a blank drawing and `bytes` open as the stencil `file-1`, and the stencil.
fn with(dir: &Dir, name: &str, bytes: &[u8]) -> (Session, Arc<OpenedStencil>) {
    let mut s = blank_session();
    assert_eq!(open(&mut s, &dir.write(name, bytes))["id"], "file-1");
    let stencil = Arc::clone(s.stencils().get("file-1").unwrap());
    (s, stencil)
}

fn drop_master(s: &mut Session, master: &str) -> Value {
    run(s, "shape.drop", json!({"master": master, "stencil": "file-1", "page": 1, "x": 4.0, "y": 4.0}))
}

/// The first page drawn as a PNG, and what the drawing of it says was left out.
fn drawn(s: &mut Session, dir: &Dir, name: &str) -> (Value, Vec<u8>) {
    let made = run(s, "file.export", json!({"path": dir.path(name)}));
    (made["skipped"].clone(), dir.read(name))
}

/// What `stencil.list` says of the masters of `file-1`.
fn listed(s: &mut Session) -> [Value; 4] {
    let list = run(s, "stencil.list", json!({}));
    let stencil = list["stencils"].as_array().unwrap().iter().find(|one| one["id"] == "file-1").unwrap();
    ["name", "masters", "masters_total", "masters_ignored"].map(|key| stencil[key].clone())
}

/// The bytes that `stencil.save_as` writes a copy of the stencil `bytes` as: DiaCraft's own `.vssx`, with the PNG that stands for a picture other programs do not draw.
fn saved_again(dir: &Dir, bytes: &[u8]) -> Vec<u8> {
    let (mut s, _) = with(dir, "first.vssx", bytes);
    run(&mut s, "stencil.save_as", json!({"stencil": "file-1", "path": dir.path("saved.vssx")}));
    dir.read("saved.vssx")
}

// ------------------------------------------------------------------------------------------------------------------------------- what is held

#[test]
fn a_stencil_of_pictures_holds_no_master_after_the_open_and_a_drop_reads_the_one_it_takes() {
    let dir = Dir::new();
    let bytes = pictured(200, 60_000);
    let (mut s, stencil) = with(&dir, "photos.vssx", &bytes);
    assert_eq!(stencil.masters_inflated(), 200, "the open read each master once, for the listing");
    let before = stencil.memory_bytes();
    let model = whole_read(&bytes).stats.memory_bytes;
    assert!(before < model / 4, "no master is held: {before} bytes, and the whole model is {model}");

    // A listing, a search and the question for an icon that no master has read none.
    listed(&mut s);
    let found = run(&mut s, "stencil.search", json!({"text": "picture 7"}));
    assert!(found["results"].as_array().unwrap().iter().any(|group| group["id"] == "file-1"), "{found}");
    assert!(s.execute("stencil.icon", &json!({"stencil": "file-1", "master": "7"})).unwrap_err().to_string().contains("has no icon"));
    assert_eq!((stencil.masters_inflated(), stencil.memory_bytes()), (200, before));

    drop_master(&mut s, "Picture 7");
    assert_eq!(stencil.masters_inflated(), 201, "a drop reads the master it takes");
    assert!(stencil.memory_bytes() > before + 60_000, "and the master kept is counted, its picture with it: {}", stencil.memory_bytes());
    assert!(shows(&drawn(&mut s, &dir, "page.png").1, colour_of(7)));
    let kept = stencil.memory_bytes();
    drop_master(&mut s, "Picture 7");
    assert_eq!((stencil.masters_inflated(), stencil.memory_bytes()), (201, kept), "the second drop of the same master reads none");
    assert_eq!(doc(&s).masters.len(), 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ten_stencils_of_pictures_are_open_where_three_whole_models_fill_the_room() {
    let dir = Dir::new();
    let bytes = pictured(200, 60_000);
    let stats = whole_read(&bytes).stats;
    let model = stats.memory_bytes;
    // What a whole read takes while it runs: the file, the package inflated, the most the model and its trees were, and what a read keeps for a list that grows.
    let read = stats.file_bytes + stats.uncompressed_bytes + stats.memory_peak + diacraft_vsdx::cost::GROWTH_BYTES;
    // Room to read a third beside two that are held whole, and not a fourth beside three.
    let left = read + 2 * model + model / 2;
    let budget = Budget::private();
    let mut s = Session::with_budget(budget.clone());
    let others = budget.hold(diacraft_vsdx::MAX_MEMORY - budget.held() - left);
    for n in 1..=10 {
        open(&mut s, &dir.write(&format!("photos-{n}.vssx"), &bytes));
    }
    assert_eq!(s.stencils().len(), 10);
    assert!(s.stencils().memory_bytes() < 3 * model, "ten hold less than three whole: {} and {model} each", s.stencils().memory_bytes());
    drop(others);
}

/// The bytes that a stencil of 500 masters holds, kept as its file and read whole: printed for the record (`--no-capture`).
#[test]
fn a_stencil_of_500_masters_holds_its_file_and_its_listing() {
    let dir = Dir::new();
    let bytes = typical(500);
    let (_s, stencil) = with(&dir, "boxes.vssx", &bytes);
    let model = whole_read(&bytes).stats.memory_bytes;
    println!("MEASURE masters=500 file={} held={} whole_model={model}", bytes.len(), stencil.memory_bytes());
    assert_eq!(stencil.masters_inflated(), 500);
    assert!(stencil.memory_bytes() >= bytes.len() as u64, "the file is held");
    assert!(stencil.memory_bytes() < model / 2, "{} and {model}", stencil.memory_bytes());
}

#[test]
fn a_stencil_whose_file_is_deleted_after_the_open_still_drops() {
    let dir = Dir::new();
    let bytes = pictured(3, 0);
    let (mut s, stencil) = with(&dir, "photos.vssx", &bytes);
    std::fs::remove_file(dir.path("photos.vssx")).unwrap();
    drop_master(&mut s, "Picture 2");
    assert_eq!(stencil.masters_inflated(), 4);
    assert!(shows(&drawn(&mut s, &dir, "page.png").1, colour_of(2)));
}

// ----------------------------------------------------------------------------------------------------------------------- as a whole read has it

/// The made stencils that a read of one master at a time is held to a whole read of: styles, colours and faces, a line, pictures one or more masters show, a group, patterns named by
/// `USE()` in a shape and in a style, a picture drawn from a PNG that stands for it, and the same as DiaCraft writes it.
fn made(dir: &Dir) -> Vec<(&'static str, Vec<u8>)> {
    let vector = vector_stencil(SVG_RED);
    let saved = saved_again(dir, &vector);
    vec![
        ("shapes", stencil_bytes()),
        ("pictures", stencil()),
        ("patterns", framed_stencil()),
        ("a pattern of a style", styled_stencil()),
        ("a vector picture", vector),
        ("a vector picture saved by DiaCraft", saved),
        ("many pictures", pictured(12, 0)),
    ]
}

/// The PNGs that stand for the pictures of the drawing's masters, and whether each came from a file.
fn stand_ins(s: &Session) -> Vec<Option<(Vec<u8>, bool)>> {
    let doc = doc(s);
    held(doc).iter().map(|media| doc.stand_ins.png(media).map(|png| (png.bytes.to_vec(), doc.stand_ins.from_file(media)))).collect()
}

#[test]
fn every_made_stencil_is_listed_found_dropped_and_drawn_as_a_whole_read_of_it_is() {
    // Each picture of a page reads the machine's faces again where none are shared.
    crate::share_the_bundled_faces();
    let dir = Dir::new();
    for (what, bytes) in made(&dir) {
        let path = dir.write("made.vssx", &bytes);
        let mut s = blank_session();
        let opened = open(&mut s, &path);
        // A stencil open for editing is the whole document of its file.
        let mut whole = blank_session();
        open(&mut whole, &path);
        run(&mut whole, "stencil.edit", json!({"stencil": "file-1"}));
        assert_eq!(whole.stencils().get("file-1").unwrap().masters_inflated(), 0, "{what}: the whole model");

        // What the open says of the file.
        let report = whole_read(&bytes);
        let warnings: Vec<&String> = report.warnings.iter().take(20).collect();
        assert_eq!(opened["file"]["warnings"], json!(warnings), "{what}");
        assert_eq!(opened["file"]["warning_count"], json!(report.warning_counts.values().sum::<u64>()), "{what}");
        assert_eq!(opened["file"]["skipped_count"], json!(report.skipped_counts.values().sum::<u64>()), "{what}");

        let masters = listed(&mut s);
        assert_eq!(masters, listed(&mut whole), "{what}");
        for word in ["picture", "bricks", "decision", "odd"] {
            let query = json!({"text": word, "mode": "any"});
            assert_eq!(run(&mut s, "stencil.search", query.clone()), run(&mut whole, "stencil.search", query), "{what}: {word}");
        }
        for master in masters[1].as_array().unwrap() {
            let id = master["id"].as_str().unwrap();
            let dropped = drop_master(&mut s, id);
            assert_eq!(dropped, drop_master(&mut whole, id), "{what}: {master}");
            assert!(doc(&s).masters == doc(&whole).masters && doc(&s).styles == doc(&whole).styles, "{what}: {master}: what was brought differs");
            assert!(doc(&s).colors == doc(&whole).colors && doc(&s).fonts == doc(&whole).fonts, "{what}: {master}: the colours or the faces differ");
            assert_eq!(stand_ins(&s), stand_ins(&whole), "{what}: {master}");
            assert!(drawn(&mut s, &dir, "one.png") == drawn(&mut whole, &dir, "whole.png"), "{what}: {master}: the pixels differ");
            for session in [&mut s, &mut whole] {
                run(session, "edit.undo", json!({}));
            }
        }
    }
}

// ----------------------------------------------------------------------------------------------------------------------------------- damage

/// `bytes` with one byte of the deflated data of the part `name` changed, so that its checksum does not hold.
fn damaged(bytes: &[u8], name: &str) -> Vec<u8> {
    let name = name.trim_start_matches('/').as_bytes();
    let mut out = bytes.to_vec();
    // The local header is 30 bytes, then the name, then the data: the archives made here have no extra field.
    let at = (30..out.len() - name.len()).find(|&at| out[at..].starts_with(name) && out[at - 30..].starts_with(b"PK\x03\x04")).unwrap();
    out[at + name.len() + 12] ^= 0x55;
    out
}

#[test]
fn a_stencil_damaged_in_the_middle_is_refused_at_the_open_in_the_words_of_a_whole_read() {
    let dir = Dir::new();
    let bytes = pictured(200, 0);
    for part in ["masters/master100.xml", "media/i150.png"] {
        let path = dir.write("damaged.vssx", &damaged(&bytes, &format!("{DIR}/{part}")));
        let refused = |command: &str| {
            let mut s = blank_session();
            let error = s.execute(command, &json!({"path": path})).unwrap_err();
            assert!(s.stencils().get("file-1").is_none(), "{part}: no stencil is open");
            match error {
                EngineError::CannotOpen { problem, msg, .. } => (problem, msg),
                other => panic!("{part}: {other}"),
            }
        };
        let said = refused("stencil.open");
        // `file.open` reads the file whole.
        assert_eq!(said, refused("file.open"), "{part}");
        assert!(said.1.contains("damaged"), "{part}: {}", said.1);
    }
}
