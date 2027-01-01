//! The tables that make a [`SynthFont`](super::SynthFont) a variable font of one axis.
//!
//! **The weight can be read from every number.** At `w` on the axis the box of a glyph is `w - own` units wider than with nothing set, and
//! so is its advance. The ascent is a quarter of that higher where the font says so, and a pair kerns by its number with nothing set and by
//! twice that at the heavy end.

/// 1 in the 2.14 bits of a normalized number.
const ONE: i16 = 0x4000;

/// The one axis of a variable test font.
#[derive(Clone, Copy, Debug)]
pub struct WeightAxis {
    /// The axis' tag: `wght`, unless a test wants a font that varies by something else.
    pub tag: [u8; 4],
    /// The ends of the axis, and where the font is with nothing set.
    pub least: i16,
    pub own: i16,
    pub most: i16,
    /// Does an `HVAR` table say the advances? Without one they follow from the outlines' own table.
    pub advances: bool,
    /// Does an `MVAR` table move the ascent?
    pub ascent: bool,
}

/// One side of the axis: from the default to an end.
struct Side {
    /// Where the change starts, is whole and ends, in the axis' normalized numbers of 2.14 bits.
    region: [i16; 3],
    /// How far the end is from the default, in the axis' own numbers.
    reach: i16,
}

impl WeightAxis {
    /// An axis of weight, with an `HVAR` table and no `MVAR`.
    pub fn new(least: i16, own: i16, most: i16) -> WeightAxis {
        WeightAxis { tag: *b"wght", least, own, most, advances: true, ascent: false }
    }

    /// The tables of the axis for glyphs of `points` points each, in glyph order, where a glyph of four is a box whose right side moves.
    /// `kern` holds pairs of glyphs, sorted, with what they kern by.
    pub(super) fn tables(&self, points: &[u16], kern: &[(u16, u16, i16)]) -> Vec<([u8; 4], Vec<u8>)> {
        let mut tables = vec![(*b"fvar", self.fvar()), (*b"gvar", self.gvar(points))];
        if self.advances {
            tables.push((*b"HVAR", self.hvar(points.len())));
        }
        if self.ascent {
            tables.push((*b"MVAR", self.mvar()));
        }
        if !kern.is_empty() {
            tables.push((*b"GPOS", gpos(kern)));
            tables.push((*b"GDEF", self.gdef(kern)));
        }
        tables
    }

    fn sides(&self) -> Vec<Side> {
        let heavy = Side { region: [0, ONE, ONE], reach: self.most - self.own };
        let light = Side { region: [-ONE, -ONE, 0], reach: self.least - self.own };
        [heavy, light].into_iter().filter(|side| side.reach != 0).collect()
    }

    fn fvar(&self) -> Vec<u8> {
        let mut t = words(&[1, 0, 16, 2, 1, 20, 0, 8]);
        t.extend_from_slice(&self.tag);
        for v in [self.least, self.own, self.most] {
            t.extend((i32::from(v) << 16).to_be_bytes());
        }
        // No flags, and the name of the axis is the family's.
        t.extend(words(&[0, 1]));
        t
    }

    /// The outlines' table: for each glyph one set of numbers for each side of the axis, which move all its points and the four that stand
    /// for its box.
    fn gvar(&self, points: &[u16]) -> Vec<u8> {
        let glyphs: Vec<Vec<u8>> = points.iter().map(|n| self.glyph_changes(*n)).collect();
        let header = 20 + 4 * (glyphs.len() + 1);
        let mut t = words(&[1, 0, 1, 0]);
        t.extend(long(header));
        // The glyphs, and a flag for offsets of four bytes.
        t.extend(words(&[count(glyphs.len()), 1]));
        t.extend(long(header));
        let mut offset = 0;
        for glyph in &glyphs {
            t.extend(long(offset));
            offset += glyph.len();
        }
        t.extend(long(offset));
        t.extend(glyphs.concat());
        t
    }

    fn glyph_changes(&self, points: u16) -> Vec<u8> {
        let sides = self.sides();
        let changes: Vec<Vec<u8>> = sides.iter().map(|side| all_points_right(points, side.reach)).collect();
        let mut t = words(&[count(sides.len()), 4 + 6 * count(sides.len())]);
        for (side, change) in sides.iter().zip(&changes) {
            // The set brings its own place on the axis, and its own points.
            t.extend(words(&[count(change.len()), 0x8000 | 0x2000]));
            t.extend(side.region[1].to_be_bytes());
        }
        t.extend(changes.concat());
        t.resize(t.len().next_multiple_of(4), 0);
        t
    }

