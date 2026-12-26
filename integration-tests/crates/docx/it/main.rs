//! The integration tests of the Word writer: one binary, each file a module.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod docx;
mod hostile;
mod sample;
