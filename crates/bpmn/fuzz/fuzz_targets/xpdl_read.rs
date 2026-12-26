//! Any bytes as an XPDL package's file, and packages made of the elements of the format.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| diacraft_bpmn_fuzz::xpdl::exercise(data));
