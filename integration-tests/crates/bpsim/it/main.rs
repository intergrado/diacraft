#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
mod carry;
mod foreign;
mod fuzz;
mod incoming;
mod inherit;
mod keys;
mod limits;
mod moved;
mod needs;
mod reading;
mod rewrite;
mod scenario;
mod settings;
mod support;
mod values;
