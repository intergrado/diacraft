//! Any bytes as a model and a scenario of a simulation, which is checked, run and written out as tables.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let _ = diacraft_sim_fuzz::exercise(data);
});
