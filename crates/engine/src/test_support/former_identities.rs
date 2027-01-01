//! The former identities' test hook as shipped: no test declares an identity that a built-in master wrote before.

/// The id of the master a test declared the identity `guid` for, if any: none in the program.
pub(crate) fn declared(_guid: &str) -> Option<&'static str> {
    None
}
