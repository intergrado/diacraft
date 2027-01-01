//! A length of a figure as a sum of shares of the part's measures.

use std::ops::{Add, Mul, Neg, Sub};

/// A share below this is the rounding of a sine or a cosine, and no part of a length.
const NOTHING: f64 = 1e-12;

/// A length of a figure: shares of the part's measures, each the name of a `User` row, put together.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::stencil::families::drawn::family_plumbing) struct Length(Vec<(f64, &'static str)>);

impl Length {
    /// No length at all.
    pub(in crate::stencil::families::drawn::family_plumbing) const ZERO: Length = Length(Vec::new());

    /// The whole of the measure `row`.
    pub(in crate::stencil::families::drawn::family_plumbing) fn of(row: &'static str) -> Length {
        Length(vec![(1.0, row)])
    }

    /// The terms as a formula writes them after another one, each with its sign: `-User.H*0.5+User.A`. Empty for no length.
    pub(in crate::stencil::families::drawn::family_plumbing) fn signed(&self) -> String {
        let mut text = String::new();
        for (share, row) in self.0.iter().filter(|(share, _)| share.abs() > NOTHING) {
            text.push(if *share < 0.0 { '-' } else { '+' });
            text.push_str("User.");
            text.push_str(row);
            if share.abs() != 1.0 {
                text.push_str(&format!("*{}", share.abs()));
            }
        }
        text
    }

    /// The terms as a formula of their own; `0` for no length.
    pub(in crate::stencil::families::drawn::family_plumbing) fn alone(&self) -> String {
        let signed = self.signed();
        match signed.strip_prefix('+') {
            Some(rest) => rest.to_owned(),
            None if signed.is_empty() => "0".to_owned(),
            None => signed,
        }
    }
}

impl Add for Length {
    type Output = Length;

    fn add(mut self, other: Length) -> Length {
        for (share, row) in other.0 {
            match self.0.iter_mut().find(|(_, held)| *held == row) {
                Some((held, _)) => *held += share,
                None => self.0.push((share, row)),
            }
        }
        self
    }
}

impl Mul<f64> for Length {
    type Output = Length;

    fn mul(mut self, by: f64) -> Length {
        for (share, _) in &mut self.0 {
            *share *= by;
        }
        self
    }
}

impl Neg for Length {
    type Output = Length;

    fn neg(self) -> Length {
        self * -1.0
    }
}

impl Sub for Length {
    type Output = Length;

    fn sub(self, other: Length) -> Length {
        self + -other
    }
}
