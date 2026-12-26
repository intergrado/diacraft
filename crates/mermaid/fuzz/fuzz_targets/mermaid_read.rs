//! Any bytes as the text of a flowchart, a sequence diagram and a class diagram, and texts made of the words of each syntax.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| diacraft_mermaid_fuzz::exercise(data));
