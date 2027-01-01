//! The two forms of a Windows metafile: **with the placeable record**, 22 bytes that say its box and how many of its units make an inch, as a `.wmf` file has it, and **without it**, as a VSDX file holds
//! one, whose `ForeignData` says the size (MS-WMF §2.3.2.3). The records are the same in both.

use diacraft_doc::ForeignData;

/// The first four bytes of the record.
const KEY: [u8; 4] = [0xD7, 0xCD, 0xC6, 0x9A];

/// The bytes of the record.
const RECORD: usize = 22;

/// How the standard header of a metafile begins: its kind, in memory or on disk, and its nine words.
const HEADERS: [[u8; 4]; 2] = [[1, 0, 9, 0], [2, 0, 9, 0]];

const HUNDREDTHS_PER_INCH: f64 = 2_540.0;

/// The units to the inch of a record whose box is not the window's.
const PLAIN_UNITS: u16 = 1_000;

/// The mapping modes whose extents are a size in hundredths of a millimetre (MS-WMF `METAFILEPICT`): isotropic and anisotropic.
const SIZED_MODES: [&str; 2] = ["7", "8"];

/// The width and the height of a picture, in hundredths of a millimetre.
pub(crate) type Extents = [u32; 2];

/// The metafile `bytes` without its placeable record, and the size the record says. `None` for bytes with no such record, for one that says no size, and for a metafile whose records set no window: the box
/// of the record is then all that says where it draws.
pub(crate) fn without_record(bytes: &[u8]) -> Option<(&[u8], Extents)> {
    let rest = bytes.strip_prefix(&KEY).and_then(|_| bytes.get(RECORD..)).filter(|rest| begins_as_a_metafile(rest))?;
    has_a_window(rest).then_some(())?;
    let size = diacraft_metafile::natural_size_inches(bytes)?;
    Some((rest, [hundredths(size[0])?, hundredths(size[1])?]))
}

/// The metafile `bytes`, which has no placeable record, with one that says the size `extents`. `None` for any other bytes, for a size that no record can say, and for a metafile
/// whose records set no window: it is drawn by the box round what it draws, which is not known here.
pub(crate) fn with_record(bytes: &[u8], extents: Extents) -> Option<Vec<u8>> {
    if !begins_as_a_metafile(bytes) || !has_a_window(bytes) {
        return None;
    }
    let inches = extents.map(|extent| f64::from(extent) / HUNDREDTHS_PER_INCH);
    let (corners, units) = window_box(bytes, inches).or_else(|| plain_box(inches))?;
    let mut out = Vec::with_capacity(RECORD.checked_add(bytes.len())?);
    out.extend_from_slice(&KEY);
    // The handle, the box, the units to the inch and a reserved word.
    out.extend_from_slice(&[0, 0]);
    corners.iter().for_each(|corner| out.extend_from_slice(&corner.to_le_bytes()));
    out.extend_from_slice(&units.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    let sum = out.as_chunks::<2>().0.iter().fold(0, |sum, word| sum ^ u16::from_le_bytes(*word));
    out.extend_from_slice(&sum.to_le_bytes());
    out.extend_from_slice(bytes);
    Some(out)
}

/// The size that `foreign` says of a metafile that says none itself: its extents, where its mapping mode makes them a size.
pub(crate) fn stated_extents(foreign: &ForeignData) -> Option<Extents> {
    let bytes = &foreign.picture.as_ref()?.bytes;
    if !begins_as_a_metafile(bytes) || !foreign.attr("MappingMode").is_some_and(|mode| SIZED_MODES.contains(&mode.trim())) {
        return None;
    }
    let extent = |name: &str| foreign.attr(name)?.trim().parse::<u32>().ok().filter(|extent| *extent > 0);
    Some([extent("ExtentX")?, extent("ExtentY")?])
}

/// The size of [`stated_extents`] in inches.
pub(crate) fn stated_inches(foreign: &ForeignData) -> Option<(f64, f64)> {
    let [width, height] = stated_extents(foreign)?.map(|extent| f64::from(extent) / HUNDREDTHS_PER_INCH);
    Some((width, height))
}

fn begins_as_a_metafile(bytes: &[u8]) -> bool {
    HEADERS.iter().any(|header| bytes.starts_with(header))
}

fn has_a_window(bytes: &[u8]) -> bool {
    diacraft_metafile::wmf_window(bytes).is_some_and(|[_, extent]| extent.iter().all(|side| *side != 0.0))
}

/// `inches` in hundredths of a millimetre, at least one. `None` past what an attribute may hold.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is held between 1 and the largest signed 32-bit number")]
fn hundredths(inches: f64) -> Option<u32> {
    let extent = (inches * HUNDREDTHS_PER_INCH).round().max(1.0);
    (extent <= f64::from(i32::MAX)).then_some(extent as u32)
}

/// The box of the window that the records set, and the units by which it is `inches` large. `None` where the two sides ask for units that differ, or for more than a record holds.
fn window_box(bytes: &[u8], inches: [f64; 2]) -> Option<([i16; 4], u16)> {
    let [origin, extent] = diacraft_metafile::wmf_window(bytes)?;
    let sides = [(extent[0].abs(), inches[0]), (extent[1].abs(), inches[1])];
    // The size is in whole hundredths, so the units come out a little beside a whole number, and least so by the longer side.
    let (long, size) = if inches[0] >= inches[1] { sides[0] } else { sides[1] };
    let units = (long / size).round();
    let is_near = |(long, size): &(f64, f64)| (long / units - size).abs() * HUNDREDTHS_PER_INCH <= 1.0;
    if !units.is_finite() || units < 1.0 || !sides.iter().all(is_near) {
        return None;
    }
    let ends = [origin[0], origin[1], origin[0] + extent[0], origin[1] + extent[1]];
    let [left, top, right, bottom] = ends.map(word);
    Some(([left?, top?, right?, bottom?], unsigned(units)?))
}

/// A box from 0, 0 that is `inches` large, with as many units to the inch as it has room for.
fn plain_box(inches: [f64; 2]) -> Option<([i16; 4], u16)> {
    let longest = inches[0].max(inches[1]);
    let units = unsigned((f64::from(i16::MAX) / longest).floor().min(f64::from(PLAIN_UNITS))).filter(|units| *units > 0)?;
    let [right, bottom] = inches.map(|side| word((side * f64::from(units)).round().max(1.0)));
    Some(([0, 0, right?, bottom?], units))
}

#[expect(clippy::cast_possible_truncation, reason = "the number is held to those of a signed 16-bit word")]
fn word(number: f64) -> Option<i16> {
    (f64::from(i16::MIN)..=f64::from(i16::MAX)).contains(&number).then_some(number as i16)
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is held to those of an unsigned 16-bit word")]
fn unsigned(number: f64) -> Option<u16> {
    (0.0..=f64::from(u16::MAX)).contains(&number).then_some(number as u16)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/pictures/placeable/tests.rs"]
mod tests;
