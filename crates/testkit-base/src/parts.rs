//! A sweep over many cases, cut into parts that are tests of their own, so that nextest runs them side by side and each is far from its time limit ([`in_parts!`](crate::in_parts)).
//!
//! The parts of a sweep are the names that the macro is given, and a part's place is its name's place among them: the `at`th of `of` parts takes every `of`th case from the `at`th on, so
//! that together they hold each case once, whatever the number of cases.

/// Makes the tests of the sweep function `$sweep`, which takes a [`Part`], cut into the parts named: a module of the function's name that holds a test for each part and one that says the parts
/// hold every case once. `test(/name/)` filters still find them by the function's name.
#[macro_export]
macro_rules! in_parts {
    ($sweep:ident: $($part:ident),+ $(,)?) => {
        mod $sweep {
            const PARTS: &[&str] = &[$(stringify!($part)),+];

            $(
                #[test]
                fn $part() {
                    super::$sweep($crate::parts::Part::named(stringify!($part), PARTS));
                }
            )+

            #[test]
            fn the_parts_hold_every_case_once() {
                $crate::parts::Part::assert_cover(PARTS);
            }
        }
    };
}

/// The part of a sweep that one test runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    at: usize,
    of: usize,
}

impl Part {
    /// The part called `name` of the parts called `names`.
    #[must_use]
    pub fn named(name: &str, names: &[&str]) -> Self {
        let at = names.iter().position(|held| *held == name).unwrap_or(names.len());
        assert!(at < names.len(), "{name} is not one of the parts {names:?}");
        Part { at, of: names.len() }
    }

    /// The cases of `cases` that are this part's, in their order.
    pub fn of<I: IntoIterator>(self, cases: I) -> impl Iterator<Item = I::Item> {
        cases.into_iter().skip(self.at).step_by(self.of.max(1))
    }

    /// Whether the case that is `index`th of the sweep is this part's.
    #[must_use]
    pub fn takes(self, index: usize) -> bool {
        index % self.of.max(1) == self.at
    }

    /// Asserts that the parts called `names` hold each of a run of cases once.
    pub fn assert_cover(names: &[&str]) {
        let cases = names.len() * 3 + 1;
        let mut held: Vec<usize> = names.iter().flat_map(|name| Part::named(name, names).of(0..cases)).collect();
        held.sort_unstable();
        assert_eq!(held, (0..cases).collect::<Vec<_>>(), "the parts {names:?} hold each case once");
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit-base/src/parts/tests.rs"]
mod tests;
