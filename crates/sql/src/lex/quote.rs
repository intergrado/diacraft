//! The marks that open a text which another mark must close.

/// A mark that opens a text which another one must close. Each may be left open once in a script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quote {
    /// `'`
    Single,
    /// `"`
    Double,
    /// `` ` ``
    Back,
    /// `[`
    Bracket,
    /// `$tag$`
    Dollar,
    /// `/*`
    Comment,
}

impl Quote {
    /// How many there are.
    pub(crate) const COUNT: usize = 6;

    /// Its place among them.
    pub(crate) fn place(self) -> usize {
        match self {
            Quote::Single => 0,
            Quote::Double => 1,
            Quote::Back => 2,
            Quote::Bracket => 3,
            Quote::Dollar => 4,
            Quote::Comment => 5,
        }
    }
}
