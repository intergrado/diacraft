//! **The sets of an outline that are painted one after the other**: the front, the top and the side of a cube from an `.odg`, each over the ones before it and
//! lighter or darker than the fill of the shape.
//!
//! The sections of a shape are filled together by odd crossings, which leaves a hole where a face lies on the figure. The row [`FACES_ROW`] of the `User` section says which set each `Geometry`
//! section is of and the shade of the set. A reader of a file makes it, and whoever paints the shape reads it; the shade is worked out from the fill the shape has then.

/// The name of the `User` row whose `Value` lists the faces.
pub const FACES_ROW: &str = "DiaCraftFaces";

/// The word after the shade of a set that a letter of its path shades, whose colour is worked out in another way ([`Shade::of_channels`]).
const BY_LETTER: &str = "letter";

/// How much lighter or darker than the fill of its shape a set is painted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shade {
    /// Per cent, from -100 to 100: lighter above 0, darker below.
    pub percent: i8,
    /// Whether a letter in the path says it, and not the type of the shape.
    pub by_letter: bool,
}

/// The set of subpaths a `Geometry` section is of, among those of the outline that are filled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    /// The number of the set, from 1, in the order they are painted.
    pub set: u16,
    pub shade: Shade,
}

impl Shade {
    /// The most a shade is, in per cent.
    const MOST: i8 = 100;

    /// The red, green and blue `[r, g, b]` of a fill in this shade.
    #[must_use]
    pub fn of_channels(self, channels: [u8; 3]) -> [u8; 3] {
        let share = u32::from(self.percent.unsigned_abs().min(Shade::MOST.unsigned_abs()));
        let left = 100_u32.saturating_sub(share);
        let most = channels.iter().copied().max().map_or(0, u32::from);
        channels.map(|channel| {
            let c = u32::from(channel);
            let shaded = match (self.percent < 0, self.by_letter) {
                (true, true) => c.saturating_mul(left) / 100,
                (true, false) => c.saturating_mul(left).saturating_add(50) / 100,
                (false, true) => c.saturating_add(share.saturating_mul(255_u32.saturating_sub(c)) / 100),
                (false, false) => lighter(c, most, share),
            };
            u8::try_from(shaded).unwrap_or(u8::MAX)
        })
    }
}

/// The channel `c` of a fill whose largest one is `most`, lighter by `share` per cent: the largest goes that share of the way to 255, and the others that share nearer to it.
fn lighter(c: u32, most: u32, share: u32) -> u32 {
    if most == 0 {
        return share.saturating_mul(255).saturating_add(50) / 100;
    }
    // In hundredths of a channel, and in hundredths of the largest one.
    let top = most.saturating_mul(100).saturating_add(share.saturating_mul(255_u32.saturating_sub(most)));
    let near = most.saturating_mul(100).saturating_sub(100_u32.saturating_sub(share).saturating_mul(most.saturating_sub(c)));
    let whole = most.saturating_mul(10_000);
    top.saturating_mul(near).saturating_add(whole / 2) / whole
}

/// The `Value` of the row for an outline whose sections are `faces`, in their order: `None` for one that is not filled.
#[must_use]
pub fn faces_text(faces: &[Option<Face>]) -> String {
    let entries: Vec<String> = faces
        .iter()
        .map(|face| match face {
            None => "-".to_owned(),
            Some(Face { set, shade: Shade { percent, by_letter: false } }) => format!("{set},{percent}"),
            Some(Face { set, shade: Shade { percent, by_letter: true } }) => format!("{set},{percent},{BY_LETTER}"),
        })
        .collect();
    entries.join(";")
}

/// The faces that the `Value` `text` of the row lists, for a shape of `sections` `Geometry` sections. `None` for another number of entries, and for a text that is no such list.
#[must_use]
pub fn read_faces(text: &str, sections: usize) -> Option<Vec<Option<Face>>> {
    // An entry is a character and its separator at the least.
    if sections == 0
        || text.len() < sections.saturating_mul(2).saturating_sub(1)
        || text.split(';').take(sections.saturating_add(1)).count() != sections
    {
        return None;
    }
    text.split(';').map(|entry| if entry == "-" { Some(None) } else { face(entry).map(Some) }).collect()
}

/// One entry: the number of the set, its shade and the word for a letter's.
fn face(entry: &str) -> Option<Face> {
    let mut parts = entry.split(',');
    let set = crate::digits::digits(parts.next()?).filter(|set| *set > 0)?;
    let shade = parts.next()?;
    let (is_darker, digits) = shade.strip_prefix('-').map_or((false, shade), |digits| (true, digits));
    let percent = crate::digits::digits::<i8>(digits).filter(|percent| *percent <= Shade::MOST)?;
    let percent = if is_darker { percent.checked_neg()? } else { percent };
    let by_letter = match (parts.next(), parts.next()) {
        (None, _) => false,
        (Some(BY_LETTER), None) => true,
        _ => return None,
    };
    Some(Face { set, shade: Shade { percent, by_letter } })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/outline_faces/tests.rs"]
mod tests;
