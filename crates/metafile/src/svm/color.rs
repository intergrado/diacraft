//! The colours of a StarView metafile: the four bytes of an action, and the named or three-part colour of gradients and hatches.

use super::cursor::Cursor;

/// The colour that means no colour.
const NONE: u32 = 0xFFFF_FFFF;
/// The bit of an old colour's name that says its parts follow.
const PARTS_FOLLOW: u16 = 0x8000;

/// A colour `0xTTRRGGBB` as red, green, blue and alpha; `Some(None)` for no colour.
pub(super) fn color(c: &mut Cursor) -> Option<Option<[u8; 4]>> {
    let value = c.u32()?;
    let [b, g, r, transparency] = value.to_le_bytes();
    Some((value != NONE).then_some([r, g, b, 255 - transparency]))
}

/// A colour and the flag that says whether it is on: `None` when it is off or no colour.
pub(super) fn switched(c: &mut Cursor) -> Option<Option<[u8; 4]>> {
    let color = color(c)?;
    let on = c.flag()?;
    Some(color.filter(|_| on))
}

/// An old colour: a name, and three 16-bit parts after it when the name says so.
pub(super) fn old_color(c: &mut Cursor) -> Option<[u8; 3]> {
    let name = c.u16()?;
    if name & PARTS_FOLLOW == 0 {
        return Some(named(name));
    }
    let mut parts = [0; 3];
    for part in &mut parts {
        [_, *part] = c.u16()?.to_le_bytes();
    }
    Some(parts)
}

/// The colour of an index.
fn named(name: u16) -> [u8; 3] {
    let value: u32 = match name {
        1 => 0x00_0080,
        2 => 0x00_8000,
        3 => 0x00_8080,
        4 => 0x80_0000,
        5 => 0x80_0080,
        6 => 0x80_8000,
        7 | 27 => 0x80_8080,
        8 | 25 | 28 => 0xC0_C0C0,
        9 => 0x00_00FF,
        10 => 0x00_FF00,
        11 => 0x00_FFFF,
        12 => 0xFF_0000,
        13 => 0xFF_00FF,
        14 => 0xFF_FF00,
        15 | 16 | 18 | 21 | 23 | 26 | 29 => 0xFF_FFFF,
        _ => 0,
    };
    let [_, r, g, b] = value.to_be_bytes();
    [r, g, b]
}
