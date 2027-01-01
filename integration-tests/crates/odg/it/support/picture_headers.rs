//! Pictures for the tests of a picture's own size, composed by hand from each format's published header: as much of the file as a reader of its header looks at.

use std::io::Write;

/// A PNG of `width` by `height` pixels, with `pHYs` of `(x, y, unit)` dots when given.
pub fn png(width: u32, height: u32, phys: Option<(u32, u32, u8)>) -> Vec<u8> {
    let chunk = |kind: &[u8; 4], data: &[u8]| {
        let mut out = (data.len() as u32).to_be_bytes().to_vec();
        out.extend(kind);
        out.extend(data);
        let mut crc = crc32fast::Hasher::new();
        crc.update(kind);
        crc.update(data);
        out.extend(crc.finalize().to_be_bytes());
        out
    };
    let mut header = width.to_be_bytes().to_vec();
    header.extend(height.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]);
    let mut raw = Vec::new();
    for row in 0..height {
        raw.push(0);
        for column in 0..width {
            raw.extend([(row % 256) as u8, (column % 256) as u8, 128]);
        }
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&raw).unwrap();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    out.extend(chunk(b"IHDR", &header));
    if let Some((x, y, unit)) = phys {
        let mut data = x.to_be_bytes().to_vec();
        data.extend(y.to_be_bytes());
        data.push(unit);
        out.extend(chunk(b"pHYs", &data));
    }
    out.extend(chunk(b"IDAT", &z.finish().unwrap()));
    out.extend(chunk(b"IEND", &[]));
    out
}

/// The `APP1` segment of an Exif header that states `dpi` dots an inch.
fn exif(dpi: u32) -> Vec<u8> {
    let mut tiff = b"II\x2a\0\x08\0\0\0".to_vec();
    tiff.extend(3u16.to_le_bytes());
    let values = 8 + 2 + 3 * 12 + 4;
    for (tag, kind, value) in [(0x011A_u16, 5_u16, values as u32), (0x011B, 5, values as u32), (0x0128, 3, 2)] {
        tiff.extend(tag.to_le_bytes());
        tiff.extend(kind.to_le_bytes());
        tiff.extend(1u32.to_le_bytes());
        tiff.extend(value.to_le_bytes());
    }
    tiff.extend(0u32.to_le_bytes());
    tiff.extend(dpi.to_le_bytes());
    tiff.extend(1u32.to_le_bytes());
    let mut body = b"Exif\0\0".to_vec();
    body.extend(tiff);
    let mut out = vec![0xFF, 0xE1];
    out.extend((body.len() as u16 + 2).to_be_bytes());
    out.extend(body);
    out
}

/// A JPEG of `width` by `height` pixels, with the density `(unit, x, y)` of JFIF when given, and the Exif resolution `dpi` when given.
pub fn jpeg(width: u16, height: u16, jfif: Option<(u8, u16, u16)>, dpi: Option<u32>) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8];
    if let Some((unit, x, y)) = jfif {
        out.extend([0xFF, 0xE0, 0, 16]);
        out.extend(b"JFIF\0\x01\x02");
        out.push(unit);
        out.extend(x.to_be_bytes());
        out.extend(y.to_be_bytes());
        out.extend([0, 0]);
    }
    if let Some(dpi) = dpi {
        out.extend(exif(dpi));
    }
    out.extend([0xFF, 0xC0, 0, 11, 8]);
    out.extend(height.to_be_bytes());
    out.extend(width.to_be_bytes());
    out.extend([1, 1, 0x11, 0]);
    out.extend([0xFF, 0xD9]);
    out
}

/// A BMP of `width` by `height` pixels at `dots` dots a meter.
pub fn bmp(width: i32, height: i32, dots: i32) -> Vec<u8> {
    let mut out = b"BM".to_vec();
    for v in [54u32, 0, 54, 40] {
        out.extend(v.to_le_bytes());
    }
    out.extend(width.to_le_bytes());
    out.extend(height.to_le_bytes());
    out.extend([1, 0, 24, 0]);
    for v in [0, 0, dots, dots, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    out
}

/// A GIF with a screen of `width` by `height` pixels.
pub fn gif(width: u16, height: u16) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend(width.to_le_bytes());
    out.extend(height.to_le_bytes());
    out.extend([0, 0, 0, b';']);
    out
}

