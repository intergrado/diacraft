//! What a character reference stands for: one character, or two.

/// What a character reference stands for. A number, and most names, give one character; 93 names of the HTML standard give two (`NotEqualTilde` is U+2242 and U+0338).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoded {
    first: char,
    second: Option<char>,
}

impl Decoded {
    /// The one character `c`.
    pub fn one(c: char) -> Decoded {
        Decoded { first: c, second: None }
    }

    /// The characters of `characters`, which holds one or two: `None` for none.
    pub(super) fn of(characters: &str) -> Option<Decoded> {
        let mut rest = characters.chars();
        let first = rest.next()?;
        Some(Decoded { first, second: rest.next() })
    }
}

impl IntoIterator for Decoded {
    type Item = char;
    type IntoIter = std::iter::Chain<std::iter::Once<char>, std::option::IntoIter<char>>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::once(self.first).chain(self.second)
    }
}
