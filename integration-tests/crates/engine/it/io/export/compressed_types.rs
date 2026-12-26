//! `.emz`, `.wmz` and `.svgz`: `file.export` writes the plain EMF, WMF or SVG in one gzip stream, and the pictures `insert.picture`, a drop, the organization chart and a folder of
//! pictures take are unpacked and held plain. A compressed file is hostile: every one of these is a picture or words, and the drawing is as it was.

use std::io::{Read, Write};

use diacraft_engine::{DropKind, Session, drop_kind};
use flate2::write::{DeflateEncoder, GzEncoder};
use serde_json::{Value, json};

use super::picture_types::{R25, refuses, written};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run, snapshot};

/// The compressed types and the plain type each is made of.
const PAIRS: [(&str, &str); 3] = [("emz", "emf"), ("wmz", "wmf"), ("svgz", "svg")];

fn gz(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

/// The stream inflated by a reader that knows nothing of the writer.
fn inflated(packed: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(packed).read_to_end(&mut out).expect("a gzip stream");
    out
}

/// The plain picture of the whole R25 page of type `ext`.
fn plain_of(dir: &Dir, ext: &str) -> Vec<u8> {
    let mut drawing = R25::new();
    written(&mut drawing.s, dir, &format!("plain.{ext}"), json!({})).1
}

/// Inserts `bytes` as the file `name` into a new drawing: the session and the answer.
fn inserted(dir: &Dir, name: &str, bytes: &[u8]) -> (Session, Value) {
    std::fs::write(dir.path(name), bytes).unwrap();
    let mut s = blank_session();
    let answer = run(&mut s, "insert.picture", json!({"path": dir.path(name)}));
    (s, answer)
}

/// The bytes the drawing holds of its only picture.
fn held(s: &Session) -> Vec<u8> {
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap();
    let picture = page.shapes.iter().find_map(|shape| shape.foreign.as_ref()?.picture.as_ref()).expect("a picture");
    picture.bytes.to_vec()
}

/// The words of a refused insertion of `bytes` as `name`: the drawing is as it was.
fn refused(dir: &Dir, name: &str, bytes: &[u8]) -> String {
    std::fs::write(dir.path(name), bytes).unwrap();
    let mut s = blank_session();
    let before = snapshot(&s);
    let error = s.execute("insert.picture", &json!({"path": dir.path(name)})).expect_err("refused").to_string();
    let after = snapshot(&s);
    assert_eq!((after.document, after.revision, after.undo_steps), (before.document, before.revision, before.undo_steps), "{name}");
    error
}

#[test]
fn each_compressed_type_is_the_plain_export_in_one_gzip_stream() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let part = json!({"scope": "selection", "shapes": [drawing.r]});
    for (packed, plain) in PAIRS {
        for params in [json!({}), part.clone()] {
            let (plain_answer, plain_bytes) = written(&mut drawing.s, &dir, &format!("a.{plain}"), params.clone());
            let (answer, bytes) = written(&mut drawing.s, &dir, &format!("a.{packed}"), params.clone());
            assert_eq!(answer["format"], packed, "{params}");
            assert_eq!(answer["bytes"].as_u64(), Some(bytes.len() as u64), "{packed} {params}");
            assert_eq!(answer["plain_bytes"].as_u64(), Some(plain_bytes.len() as u64), "{packed} {params}");
            for key in ["page", "width", "height", "skipped", "scope", "part"] {
                assert_eq!(answer[key], plain_answer[key], "{packed} {params} {key}");
            }
            assert_eq!(bytes.get(..10), Some(&[0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 2, 255][..]), "{packed}: no name, no time, no system");
            assert_eq!(inflated(&bytes), plain_bytes, "{packed} {params}: a reader of gzip");
            let limits = diacraft_container::inflate::Limits { max_out: 1 << 26, ratio: None };
            let ours = diacraft_container::inflate::gzip(&bytes, &limits, &mut diacraft_container::Work::default());
            assert_eq!(ours.as_deref(), Ok(plain_bytes.as_slice()), "{packed} {params}: our own reader");
            let (_, again) = written(&mut drawing.s, &dir, &format!("b.{packed}"), params.clone());
            assert_eq!(again, bytes, "{packed} {params}: the same drawing gives the same bytes");
        }
    }
}

