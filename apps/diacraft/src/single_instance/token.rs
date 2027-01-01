//! The secret of one run: it lets a start of the same person through, and nobody else.

use std::hash::{BuildHasher, RandomState};

/// The hexadecimal digits of a token of 256 bits.
const DIGITS: usize = 64;

/// A fresh token, or why there is none. The standard library seeds the keys of a thread's first [`RandomState`] from the system's random source, so each half of the token comes from
/// a thread of its own. Nobody sees a hash of those keys but in the token itself.
pub(super) fn fresh() -> Result<String, String> {
    let mut token = String::with_capacity(DIGITS);
    for _ in 0..2 {
        let half = std::thread::Builder::new()
            .name("diacraft-token".into())
            .spawn(|| {
                let keys = RandomState::new();
                format!("{:016x}{:016x}", keys.hash_one(0_u8), keys.hash_one(1_u8))
            })
            .map_err(|e| format!("no token could be made: {e}"))?;
        token.push_str(&half.join().map_err(|_| "no token could be made".to_owned())?);
    }
    Ok(token)
}

/// Whether `token` has the form of one of [`fresh`].
pub(super) fn is_one(token: &str) -> bool {
    token.len() == DIGITS && token.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether `given` is `expected`, compared to the end whatever differs, so that the time it takes tells nothing.
pub(super) fn matches(expected: &str, given: &str) -> bool {
    is_one(expected) && given.len() == DIGITS && expected.bytes().zip(given.bytes()).fold(0, |different, (a, b)| different | (a ^ b)) == 0
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/single_instance/token/tests.rs"]
mod tests;