/// A WebP with a `VP8X` header of a canvas `width` by `height` pixels.
pub fn webp(width: u32, height: u32) -> Vec<u8> {
    let mut out = b"RIFF".to_vec();
    out.extend(22u32.to_le_bytes());
    out.extend(b"WEBPVP8X");
    out.extend(10u32.to_le_bytes());
    out.extend([0, 0, 0, 0]);
    out.extend(&(width - 1).to_le_bytes()[..3]);
    out.extend(&(height - 1).to_le_bytes()[..3]);
    out
}

/// A little-endian TIFF of `width` by `height` pixels, at `resolution` per unit (2 an inch, 3 a centimeter).
pub fn tiff(width: u32, height: u32, resolution: u32, unit: u16) -> Vec<u8> {
    let entries: u16 = 5;
    let values = 8 + 2 + u32::from(entries) * 12 + 4;
    let mut out = b"II\x2a\0\x08\0\0\0".to_vec();
    out.extend(entries.to_le_bytes());
    for (tag, kind, value) in [(256_u16, 4_u16, width), (257, 4, height), (282, 5, values), (283, 5, values), (296, 3, u32::from(unit))] {
        out.extend(tag.to_le_bytes());
        out.extend(kind.to_le_bytes());
        out.extend(1u32.to_le_bytes());
        out.extend(value.to_le_bytes());
    }
    out.extend(0u32.to_le_bytes());
    out.extend(resolution.to_le_bytes());
    out.extend(1u32.to_le_bytes());
    out
}

/// An SVG whose root has the attributes `said`.
pub fn svg(said: &str) -> Vec<u8> {
    format!("<?xml version=\"1.0\"?><!-- a drawing --><svg xmlns=\"http://www.w3.org/2000/svg\" {said}><rect width=\"1\" height=\"1\"/></svg>")
        .into_bytes()
}

/// An EMF whose frame is `width` by `height` hundredths of a millimeter.
pub fn emf(width: i32, height: i32) -> Vec<u8> {
    let mut out = Vec::new();
    for v in [1i32, 88, 0, 0, 100, 100, 0, 0, width, height] {
        out.extend(v.to_le_bytes());
    }
    out.extend(b" EMF");
    for v in [0x0001_0000u32, 108, 2, 0, 0, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    for v in [1000u32, 1000, 320, 320] {
        out.extend(v.to_le_bytes());
    }
    for v in [14u32, 20, 0, 16, 20] {
        out.extend(v.to_le_bytes());
    }
    out
}

/// A placeable WMF whose bounding box is `width` by `height` units of `per_inch` to the inch.
pub fn wmf(width: i16, height: i16, per_inch: u16) -> Vec<u8> {
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0];
    for v in [0, 0, width, height] {
        out.extend(v.to_le_bytes());
    }
    out.extend(per_inch.to_le_bytes());
    out.extend([0; 6]);
    out.extend([1, 0, 9, 0, 0, 3]);
    out.extend(12u32.to_le_bytes());
    out.extend([0; 8]);
    out.extend([3, 0, 0, 0, 0, 0]);
    out
}

/// A StarView metafile of the size `width` by `height` in the map unit `unit` (0 hundredths of a millimeter), with no action.
pub fn svm(width: i32, height: i32, unit: u16) -> Vec<u8> {
    let block = |version: u16, body: &[u8]| {
        let mut out = version.to_le_bytes().to_vec();
        out.extend((body.len() as u32).to_le_bytes());
        out.extend(body);
        out
    };
    let mut map = unit.to_le_bytes().to_vec();
    for v in [0i32, 0, 1, 1, 1, 1] {
        map.extend(v.to_le_bytes());
    }
    map.push(1);
    let mut header = 0u32.to_le_bytes().to_vec();
    header.extend(block(1, &map));
    header.extend(width.to_le_bytes());
    header.extend(height.to_le_bytes());
    header.extend(0u32.to_le_bytes());
    let mut out = b"VCLMTF".to_vec();
    out.extend(block(1, &header));
    out
}