#[test]
fn a_compressed_type_takes_the_choices_and_refusals_of_its_plain_type() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for (name, params, word) in [
        ("a.emz", json!({"dpi": 200}), "raster"),
        ("a.wmz", json!({"transparent": true}), "`transparent`"),
        ("a.svgz", json!({"options": {}}), "`options`"),
        ("a.emz", json!({"text": "outlines"}), "`text`"),
    ] {
        refuses(&mut drawing.s, &dir, name, params, word);
    }
    let (answer, bytes) = written(&mut drawing.s, &dir, "see.svgz", json!({"transparent": true, "text": "outlines"}));
    let (_, plain) = written(&mut drawing.s, &dir, "see.svg", json!({"transparent": true, "text": "outlines"}));
    assert_eq!((answer["format"].as_str(), inflated(&bytes)), (Some("svgz"), plain));
}

#[test]
fn a_diagram_in_a_picture_has_no_compressed_form() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for name in ["a.drawio.svgz", "a.excalidraw.svgz", "A.DRAWIO.SVGZ"] {
        for word in [".svg", ".emz", ".wmz", ".svgz"] {
            refuses(&mut drawing.s, &dir, name, json!({}), word);
        }
    }
}

#[test]
fn the_words_of_an_unknown_ending_list_the_compressed_types() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for word in [".emz", ".wmz", ".svgz"] {
        refuses(&mut drawing.s, &dir, "a.webp", json!({}), word);
    }
}

#[test]
fn a_compressed_metafile_is_inserted_as_the_picture_of_its_plain_file_and_held_plain() {
    let dir = Dir::new();
    for (packed, plain) in [("emz", "emf"), ("wmz", "wmf")] {
        let bytes = plain_of(&dir, plain);
        let (plain_session, plain_answer) = inserted(&dir, &format!("p.{plain}"), &bytes);
        let (session, answer) = inserted(&dir, &format!("q.{packed}"), &gz(&bytes));
        assert_eq!(answer["format"], plain, "{packed}: {answer}");
        assert_eq!(answer["compressed"], true, "{packed}: {answer}");
        for key in ["width", "height", "drawn", "bytes"] {
            assert_eq!(answer[key], plain_answer[key], "{packed} {key}");
        }
        assert_eq!(held(&session), bytes, "{packed}: the drawing holds the plain bytes");
        assert_eq!(held(&plain_session), bytes, "{plain}");
    }
}

/// The bytes decide, not the name: a plain EMF called `.emz` is an EMF, and a compressed one called `.png` is an EMF too.
#[test]
fn the_bytes_decide_what_a_compressed_picture_is() {
    let dir = Dir::new();
    let bytes = plain_of(&dir, "emf");
    let (session, answer) = inserted(&dir, "plain.emz", &bytes);
    assert_eq!(answer["format"], "emf");
    assert_eq!(answer.get("compressed"), None, "{answer}");
    assert_eq!(held(&session), bytes);
    let (session, answer) = inserted(&dir, "packed.png", &gz(&bytes));
    assert_eq!((answer["format"].as_str(), answer["compressed"].as_bool()), (Some("emf"), Some(true)));
    assert_eq!(held(&session), bytes);
}

/// A gzip stream that would inflate to 10 GiB and more: the head of an EMF, then the same block of zeros ten thousand times. The inflation stops at the cap.
fn bomb(head: &[u8]) -> Vec<u8> {
    let block = |bytes: &[u8]| {
        let mut encoder = DeflateEncoder::new(Vec::new(), flate2::Compression::best());
        encoder.write_all(bytes).unwrap();
        // A sync flush ends the block on a byte, so that blocks of a stream of their own join into one.
        encoder.flush().unwrap();
        encoder.get_ref().clone()
    };
    let zeros = block(&vec![0; 1 << 20]);
    let mut stream = vec![0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 0, 255];
    stream.extend(block(head));
    for _ in 0..10_240 {
        stream.extend_from_slice(&zeros);
    }
    // The last block, empty, then a check number and a length that are never reached.
    stream.extend([0x03, 0x00, 0, 0, 0, 0, 0, 0, 0, 0]);
    stream
}

