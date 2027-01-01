//! The running numbers of one shape's sketch: one sequence for the whole shape, from its seed and
//! its ID, which every side of every path draws from in turn. Nothing about it is random: a drawing that follows it looks the same each
//! time.

/// The multiplier of the sequence.
const MULTIPLIER: u32 = 1_103_515_245;
/// What the sequence adds after each multiplication.
const INCREMENT: u32 = 12_345;
/// The sequence is taken modulo 2^30: the low 30 bits of the wrapping arithmetic of a `u32`.
const MASK: u32 = (1 << 30) - 1;

/// The last number drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Numbers(u32);

impl Numbers {
    /// The start of a shape's sequence: the number after its `SketchSeed`, plus its ID, modulo 2^30.
    pub(crate) fn start(seed: u16, id: u32) -> Numbers {
        Numbers(next(u32::from(seed)).wrapping_add(id) & MASK)
    }

    /// The next number, which is used.
    pub(crate) fn draw(&mut self) -> u32 {
        self.0 = next(self.0);
        self.0
    }

    /// What `count` draws leave, found in as many steps as `count` has bits: for the sides of a shape that nothing draws, whose numbers
    /// go by all the same.
    pub(crate) fn skip(&mut self, count: u64) {
        // The map x -> a x + c, applied `count` times, is x -> A x + C with A and C built from the bits of `count`.
        let (mut a, mut c) = (MULTIPLIER, INCREMENT);
        let (mut total_a, mut total_c) = (1_u32, 0_u32);
        let mut left = count;
        while left > 0 {
            if left & 1 == 1 {
                total_a = total_a.wrapping_mul(a);
                total_c = total_c.wrapping_mul(a).wrapping_add(c);
            }
            c = c.wrapping_mul(a.wrapping_add(1));
            a = a.wrapping_mul(a);
            left >>= 1;
        }
        self.0 = total_a.wrapping_mul(self.0).wrapping_add(total_c) & MASK;
    }
}

fn next(x: u32) -> u32 {
    x.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT) & MASK
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/numbers/tests.rs"]
mod tests;
