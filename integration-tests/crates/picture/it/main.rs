//! The public surface of `diacraft-picture`: the pixels of a picture, the choices of an export, its sizes, its stage and its colours.
//! Tests may unwrap and panic: a failing assertion is the point of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]

mod bmp;
mod choices;
mod gif;
mod jpeg;
mod palette;
mod picture;
mod pixels;
mod png;
mod settle;
mod size_plan;
mod stage;
mod tiff;
