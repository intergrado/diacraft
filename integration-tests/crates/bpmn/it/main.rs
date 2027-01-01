#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts, sizes and byte values"
)]
mod deep_groups;
mod details;
mod encodings;
mod fuzz;
mod namespaces;
mod own;
mod settings;
mod simulation;
mod sub_process_open;
mod support;
mod write;
mod xpdl;
