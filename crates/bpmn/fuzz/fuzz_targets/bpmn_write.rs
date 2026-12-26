//! Any bytes as a file to write: things of every kind added one after the other, a few of which may be broken on purpose. It is refused in words, or read back with as much in it.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| diacraft_bpmn_fuzz::write::exercise(data));