    /// The advances' table: the numbers of a glyph stand at its own number.
    fn hvar(&self, glyphs: usize) -> Vec<u8> {
        let mut t = words(&[1, 0]);
        for offset in [20, 0, 0, 0] {
            t.extend(long(offset));
        }
        t.extend(self.store(&vec![1.0; glyphs]));
        t
    }

    /// The table of the font's own numbers, with the ascent of its lines.
    fn mvar(&self) -> Vec<u8> {
        let mut t = words(&[1, 0, 0, 8, 1, 20]);
        t.extend_from_slice(b"hasc");
        t.extend(words(&[0, 0]));
        t.extend(self.store(&[0.25]));
        t
    }

    /// The table that holds what the pairs' numbers in `GPOS` point at.
    fn gdef(&self, kern: &[(u16, u16, i16)]) -> Vec<u8> {
        let mut t = words(&[1, 3, 0, 0, 0, 0, 0]);
        t.extend(long(18));
        let heavy = f64::from(self.most - self.own).max(1.0);
        let shares: Vec<f64> = kern.iter().map(|(_, _, by)| f64::from(*by) / heavy).collect();
        t.extend(self.store(&shares));
        t
    }

    /// A store of one list of numbers: each moves by its share of how far the axis is from the default.
    fn store(&self, shares: &[f64]) -> Vec<u8> {
        let sides = self.sides();
        let regions: Vec<u8> = sides.iter().flat_map(|side| side.region).flat_map(i16::to_be_bytes).collect();
        let list = [words(&[1, count(sides.len())]), regions].concat();
        let mut data = words(&[count(shares.len()), count(sides.len()), count(sides.len())]);
        data.extend((0..count(sides.len())).flat_map(u16::to_be_bytes));
        for share in shares {
            data.extend(sides.iter().flat_map(|side| whole(share * f64::from(side.reach)).to_be_bytes()));
        }
        let mut t = words(&[1]);
        t.extend(long(12));
        t.extend(words(&[1]));
        t.extend(long(12 + list.len()));
        t.extend(list);
        t.extend(data);
        t
    }
}

/// Packed numbers for every point of a glyph and the four of its box: the right side of a box moves by `by`, and so does the advance.
fn all_points_right(points: u16, by: i16) -> Vec<u8> {
    let mut across: Vec<i16> = if points == 4 { vec![0, 0, by, by] } else { vec![0; usize::from(points)] };
    across.extend([0, by, 0, 0]);
    let last = u8::try_from(across.len() - 1).unwrap_or(0x3F);
    // All the points; then across in words, and none up or down.
    let mut t = vec![0, 0x40 | last];
    t.extend(across.iter().flat_map(|v| v.to_be_bytes()));
    t.push(0x80 | last);
    t
}

/// A `GPOS` table of one `kern` lookup, whose every number follows the axis: the `i`th pair by the `i`th numbers of `GDEF`.
fn gpos(kern: &[(u16, u16, i16)]) -> Vec<u8> {
    let mut firsts: Vec<u16> = kern.iter().map(|(first, _, _)| *first).collect();
    firsts.dedup();
    let sets: Vec<Vec<u8>> = firsts
        .iter()
        .map(|first| {
            let pairs: Vec<(usize, &(u16, u16, i16))> = kern.iter().enumerate().filter(|(_, (f, _, _))| f == first).collect();
            let mut set = words(&[count(pairs.len())]);
            for (at, (_, (_, second, by))) in pairs.iter().enumerate() {
                set.extend(second.to_be_bytes());
                set.extend(by.to_be_bytes());
                set.extend(count(2 + 6 * pairs.len() + 6 * at).to_be_bytes());
            }
            set.extend(pairs.iter().flat_map(|(index, _)| words(&[0, count(*index), 0x8000])));
            set
        })
        .collect();
    let header = 10 + 2 * sets.len();
    let coverage = [words(&[1, count(firsts.len())]), words(&firsts)].concat();
    // The advance of the first glyph, and where what moves it stands.
    let mut pairs = words(&[1, count(header), 0x0044, 0, count(sets.len())]);
    let mut offset = header + coverage.len();
    for set in &sets {
        pairs.extend(count(offset).to_be_bytes());
        offset += set.len();
    }
    super::layout_table(*b"kern", 2, &[pairs, coverage, sets.concat()].concat())
}

fn words(v: &[u16]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_be_bytes()).collect()
}

fn long(v: usize) -> [u8; 4] {
    u32::try_from(v).unwrap_or(u32::MAX).to_be_bytes()
}

fn count(v: usize) -> u16 {
    u16::try_from(v).unwrap_or(u16::MAX)
}

#[expect(clippy::cast_possible_truncation, reason = "a share of an axis' reach is at most the reach, which is an i16")]
fn whole(v: f64) -> i16 {
    v.round() as i16
}
