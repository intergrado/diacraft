//! `cargo fuzz run xml_walk`: any bytes as a document, walked with a choice of opened elements and read as a tree.
//!
//! How the input is read, and the properties it is held to, are the library's (`src/walk.rs`), which the container's tests include: the steps put together are the tree, or
//! both refuse the document in the same words, and the places of the steps join to the bytes of the root.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_container_fuzz::walk::check(data));
