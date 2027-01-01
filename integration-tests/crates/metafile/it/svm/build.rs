//! StarView metafiles composed in code, in the layout: a frame of 400 by 300 hundredths of a millimeter.

/// A block.
pub fn block(version: u16, body: &[u8]) -> Vec<u8> {
    let mut out = version.to_le_bytes().to_vec();
    out.extend(u32::try_from(body.len()).unwrap().to_le_bytes());
    out.extend_from_slice(body);
    out
}

/// An action: its number and its block.
pub fn action(kind: u16, version: u16, body: &[u8]) -> Vec<u8> {
    let mut out = kind.to_le_bytes().to_vec();
    out.extend(block(version, body));
    out
}

pub fn i32s(values: &[i32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

pub fn u16s(values: &[u16]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

pub fn u32s(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A map mode block of the unit, the origin and a scale of `num` over `den` on both axes.
pub fn map_mode(unit: u16, origin: [i32; 2], num: i32, den: i32) -> Vec<u8> {
    block(1, &[u16s(&[unit]), i32s(&origin), i32s(&[num, den, num, den]), vec![0]].concat())
}

/// A file of 400 by 300 hundredths of a millimeter whose header says it has `count` actions.
pub fn file_counted(actions: &[Vec<u8>], count: u32) -> Vec<u8> {
    let header = [u32s(&[0]), map_mode(0, [0, 0], 1, 1), i32s(&[400, 300]), u32s(&[count])].concat();
    let mut out = b"VCLMTF".to_vec();
    out.extend(block(1, &header));
    actions.iter().for_each(|a| out.extend_from_slice(a));
    out
}

pub fn file(actions: &[Vec<u8>]) -> Vec<u8> {
    file_counted(actions, u32::try_from(actions.len()).unwrap())
}

pub fn line_color(argb: u32, on: u8) -> Vec<u8> {
    action(132, 1, &[u32s(&[argb]), vec![on]].concat())
}

pub fn fill_color(argb: u32) -> Vec<u8> {
    action(133, 1, &[u32s(&[argb]), vec![1]].concat())
}

pub fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Vec<u8> {
    action(103, 1, &i32s(&[left, top, right, bottom]))
}

/// A polygon as the fields of an action hold it.
pub fn polygon(points: &[[i32; 2]]) -> Vec<u8> {
    let mut out = u16s(&[u16::try_from(points.len()).unwrap()]);
    out.extend(points.iter().flat_map(|p| i32s(p)));
    out
}

/// A font action: a family, a height and the character set of the texts after it.
pub fn font(family: &str, height: i32, charset: u16) -> Vec<u8> {
    let name = |text: &str| [u16s(&[u16::try_from(text.len()).unwrap()]), text.as_bytes().to_vec()].concat();
    let fields = [name(family), name(""), i32s(&[0, height]), u16s(&[charset, 5, 2, 5, 0, 0, 0, 1033, 0]), vec![0, 0, 0, 0, 0, 0]];
    action(138, 1, &block(2, &fields.concat()))
}

/// A wide text: a count and UTF-16 units.
pub fn wide(text: &str) -> Vec<u8> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out = u16s(&[u16::try_from(units.len()).unwrap()]);
    out.extend(u16s(&units));
    out
}

/// A text with places (113, version 2) at a point, with a wide text. The narrow one is empty, in the form the character set `0xFFFF`
/// asks for.
pub fn placed_text(at: [i32; 2], text: &str, places: &[i32]) -> Vec<u8> {
    let count = u32::try_from(places.len()).unwrap();
    let fields = [i32s(&at), u32s(&[0]), u16s(&[0, 0xFFFF]), u32s(&[count]), i32s(places), wide(text)];
    action(113, 2, &fields.concat())
}

/// An info header of a bitmap of 40 bytes.
pub fn info_header(width: i32, height: i32, bits: u16, compression: u32, image: u32, used: u32) -> Vec<u8> {
    [u32s(&[40]), i32s(&[width, height]), u16s(&[1, bits]), u32s(&[compression, image, 0, 0, used, 0])].concat()
}

/// A bitmap whose rows stand in a zlib stream that claims to unpack to `plain` bytes.
pub fn packed_bitmap(width: i32, height: i32, bits: u16, used: u32, plain: u32, stream: &[u8]) -> Vec<u8> {
    let mut out = b"BM".to_vec();
    out.extend([0; 12]);
    out.extend(info_header(width, height, bits, 0x0100_4453, 0, used));
    out.extend(u32s(&[u32::try_from(stream.len()).unwrap(), plain, 0]));
    out.extend_from_slice(stream);
    out
}
