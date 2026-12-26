//! Any bytes as a script, scripts made of the words of the language, and the specification's scripts with such words put in.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| diacraft_sql_fuzz::exercise(data));
