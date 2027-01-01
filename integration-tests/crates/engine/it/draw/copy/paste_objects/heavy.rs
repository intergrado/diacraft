//! A large document pasted again and again: the drawing holds its bytes once, and so does the file.

use std::sync::Arc;

use super::*;

const MIB: usize = 1024 * 1024;

/// 100 MiB that no compression makes small, so that the package is none that a reader refuses for its ratio.
pub(super) fn large() -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut out = Vec::with_capacity(100 * MIB);
    while out.len() < 100 * MIB {
        state = state.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        out.extend_from_slice(&state.rotate_left(23).to_le_bytes());
    }
    out
}

/// The bytes that the drawing holds of the large document, and how many parts it has of its size.
fn held(desk: &Desk) -> (Arc<[u8]>, usize) {
    let parts: Vec<_> = desk.s.document().unwrap().parts.iter().filter(|part| part.bytes.len() == 100 * MIB).cloned().collect();
    (Arc::clone(&parts[0].bytes), parts.len())
}

#[test]
fn a_document_of_a_hundred_megabytes_pasted_twenty_times_is_held_once() {
    let part = format!("{DIR}/embeddings/large.bin");
    let parts = Pkg::new().part(&part, "application/vnd.openxmlformats-officedocument.oleObject", large());
    let page = page_of(1, "One", &format!("{}{}", object(5, "rId1"), rectangle(7)), &[("rId1", format!("{OD}oleObject"), "../embeddings/large.bin")]);
    let built = VsdxBuilder::new().page(page).page(PageSpec::new(2, "Two").shapes("")).with(parts).pkg().stored().build();
    let size = built.len();
    let mut desk = Desk::opened("large.vsdx", &built);
    drop(built);
    let ((bytes, count), memory) = (held(&desk), desk.s.held_memory().total());
    assert_eq!(count, 1);
    desk.run("edit.copy", json!({ "page": 1, "ids": [5] }));
    for _ in 0..20 {
        desk.run("edit.paste", json!({ "page": 2 }));
    }
    let (after, count) = held(&desk);
    assert!(count == 1 && Arc::ptr_eq(&bytes, &after), "the drawing holds the very bytes it held");
    let more = desk.s.held_memory().total().saturating_sub(memory);
    assert!(more < 16 * MIB as u64, "twenty pastes and their undo steps take {more} bytes");
    desk.save();
    let saved = desk.bytes();
    assert!(saved.len() < size + MIB, "the file grew from {size} to {} bytes", saved.len());
    assert_eq!(rows_of(&saved, PAGE2).len(), 1, "twenty shapes name one row");
}
