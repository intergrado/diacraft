//! The SVG crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Documents are built in code with the testkit, exported, and read back with the strict XML parser of `opc`, which knows nothing of the
//! writer. Every assertion is a value: a pixel position, a colour, a number of stops, the characters of a text.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts and byte values"
)]

mod alt_text;
mod arrow_shadows;
mod built_letters;
mod custom_patterns;
mod effects;
mod gradient_edges;
mod gradient_pattern;
#[path = "layers/hidden_layer.rs"]
mod hidden_layer;
mod hostile;
mod html;
mod line_end_fill;
mod line_gradient;
mod read;
mod read_support;
mod sheet_svg;
mod shrunk_picture;
mod support;
mod svg;
mod text_positions;
mod weights;