#[test]
fn a_hostile_compressed_metafile_is_refused_in_words() {
    let dir = Dir::new();
    let emf = plain_of(&dir, "emf");
    let packed = gz(&emf);
    let past = refused(&dir, "bomb.emz", &bomb(emf.get(..88).unwrap()));
    assert!(past.contains("inflates to more than the 64 MiB"), "{past}");
    let cut = refused(&dir, "cut.emz", packed.get(..packed.len() / 2).unwrap());
    assert!(cut.contains("broken or cut short"), "{cut}");
    let mut wrong = packed.clone();
    let at = wrong.len() - 8;
    wrong[at] ^= 1;
    let checked = refused(&dir, "crc.emz", &wrong);
    assert!(checked.contains("broken or cut short"), "{checked}");
    let png = crate::draw::pictures::pictures::real_png(24, 12);
    let other = refused(&dir, "png.emz", &gz(&png));
    assert!(other.contains("not a picture DiaCraft holds"), "{other}");
    let twice = refused(&dir, "twice.emz", &gz(&packed));
    assert!(twice.contains("not a picture DiaCraft holds"), "{twice}");
}

#[test]
fn a_dropped_compressed_metafile_is_a_picture() {
    let dir = Dir::new();
    for (packed, plain) in [("emz", "emf"), ("wmz", "wmf")] {
        let path = dir.path(&format!("d.{packed}"));
        std::fs::write(&path, gz(&plain_of(&dir, plain))).unwrap();
        assert_eq!(drop_kind(std::path::Path::new(&path)).unwrap(), DropKind::Picture, "{packed}");
    }
    let path = dir.path("png.emz");
    std::fs::write(&path, gz(&crate::draw::pictures::pictures::real_png(24, 12))).unwrap();
    assert_eq!(drop_kind(std::path::Path::new(&path)).unwrap(), DropKind::Open, "a gzip stream of a PNG is no picture");
}

/// What Export writes is taken back: a page whose EMF is past the 16 MiB an SVG may be, but within the 64 MiB a picture may be, is exported as `.emz` and inserted again. The picture
/// on it is 2,600 by 1,800 pixels of one see-through colour, which the EMF holds uncompressed and gzip makes small.
#[test]
fn an_emz_of_a_page_past_16_mib_is_inserted_again() {
    let dir = Dir::new();
    std::fs::write(dir.path("big.png"), crate::draw::pictures::pictures::real_png(2600, 1800)).unwrap();
    let mut s = blank_session();
    run(&mut s, "insert.picture", json!({"path": dir.path("big.png")}));
    let (written_answer, bytes) = written(&mut s, &dir, "big.emz", json!({}));
    let plain = written_answer["plain_bytes"].as_u64().unwrap();
    assert!(plain > 16 * 1024 * 1024, "the EMF is past the SVG cap: {plain}");
    let (session, answer) = inserted(&dir, "again.emz", &bytes);
    assert_eq!((answer["format"].as_str(), answer["compressed"].as_bool()), (Some("emf"), Some(true)), "{answer}");
    assert_eq!(held(&session).len() as u64, plain);
}

/// The organization chart's picture of a position takes a compressed metafile, and holds it plain.
#[test]
fn a_positions_picture_may_be_a_compressed_metafile() {
    let dir = Dir::new();
    let emf = plain_of(&dir, "emf");
    std::fs::write(dir.path("face.emz"), gz(&emf)).unwrap();
    let mut s = blank_session();
    let id = run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 4.0, "y": 5.0}))["id"].clone();
    let answer = run(&mut s, "orgchart.picture_set", json!({"id": id, "path": dir.path("face.emz")}));
    assert_eq!((answer["format"].as_str(), answer["bytes"].as_u64()), (Some("emf"), Some(emf.len() as u64)), "{answer}");
}

/// The file-name rule of the accessibility check knows them as it knows the plain types.
#[test]
fn a_name_that_ends_in_emz_or_wmz_is_a_file_name_to_the_accessibility_check() {
    let mut s = blank_session();
    for (n, title) in ["plan.emz", "plan.WMZ"].iter().enumerate() {
        let id = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0 + n as f64, "y": 3.0}))["id"].clone();
        run(&mut s, "shape.alt_text", json!({"id": id, "title": title}));
    }
    let answer = run(&mut s, "review.check_accessibility", json!({}));
    let found = answer["findings"].as_array().unwrap().iter().filter(|f| f["rule"] == "alt_text_is_file_name").count();
    assert_eq!(found, 2, "{answer}");
}
