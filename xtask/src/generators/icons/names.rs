//! The names and the paths a list of icons may hold.

use std::path::{Component, Path};

/// Whether `s` is `1..=most` characters, each one of `allowed`.
pub(super) fn made_of(s: &str, most: usize, allowed: impl Fn(u8) -> bool) -> bool {
    !s.is_empty() && s.len() <= most && s.bytes().all(allowed)
}

/// Whether `s` is lower-case letters, digits and hyphens, at most 64 of them.
pub(super) fn is_slug(s: &str) -> bool {
    made_of(s, 64, |b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A path of the list that stays inside the root and names a Rust file in a crate, or in a crate's tests under `integration-tests/`.
pub(super) fn is_output(path: &str) -> bool {
    let inside = Path::new(path).components().all(|c| matches!(c, Component::Normal(_)));
    inside && path.strip_prefix("integration-tests/").unwrap_or(path).starts_with("crates/") && path.ends_with(".rs")
}

/// The parts of a path, so that two spellings of one path (`crates//a.rs` and `crates/a.rs`) are the same path.
pub(super) fn normalised(path: &str) -> Vec<String> {
    Path::new(path)
        .components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}
