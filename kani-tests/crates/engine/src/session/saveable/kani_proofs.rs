//! Kani harnesses of what edits may add to a drawing that a save wrote or an open read, before the save is asked again.
//!
//! **What a wrong bound would do:** let through an edit after which the drawing can no longer be saved. A drawing's figures are never under what the save makes of it, so it is enough that they stay within
//! the caps, and that what the open is charged for the growth stays within what the save left of the pool: [`CHARGE_PER_HELD`] bytes for each byte of the figure's charge, and each byte of a blob.
//!
//! The caps are any numbers up to 2^60, not this program's alone, with what the arithmetic asks of them: a margin of four steps ([`MARGIN_BYTES`]), something left over
//! for what an open is charged at once ([`CHUNKS_BYTES`]), and blobs within seven eighths of a package (384 MiB of 1 GiB). The blobs and the parts are counted exactly, so in a drawing that a save took they are within their caps.

use super::*;

/// Any number of bytes, items or parts up to 2^60.
fn any_count() -> u64 {
    let count: u64 = kani::any();
    kani::assume(count <= 1 << 60);
    count
}

/// The figures of any drawing.
fn any_figures() -> SaveFigures {
    SaveFigures {
        charge: any_count(),
        part_bytes: any_count(),
        package_bytes: any_count(),
        items: any_count(),
        part_items: any_count(),
        child_items: any_count(),
        child_bytes: any_count(),
        document_items: any_count(),
        blob_bytes: any_count(),
        blobs: any_count(),
        parts: any_count(),
        broken: None,
    }
}

/// The guard with any caps and any step.
fn any_room() -> Room {
    let caps = SaveCaps {
        held_back: any_count(),
        part_bytes: any_count(),
        package_bytes: any_count(),
        blob_bytes: any_count(),
        items: any_count(),
        part_items: any_count(),
        child_items: any_count(),
        document_items: any_count(),
        parts: any_count(),
    };
    kani::assume(caps.blob_bytes <= caps.package_bytes - caps.package_bytes / 8);
    let step = any_count();
    let chunks = any_count();
    kani::assume(chunks > 0);
    Room { threshold: any_count(), step, margin: CHARGE_PER_HELD * step, chunks, caps, vsdx_page: (0, 0), vsdx_shape: 0 }
}

/// Any drawing that a save with the caps of `room` took.
fn any_saved(room: &Room) -> SaveFigures {
    let at = any_figures();
    kani::assume((at.blob_bytes <= room.caps.blob_bytes) & (at.parts + at.blobs <= room.caps.parts));
    at
}

/// What the open is charged for what `f` has more than `at`.
fn charged(f: &SaveFigures, at: &SaveFigures) -> u64 {
    CHARGE_PER_HELD * f.charge.saturating_sub(at.charge) + f.blob_bytes.saturating_sub(at.blob_bytes)
}

/// Any drawing that a save took with the room `left`, and any that edits within its free proof make of it. The figures of a drawing that was past a cap already, which a save may take since they are never
/// too low, prove nothing of it.
fn edited_freely(room: &Room, left: u64) -> (SaveFigures, SaveFigures) {
    let (at, after) = (any_saved(room), any_figures());
    let proof = room.proven(at, left).free;
    kani::assume(proof.is_some_and(|proof| room.within(&after, &proof)));
    (at, after)
}

/// [`Room::proven`] and [`Room::within`], for **every** drawing that a save took and every one that the free proof lets the edits make of it: each part, the items and the document part are within their
/// caps.
#[kani::proof]
fn a_free_proof_keeps_the_parts_and_the_items_within_their_caps() {
    let room = any_room();
    let (at, after) = edited_freely(&room, any_count());
    let c = &room.caps;
    assert!(after.part_bytes <= c.part_bytes, "a part");
    assert!(after.items <= c.items, "the items");
    assert!(after.part_items <= c.part_items, "the items of a part");
    assert!(after.child_items <= c.child_items, "the items of a shape");
    assert!(after.document_items <= c.document_items, "the items of the document part");
    kani::cover!((after.part_bytes == c.part_bytes) & (at.part_bytes < after.part_bytes), "a part that grew to its cap");
}

/// The same for the package, the blobs in it and the count of its parts.
#[kani::proof]
fn a_free_proof_keeps_the_package_and_its_blobs_within_their_caps() {
    let room = any_room();
    let (at, after) = edited_freely(&room, any_count());
    let c = &room.caps;
    assert!(after.package_bytes + after.blob_bytes <= c.package_bytes, "the package");
    assert!(after.blob_bytes <= c.blob_bytes, "the blobs");
    assert!(after.parts + after.blobs <= c.parts, "the parts");
    kani::cover!((after.blob_bytes > at.blob_bytes) & (after.package_bytes > at.package_bytes), "a picture and a shape more");
}

/// The same for the pool of the open: what it is charged for the growth, and may be charged at once, is within what the save left. A free proof looks at the charge and the blobs alone for it.
#[kani::proof]
fn a_free_proof_charges_an_open_no_more_than_the_save_left() {
    let room = any_room();
    let (at, left) = (any_saved(&room), any_count());
    let Some(proof) = room.proven(at, left).free else { return };
    let (charge, blob_bytes) = (any_count(), any_count());
    kani::assume((charge <= at.charge + proof.step) & (blob_bytes <= at.blob_bytes + proof.blobs));
    let after = SaveFigures { charge, blob_bytes, ..at };
    assert!(charged(&after, &at) + room.chunks <= left, "the pool");
    kani::cover!((blob_bytes > at.blob_bytes) & (charge > at.charge), "a picture and a shape more");
    kani::cover!(proof.step > room.step, "a proof of more than one step");
}

/// [`Room::proven`] and [`Room::within_fit`], the proof with no margin that an edit stands on when it makes the drawing no larger: the same, within what the caps hold back too.
#[kani::proof]
fn a_proof_with_no_margin_lets_through_only_drawings_that_a_save_takes() {
    let room = any_room();
    let at = any_saved(&room);
    let left = any_count();
    let Some(proof) = room.proven(at, left).fits else { return };
    let after = any_figures();
    kani::assume(room.within_fit(&after, &proof));
    let c = &room.caps;
    assert!((after.part_bytes <= c.part_bytes) & (after.items <= c.items) & (after.part_items <= c.part_items), "a part");
    assert!((after.child_items <= c.child_items) & (after.document_items <= c.document_items), "a shape");
    assert!((after.package_bytes + after.blob_bytes <= c.package_bytes) & (after.blob_bytes <= c.blob_bytes), "the package");
    assert!(after.parts + after.blobs <= c.parts, "the parts");
    assert!(charged(&after, &at) + room.chunks + room.caps.held_back <= left, "the pool");
    kani::cover!((after.charge > at.charge) & (after.blob_bytes == at.blob_bytes), "an edit that copied shapes");
}
