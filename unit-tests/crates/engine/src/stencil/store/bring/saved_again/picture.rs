//! The pictures that the shapes of the made-up masters show.

use diacraft_testkit::package::cell;
use diacraft_testkit::picture::{SVG_RED, webp_2x2};
use diacraft_testkit::scenejson_media::{jpeg, png};
use proptest::prelude::*;

use super::made::{Said, said};

pub(super) const KINDS: [Kind; 8] = [
    Kind { extension: "png", content_type: "image/png", bytes: png, compression: "PNG" },
    Kind { extension: "jpeg", content_type: "image/jpeg", bytes: jpeg, compression: "JPEG" },
    Kind { extension: "svg", content_type: "image/svg+xml", bytes: || SVG_RED.to_vec(), compression: "PNG" },
    Kind { extension: "webp", content_type: "image/webp", bytes: webp_2x2, compression: "PNG" },
    Kind { extension: "gif", content_type: "image/gif", bytes: || GIF.to_vec(), compression: "GIF" },
    Kind { extension: "bmp", content_type: "image/bmp", bytes: bmp, compression: "DIB" },
    Kind { extension: "tiff", content_type: "image/tiff", bytes: || b"II*\0\x08\0\0\0\0\0\0\0\0\0".to_vec(), compression: "TIFF" },
    Kind { extension: "emf", content_type: "image/x-emf", bytes: emf, compression: "EMF" },
];

/// A GIF of one pixel.
const GIF: &[u8] = b"GIF89a\x01\0\x01\0\x80\0\0\xff\0\0\0\0\0!\xf9\x04\0\0\0\0\0,\0\0\0\0\x01\0\x01\0\0\x02\x02D\x01\0;";

/// A kind of picture: its part, its bytes, and what a file says of it.
pub(super) struct Kind {
    pub(super) extension: &'static str,
    pub(super) content_type: &'static str,
    pub(super) bytes: fn() -> Vec<u8>,
    compression: &'static str,
}

/// A picture of a shape: its place in [`KINDS`], whether the shape says its compression, and the cells of its box.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Picture {
    pub(super) kind: usize,
    pub(super) says: bool,
    pub(super) boxed: Vec<Said>,
}

impl Picture {
    pub(super) fn cells(&self) -> String {
        let cells = [("ImgOffsetX", "Width"), ("ImgOffsetY", "Height"), ("ImgWidth", "Width"), ("ImgHeight", "Height")];
        cells.iter().zip(&self.boxed).map(|((name, of), said)| said.cell(name, of, 1.0)).collect::<String>() + &cell("LinePattern", "0")
    }

    pub(super) fn element(&self) -> String {
        let kind = &KINDS[self.kind];
        let (bitmap, says) = (if kind.extension == "emf" { "EnhMetaFile" } else { "Bitmap" }, self.says && kind.extension != "emf");
        let compression = if says { format!(" CompressionType=\"{}\"", kind.compression) } else { String::new() };
        format!("<ForeignData ForeignType=\"{bitmap}\"{compression}><Rel r:id=\"rId{}\"/></ForeignData>", self.kind + 1)
    }
}

/// A BMP of one blue pixel.
fn bmp() -> Vec<u8> {
    let mut out = b"BM".to_vec();
    for number in [58u32, 0, 54, 40, 1, 1, 1 | (24 << 16), 0, 4, 2835, 2835, 0, 0, 0x00ff_0000] {
        out.extend_from_slice(&number.to_le_bytes());
    }
    out
}

/// The header of an EMF and its last record, with nothing drawn between them.
fn emf() -> Vec<u8> {
    let header = [1u32, 88, 0, 0, 10, 10, 0, 0, 1000, 1000, 0x464D_4520, 0x0001_0000, 108, 2, 1, 0, 0, 0, 100, 100, 100, 100];
    header.iter().chain(&[14, 20, 0, 16, 20]).flat_map(|number| number.to_le_bytes()).collect()
}

pub(super) fn picture() -> impl Strategy<Value = Picture> {
    (0..KINDS.len(), any::<bool>(), prop::collection::vec(said(), 4)).prop_map(|(kind, says, boxed)| Picture { kind, says, boxed })
}
