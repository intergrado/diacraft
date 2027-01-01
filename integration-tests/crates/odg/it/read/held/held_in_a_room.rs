//! **A read that was given a room takes no more memory than that**, whatever the file holds and whatever it says of itself: counted in a child process, by its peak. The reads that a save makes of its own
//! file are such reads, and so are those of a file that is read in parts.
//!
//! The page here is of a few megabytes and stands for some hundreds: a tree of two million elements. The read is refused in the words of the cap when the room is used up, and what it held is that room,
//! the file's text and little more. The data of a shape is one attribute, so its tree is of some tens of megabytes at the most; it takes its room from the same.

#![cfg(target_os = "linux")]

use diacraft_odg::{Limits, read_partial};
use diacraft_testkit_base::cost;

use crate::support::drawing::Drawing;

const SCENARIO: &str = "ODG_HELD_IN_A_ROOM_SCENARIO";

/// The room of every read here, in bytes.
const ROOM: usize = 64_000_000;

/// The elements of the tree that does not fit it: 420 MB by the reader's count, and more than half of that in fact.
const ELEMENTS: usize = 2_000_000;

/// What a read holds beside the room: the text of the parts and of the attribute, at most four times (inflated, decoded, in the tree and in hand), and the process's own.
const BESIDE_KIB: u64 = 60_000;

/// The page of more markup than there is room for.
fn a_page() -> Vec<u8> {
    Drawing::a4().page(&format!(r#"<draw:rect svg:width="1cm" svg:height="1cm">{}</draw:rect>"#, "<a/>".repeat(ELEMENTS))).bytes()
}

/// The child: one read of the page in the room, and what the process held at its peak beside what it held before.
#[test]
#[ignore = "run by the test below under `ulimit -v`; alone it needs the scenario in the environment"]
fn child() {
    std::env::var(SCENARIO).expect("run by a parent test, with the scenario in the environment");
    let bytes = a_page();
    let kib = |key: &str| cost::status_kib(key).unwrap_or_else(|| panic!("no {key} line in /proc/self/status"));
    let before = kib("VmRSS");
    std::fs::write("/proc/self/clear_refs", "5").expect("the peak is reset");
    let items = ROOM / 64;
    let (read, _) = read_partial(&bytes, &Limits { max_items: items, max_held_items: items, ..Limits::default() });
    println!("\nRESULT class={} ADDED={}KiB", read.as_ref().err().map_or("read", |e| e.class()), kib("VmHWM").saturating_sub(before));
}

/// The read is refused, and its peak is the room and what stands beside it.
#[test]
fn a_page_of_more_markup_than_there_is_room_for_is_refused_within_the_room() {
    let (ended_well, said) = cost::run_child("read::held::held_in_a_room::child", SCENARIO, "a_page", 3_000_000);
    assert!(ended_well, "the child aborted, or its assertion failed: {said}");
    assert!(said.contains(" class=xml_too_complex "), "{said}");
    let added =
        said.split_once("ADDED=").and_then(|(_, rest)| rest.split_once("KiB")).and_then(|(kib, _)| kib.parse::<u64>().ok()).expect("a figure");
    assert!(added <= ROOM as u64 / 1024 + BESIDE_KIB, "{added} KiB in a room of {} KiB", ROOM / 1024);
}

/// The tree of the data on a shape's style stands beside that of its part while it is decoded, and takes its room from the same: the read ends where there is none left, and reads the shape where there is.
#[test]
fn the_data_of_a_shape_takes_its_room_beside_the_part_it_stands_in() {
    const NODES: usize = 140_000;
    let sheet = format!("&lt;Sheet>{}&lt;/Sheet>", "&lt;a/>".repeat(NODES));
    let style = format!(
        r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties diacraft:version="1" diacraft:id="1" diacraft:cells="{sheet}"/></style:style>"#
    );
    let bytes = Drawing::a4().auto(&style).page(r#"<draw:rect draw:style-name="gr1" svg:width="1cm" svg:height="1cm"/>"#).bytes();
    let read =
        |room: usize| read_partial(&bytes, &Limits { max_held_items: room, ..Limits::default() }).0.map(|doc| doc.pages.len()).map_err(|e| e.class());
    assert_eq!(read(NODES), Err("xml_too_complex"), "the tree alone weighs more than three items for each of its nodes");
    assert_eq!(read(8 * NODES), Ok(1));
}
