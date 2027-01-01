//! The law of the StarView metafile reader for any bytes, and the files the fuzzer's bytes stand for. The crate's tests include this file
//! (`integration-tests/crates/metafile/it/svm/fuzz.rs`).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(clippy::panic, reason = "a broken law must fail the run")]

use diacraft_metafile::{Drawn, Format, Picture, Seg, parse, sniff};

/// The action numbers a composed file is made of: those the reader takes.
const ACTIONS: &[u16] = &[
    0, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151,
];

/// Any bytes. A first byte that is even takes the rest as the file; an odd one makes a file of actions from it.
pub fn exercise(data: &[u8]) {
    let Some((&how, rest)) = data.split_first() else { return };
    if how % 2 == 0 {
        check(rest);
    } else {
        check(&composed(rest));
    }
}

/// A block: its version, its length and its bytes.
fn block(out: &mut Vec<u8>, version: u16, body: &[u8]) {
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&u32::try_from(body.len()).unwrap_or(u32::MAX).to_le_bytes());
    out.extend_from_slice(body);
}

/// A file of 400 by 300 hundredths of a millimeter whose actions the bytes give: for each, one byte of its number, one of its version, one of
/// its length and that many bytes.
fn composed(data: &[u8]) -> Vec<u8> {
    let mut actions = Vec::new();
    let mut count = 0u32;
    let mut rest = data;
    while let Some((&[number, version, len], after)) = rest.split_first_chunk() {
        let (body, after) = after.split_at(after.len().min(usize::from(len)));
        let kind = ACTIONS.get(usize::from(number) % ACTIONS.len()).copied().unwrap_or(0);
        actions.extend_from_slice(&kind.to_le_bytes());
        block(&mut actions, u16::from(version % 8), body);
        count = count.saturating_add(1);
        rest = after;
    }
    let mut map = Vec::new();
    map.extend_from_slice(&0u16.to_le_bytes());
    for value in [0i32, 0, 1, 1, 1, 1] {
        map.extend_from_slice(&value.to_le_bytes());
    }
    map.push(0);
    let mut header = 0u32.to_le_bytes().to_vec();
    block(&mut header, 1, &map);
    for value in [400i32, 300] {
        header.extend_from_slice(&value.to_le_bytes());
    }
    header.extend_from_slice(&count.to_le_bytes());
    let mut file = b"VCLMTF".to_vec();
    block(&mut file, 1, &header);
    file.extend_from_slice(&actions);
    file
}

/// A read gives a picture or an error, and a picture holds the rules of the display list.
fn check(bytes: &[u8]) {
    if sniff(bytes) != Some(Format::Svm) {
        return;
    }
    if let Ok(picture) = parse(bytes) {
        holds(&picture);
    }
}

fn holds(picture: &Picture) {
    let positive = |v: f64| v.is_finite() && v > 0.0;
    if !(positive(picture.width) && positive(picture.height)) {
        panic!("a picture of {} by {}", picture.width, picture.height);
    }
    for item in &picture.items {
        if picture.clips.len() <= item.clip as usize {
            panic!("an item names clip {} of {}", item.clip, picture.clips.len());
        }
        let finite = match &item.drawn {
            Drawn::Path(path) => path.path.segs.iter().all(|seg| match *seg {
                Seg::Move(a) | Seg::Line(a) => a.iter().all(|v| v.is_finite()),
                Seg::Cubic(a, b, c) => [a, b, c].iter().flatten().all(|v| v.is_finite()),
                Seg::Close => true,
            }),
            Drawn::Bitmap(bitmap) => bitmap.quad.iter().flatten().all(|v| v.is_finite()),
            Drawn::Text(text) => text.size.is_finite() && text.basis.iter().all(|v| v.is_finite()),
        };
        if !finite {
            panic!("a number that is not finite");
        }
    }
}
