//! `cargo fuzz run autocorrect`: a text being typed, with any switches and any replacement list.
//!
//! How the input is read and the properties it is held to are the library's (`src/lib.rs`), which the crate's tests include.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| diacraft_proof_fuzz::autocorrect(data));
