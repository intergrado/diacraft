//! The test vectors of the page, read to the display list: the size of the frame and what the report names.

use diacraft_metafile::{Error, Format, Kind, parse, sniff};
use diacraft_testkit_base::tsv;

const VECTORS: &str = include_str!("vectors.tsv");

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
}

fn vector(name: &str) -> Vec<u8> {
    let row = tsv::rows(VECTORS).into_iter().find(|row| row.get("name") == name).unwrap();
    bytes_of(row.get("bytes"))
}

#[test]
fn every_vector_of_the_page_is_read_and_reports_what_it_leaves_out() {
    let mut wrong = Vec::new();
    for row in tsv::rows(VECTORS) {
        let name = row.get("name");
        let bytes = bytes_of(row.get("bytes"));
        assert_eq!(sniff(&bytes), Some(Format::Svm), "{name}");
        if name == "V26" {
            continue;
        }
        let picture = match parse(&bytes) {
            Ok(picture) => picture,
            Err(refused) => {
                wrong.push(format!("{name}: {refused}"));
                continue;
            }
        };
        let [width, height] = if name == "V21" { [401.0, 301.0] } else { [400.0, 300.0] };
        let pixels = |units: f64| units * 96.0 / 2540.0;
        if picture.kind != Kind::Svm || (picture.width - pixels(width)).abs() > 1e-9 || (picture.height - pixels(height)).abs() > 1e-9 {
            wrong.push(format!("{name}: {:?}, {} by {}", picture.kind, picture.width, picture.height));
        }
        let named: Vec<&str> = picture.report.entries().iter().map(|(detail, ..)| detail.name()).collect();
        if named.join(" ") != row.get("report") {
            wrong.push(format!("{name}: the report names {:?}: {:?}", named, picture.report.entries()));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_old_form_is_known_by_its_magic_and_not_drawn() {
    let old = vector("V26");
    assert_eq!(sniff(&old), Some(Format::Svm));
    assert!(matches!(parse(&old), Err(Error::Undecodable(_))), "{:?}", parse(&old));
}

#[test]
fn a_file_cut_in_its_header_gives_no_picture_and_never_panics() {
    let whole = vector("V1");
    for len in 0..whole.len() {
        let answer = parse(&whole[..len]);
        // The header is the magic and a block of 6 + 49 bytes: from there on there is a picture.
        assert_eq!(answer.is_ok(), len >= 61, "{len}: {answer:?}");
    }
}

#[test]
fn every_vector_cut_anywhere_or_with_a_byte_changed_is_read_without_a_panic() {
    for row in tsv::rows(VECTORS) {
        let whole = bytes_of(row.get("bytes"));
        for len in 0..whole.len() {
            let _ = parse(&whole[..len]);
        }
        for at in 6..whole.len() {
            let mut changed = whole.clone();
            changed[at] ^= 0xFF;
            let _ = parse(&changed);
        }
    }
}
