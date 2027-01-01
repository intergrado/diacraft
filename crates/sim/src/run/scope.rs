//! An instance: one run of a process or of an embedded sub-process.

use std::num::NonZeroU32;

use super::slots::Place;
use crate::ids::ProcessId;
use crate::time::Ticks;

/// One running instance. It lives as long as a token lives in it.
///
/// The instances inside it hang on its tokens: a token that waits for one names it ([`Doing::Inside`](super::token::Doing::Inside)). So all that
/// lives in an instance is found from its first token, without a look at the rest of the run.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Scope {
    pub(super) process: ProcessId,
    /// The arrival that it stems from, counted over the whole run.
    pub(super) case: u32,
    pub(super) began: Ticks,
    /// The token that waits outside for its end, or none for an instance of a process.
    pub(super) outer: Option<Place>,
    /// The token that came into it last. The others follow it by [`Token::after`](super::token::Token::after).
    pub(super) first: Option<Place>,
    /// Its number among all instances of the run, in the order in which they began. No other one ever has it.
    pub(super) number: NonZeroU32,
}
