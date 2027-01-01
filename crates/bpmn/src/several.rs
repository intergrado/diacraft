//! What the numbers of a `participantMultiplicity` say of a pool: its shape shows that several take part, and no number.

/// The most that a pool with the mark is written with, when the file that it came from said no other number.
pub(crate) const SEVERAL: &str = "2";

/// Whether `number`, the least or the most that may take part, says that there are several.
pub(crate) fn is_several(number: &str) -> bool {
    number.trim().parse::<f64>().is_ok_and(|number| number > 1.0)
}
