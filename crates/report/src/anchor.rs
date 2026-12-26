//! A name for a place inside the document, safe for an address and for an attribute.

/// A name for a place in a document, such as `r-3-17`: lower-case letters, digits and hyphens, never empty.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Anchor(String);

impl Anchor {
    /// The anchor of `prefix` and the numbers `ids`, joined by hyphens.
    pub fn new(prefix: &str, ids: &[u32]) -> Anchor {
        let mut name: String = prefix.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').map(|c| c.to_ascii_lowercase()).collect();
        if name.is_empty() {
            name.push('a');
        }
        for id in ids {
            name.push('-');
            name.push_str(&id.to_string());
        }
        Anchor(name)
    }

    /// The name, without `#`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/report/src/anchor/tests.rs"]
mod tests;
