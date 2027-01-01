//! DiaCraft's two filled diamonds, and which of them at which size class is as long as the hollow diamond.
//!
//! The hollow diamond (line end 22) is 4.5 units long, the unit being its size class's base plus the line's weight. A filled diamond is a custom end: its box is as tall as the line
//! is heavy, times the unit of its class over the unit at Medium, so a diamond of many boxes grows much faster with the weight. The long diamond is 20 boxes long
//! and the short one a third of that, so that one of the two is near the hollow one on a thin line and on a heavy one.

/// The bases of the size classes, inches; the last, 6, is the colossal one, which no file's size is read as.
const BASES: [f64; 7] = [0.02, 0.025, 0.035, 0.045, 0.055, 0.125, 0.25];
/// The classes a file's size is read as.
const CLASSES: std::ops::Range<u8> = 0..6;
/// The long diamond is kept where a class of it is within this share of the hollow diamond's length.
const NEAR: f64 = 0.125;

/// One of DiaCraft's two filled diamonds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Diamond {
    /// Twenty boxes long: the one the UML compositions have.
    Long,
    /// A third as long.
    Short,
}

impl Diamond {
    /// How many heights of its alignment box it is long.
    pub const fn boxes(self) -> f64 {
        match self {
            Diamond::Long => 20.0,
            Diamond::Short => 20.0 / 3.0,
        }
    }
}

fn base(class: u8) -> f64 {
    BASES.get(usize::from(class)).copied().unwrap_or(BASES[2])
}

/// How long, inches on paper, the hollow diamond of size class `class` is on a line of `weight` inches.
fn hollow_length(class: u8, weight: f64) -> f64 {
    4.5 * (base(class) + weight)
}

/// How long, inches on paper, the filled diamond `diamond` of size class `class` is on a line of `weight` inches.
fn filled_length(diamond: Diamond, class: u8, weight: f64) -> f64 {
    diamond.boxes() * weight * (base(class) + weight) / (base(2) + weight)
}

/// The filled diamond and the size class that are as long as the hollow diamond of class `class` on a line of `weight` inches: the long one where a class of it is within an eighth,
/// else whichever is nearer, the smaller class of two as near. A weight that is no number above 0 draws neither: the long one, at `class`.
pub fn filled_diamond_for(class: u8, weight: f64) -> (Diamond, u8) {
    if !(weight > 0.0 && weight.is_finite()) {
        return (Diamond::Long, class);
    }
    let wanted = hollow_length(class, weight);
    let off = |diamond, class| (filled_length(diamond, class, weight) - wanted).abs();
    let nearest = |diamond| CLASSES.min_by(|a, b| off(diamond, *a).total_cmp(&off(diamond, *b))).unwrap_or(class);
    let (long, short) = (nearest(Diamond::Long), nearest(Diamond::Short));
    let (long_off, short_off) = (off(Diamond::Long, long), off(Diamond::Short, short));
    if long_off <= NEAR * wanted || long_off <= short_off { (Diamond::Long, long) } else { (Diamond::Short, short) }
}

/// The size class of the hollow diamond that a save says for the filled diamond `diamond` of class `class`, so that [`filled_diamond_for`] gives the two again when the file is
/// read: of several that do, the one as near in length. Where none does (a class a person chose), the one that is read back as nearest in length.
pub fn said_diamond_class(diamond: Diamond, class: u8, weight: f64) -> u8 {
    let wanted = filled_length(diamond, class, weight);
    let off = |said| {
        let (read, as_class) = filled_diamond_for(said, weight);
        let other = (read, as_class) != (diamond, class);
        let length = if other { filled_length(read, as_class, weight) } else { hollow_length(said, weight) };
        (other, (length - wanted).abs())
    };
    CLASSES
        .min_by(|a, b| {
            let (a, b) = (off(*a), off(*b));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
        })
        .unwrap_or(class)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/diamond_fit/tests.rs"]
mod tests;
