//! How the name of a picture file and the name of a person are compared (and -5): composed (NFC), blanks at both ends off, and any letter case as one.

/// `name` as it is written: blanks at both ends taken off, in Unicode's composed form (NFC). A file spelled exactly so goes first for the people of this name.
pub(crate) fn spelling(name: &str) -> String {
    diacraft_proof::composed(name.trim())
}

/// What `name` is matched by: its [`spelling`] with every letter as Unicode's simple case folding compares it, one letter for one, so `ß` is not `ss`. `İ` and `ı` match themselves alone, in
/// every language. It is composed again, because a small letter and its mark may make one character where the capital and the mark do not.
pub(crate) fn key(name: &str) -> String {
    diacraft_proof::composed(&spelling(name).chars().map(fold).collect::<String>())
}

/// The one letter that stands for `c` and every letter that simple case folding makes the same as `c`: the small one of its capital, by the standard library's mappings, which agree with that
/// folding for every letter of a composed text but the two named here. (`İ` keeps itself anyway: its small form is two characters.)
fn fold(c: char) -> char {
    match c {
        // The capital of the dotless `ı` is `I`, whose small letter is `i`: folding keeps them apart.
        'ı' => c,
        // The two ligatures of `st` are one under simple folding, and the mappings give neither the other.
        'ﬅ' => 'ﬆ',
        _ => {
            let capital = only(c, c.to_uppercase());
            only(capital, capital.to_lowercase())
        }
    }
}

/// The letter `mapped` gives for `c` when it is one letter, else `c`.
fn only(c: char, mut mapped: impl Iterator<Item = char>) -> char {
    match (mapped.next(), mapped.next()) {
        (Some(one), None) => one,
        _ => c,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/import/photo_folder/name_key/tests.rs"]
mod tests;
