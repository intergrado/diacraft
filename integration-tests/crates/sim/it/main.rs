//! The simulation through its public functions.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod boundary;
mod cost;
mod draws;
mod ends;
mod figures;
mod flow;
mod fuzz;
mod inclusive;
mod laws;
mod limits;
mod make;
mod messages;
mod models;
mod plain;
mod race;
mod sound;
mod stories;
mod tables;
mod vectors;
