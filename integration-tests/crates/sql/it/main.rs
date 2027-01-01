#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
mod encodings;
mod fuzz;
mod hostile;
mod statements;
mod support;
mod tables;
mod vectors;
