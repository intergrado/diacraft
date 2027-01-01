//! The integration tests of the report crate: one binary, each file a module.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod hostile;
mod html;
#[cfg(feature = "markdown")]
mod markdown;
