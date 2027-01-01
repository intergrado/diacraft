//! Why numbers make no time.

use std::fmt;

use crate::limits::{MAX_DAYS, MAX_PARTS, MAX_POINTS, MAX_TRIALS};
use crate::words::{count, percent};

/// What is wrong with the numbers of a time or a distribution. Its text is one sentence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    /// A value that is infinite or no number at all.
    NoNumber,
    /// A constant time below 0.
    Negative,
    /// A constant time of more than 36,500 days.
    TooLong,
    /// The lowest value is above the highest.
    LowestAboveHighest,
    /// The most likely value is outside the lowest and the highest.
    ModeOutside,
    /// A deviation below 0.
    Deviation,
    /// A mean of 0 or less where the distribution takes none.
    Mean,
    /// A mean of a Poisson distribution outside its range.
    MeanOutside,
    /// A shape of 0 or less.
    Shape,
    /// A scale of 0 or less.
    Scale,
    /// A number of parts of an Erlang distribution outside its range.
    Parts,
    /// More trials than a binomial distribution may have.
    Trials,
    /// A probability outside 0 to 1.
    Probability,
    /// A distribution of points without any.
    NoPoints,
    /// So many points, more than one may have.
    TooManyPoints(usize),
    /// The share of a point is below 0.
    PointShare,
    /// The shares of the points add up to this share, too far from 1.
    PointShares(f64),
}

impl fmt::Display for Fault {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoNumber => out.write_str("One of its values is not a number."),
            Self::Negative => out.write_str("It is below zero."),
            Self::TooLong => write!(out, "It is longer than {} days.", count(MAX_DAYS)),
            Self::LowestAboveHighest => out.write_str("The lowest value is above the highest."),
            Self::ModeOutside => out.write_str("The most likely value is not between the lowest and the highest."),
            Self::Deviation => out.write_str("The standard deviation is below zero."),
            Self::Mean => out.write_str("The mean must be above zero."),
            Self::MeanOutside => write!(out, "The mean must be from 0 to {}.", count(MAX_TRIALS)),
            Self::Shape => out.write_str("The shape must be above zero."),
            Self::Scale => out.write_str("The scale must be above zero."),
            Self::Parts => write!(out, "The number of parts must be from 1 to {}.", count(MAX_PARTS)),
            Self::Trials => write!(out, "The number of trials must be from 0 to {}.", count(MAX_TRIALS)),
            Self::Probability => out.write_str("A probability is from 0 to 1."),
            Self::NoPoints => out.write_str("It has no points."),
            Self::TooManyPoints(points) => write!(out, "It has {} points. It may have up to {}.", count(*points), count(MAX_POINTS)),
            Self::PointShare => out.write_str("The share of a point is below zero."),
            Self::PointShares(sum) => write!(out, "The shares of the points add up to {}, not 100 %.", percent(*sum)),
        }
    }
}
