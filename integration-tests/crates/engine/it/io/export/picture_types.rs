//! `file.export` writing each picture type: the files are read back by readers that know nothing of the writer (`png`, `zune-jpeg`,
//! `tiff`, `gif`, a reader of 24-bit BMP files here, and the metafile crate for EMF).

use std::path::Path;

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};
use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;

use crate::draw::copy::clip_picture::{bundled, rectangle};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run, snapshot};

/// The pixels of a picture read back.
pub(super) struct Raster {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgb: Vec<[u8; 3]>,
}

/// The page of R25: US Letter held upright with R, a red rectangle of 2 by 1 in whose pin is at (3, 5) in, and S, 1 by 1 in with its pin at
/// (6, 9) in.
pub(super) struct R25 {
    pub(super) s: Session,
    pub(super) r: u32,
}

impl Raster {
    /// The picture of the file, by the reader of what its name ends in.
    pub(super) fn of(name: &str, bytes: &[u8]) -> Raster {
        match name.rsplit('.').next().unwrap() {
            "png" => Raster::png(bytes),
            "jpg" | "jpeg" | "jpe" | "jfif" => Raster::jpeg(bytes),
            "gif" => Raster::gif(bytes),
            "tif" | "tiff" => Raster::tiff(bytes),
            "bmp" | "dib" => Raster::bmp(bytes),
            other => panic!("no reader of {other}"),
        }
    }

    pub(super) fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        self.rgb[usize::try_from(y * self.width + x).unwrap()]
    }

    fn png(bytes: &[u8]) -> Raster {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().expect("a PNG");
        let mut data = vec![0; reader.output_buffer_size().expect("a size")];
        let frame = reader.next_frame(&mut data).expect("a frame");
        let channels = frame.color_type.samples();
        let rgb = data[..frame.buffer_size()].chunks_exact(channels).map(|p| if channels < 3 { [p[0]; 3] } else { [p[0], p[1], p[2]] }).collect();
        Raster { width: frame.width, height: frame.height, rgb }
    }

    fn jpeg(bytes: &[u8]) -> Raster {
        let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB);
        let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), options);
        let data = decoder.decode().expect("a JPEG");
        let (width, height) = decoder.dimensions().expect("a size");
        let rgb = data.as_chunks::<3>().0.to_vec();
        Raster { width: u32::try_from(width).unwrap(), height: u32::try_from(height).unwrap(), rgb }
    }

    fn gif(bytes: &[u8]) -> Raster {
        let mut options = ::gif::DecodeOptions::new();
        options.set_color_output(::gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(bytes).expect("a GIF");
        let frame = decoder.read_next_frame().expect("a frame").expect("a frame");
        let rgb = frame.buffer.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]).collect();
        Raster { width: u32::from(frame.width), height: u32::from(frame.height), rgb }
    }

    fn tiff(bytes: &[u8]) -> Raster {
        let mut decoder = ::tiff::decoder::Decoder::new(std::io::Cursor::new(bytes)).expect("a TIFF");
        let (width, height) = decoder.dimensions().expect("a size");
        assert_eq!(decoder.colortype().expect("a colour type"), ::tiff::ColorType::RGB(8));
        let ::tiff::decoder::DecodingResult::U8(data) = decoder.read_image().expect("an image") else { panic!("not 8 bits") };
        Raster { width, height, rgb: data.as_chunks::<3>().0.to_vec() }
    }

    fn bmp(bytes: &[u8]) -> Raster {
        assert_eq!(&bytes[..2], b"BM");
        let le32 = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        assert_eq!(u16::from_le_bytes([bytes[28], bytes[29]]), 24, "24 bits a pixel");
        assert_eq!(le32(30), 0, "not compressed");
        let (width, height, start) = (le32(18), le32(22), usize::try_from(le32(10)).unwrap());
        let stride = usize::try_from((width * 3).div_ceil(4) * 4).unwrap();
        let mut rgb = Vec::new();
        for row in (0..usize::try_from(height).unwrap()).rev() {
            let line = &bytes[start + row * stride..][..usize::try_from(width * 3).unwrap()];
            rgb.extend(line.as_chunks::<3>().0.iter().map(|p| [p[2], p[1], p[0]]));
        }
        Raster { width, height, rgb }
    }
}

impl R25 {
    pub(super) fn new() -> R25 {
        let mut s = portrait();
        let r = red(&mut s, 2.0, 4.5, 2.0, 1.0);
        let square = rectangle(&mut s, 5.5, 8.5, 1.0, 1.0, "");
        run(&mut s, "shape.format", json!({"ids": [square], "weight": 0.75}));
        R25 { s, r }
    }

    /// The parameters of an export of R alone at a display of 120 pixels to the inch.
    pub(super) fn selected(&self) -> Value {
        json!({"scope": "selection", "shapes": [self.r], "screen_ppi": 120})
    }
}

/// An empty drawing whose page is US Letter held upright.
pub(super) fn portrait() -> Session {
    bundled();
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"page": 1, "width": 8.5, "height": 11}));
    s
}

/// A red rectangle on page 1 with its lower-left corner at `(x, y)` and a line of 0.0104 in (0.75 pt).
pub(super) fn red(s: &mut Session, x: f64, y: f64, w: f64, h: f64) -> u32 {
    let id = rectangle(s, x, y, w, h, "");
    run(s, "shape.format", json!({"ids": [id], "fill": "#ff0000", "weight": 0.75}));
    id
}

/// Exports to `name` in `dir`, and gives the answer and the bytes of the file.
pub(super) fn written(s: &mut Session, dir: &Dir, name: &str, mut params: Value) -> (Value, Vec<u8>) {
    params["path"] = json!(dir.path(name));
    let answer = run(s, "file.export", params);
    (answer, std::fs::read(dir.path(name)).expect("the file is written"))
}

/// An export that is refused in words holding `word`, and leaves no file.
pub(super) fn refuses(s: &mut Session, dir: &Dir, name: &str, mut params: Value, word: &str) {
    params["path"] = json!(dir.path(name));
    let error = s.execute("file.export", &params).expect_err("refused").to_string();
    assert!(error.contains(word), "{name} {params}: {error}");
    assert!(!Path::new(&dir.path(name)).exists(), "{name}: no file is left");
}

#[test]
fn every_raster_type_is_the_selected_rectangle_of_241_by_121_pixels() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let names = [("a.png", "png"), ("a.jpg", "jpg"), ("b.jpeg", "jpg"), ("c.jpe", "jpg"), ("d.jfif", "jpg"), ("a.gif", "gif")];
    let more = [("a.tif", "tiff"), ("b.tiff", "tiff"), ("a.bmp", "bmp"), ("b.dib", "bmp")];
    for (name, format) in names.into_iter().chain(more) {
        let params = drawing.selected();
        let (answer, bytes) = written(&mut drawing.s, &dir, name, params);
        assert_eq!(answer["format"], format, "{name}");
        assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(241), Some(121)), "{name}: {answer}");
        assert_eq!(answer["scope"], "selection", "{name}");
        assert_eq!(answer["ppi"], json!({"x": 120.0, "y": 120.0}), "{name}");
        let picture = Raster::of(name, &bytes);
        assert_eq!((picture.width, picture.height), (241, 121), "{name}");
        let middle = picture.pixel(120, 60);
        assert!(middle[0] > 220 && middle[1] < 40 && middle[2] < 40, "{name}: {middle:?} is red");
    }
}

#[test]
fn an_emf_of_the_selected_rectangle_is_its_true_size() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.emf", json!({"scope": "selection", "shapes": [drawing.r]}));
    assert_eq!(answer["format"], "emf");
    assert_eq!(answer["scope"], "selection");
    let near = |got: f64, want: f64| (got - want).abs() < 0.001;
    let (w, h) = (answer["part"]["width"].as_f64().unwrap(), answer["part"]["height"].as_f64().unwrap());
    assert!(near(w, 2.0104) && near(h, 1.0104), "{w} by {h}");
    diacraft_metafile::parse(&bytes).expect("the metafile reader reads it");
    // The header's frame is in hundredths of a millimeter.
    let le32 = |at: usize| i32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let across = f64::from(le32(32) - le32(24)) / 2540.0;
    let down = f64::from(le32(36) - le32(28)) / 2540.0;
    assert!((across - 2.0104).abs() < 0.002 && (down - 1.0104).abs() < 0.002, "{across} by {down}");
}

#[test]
fn a_wmf_of_the_selected_rectangle_is_its_true_size() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.wmf", json!({"scope": "selection", "shapes": [drawing.r]}));
    assert_eq!(answer["format"], "wmf");
    diacraft_metafile::parse(&bytes).expect("the metafile reader reads it");
    // The placeable header: its key, the box of the picture and how many units of the box make one inch.
    assert_eq!(bytes[..4], [0xd7, 0xcd, 0xc6, 0x9a]);
    let word = |at: usize| i16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let inch = f64::from(u16::from_le_bytes([bytes[14], bytes[15]]));
    let (across, down) = (f64::from(word(10) - word(6)) / inch, f64::from(word(12) - word(8)) / inch);
    assert!((across - 2.0104).abs() < 0.002 && (down - 1.0104).abs() < 0.002, "{across} by {down}");
}

#[test]
fn a_name_of_no_picture_type_is_refused_with_the_names_that_can_be_given() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for word in [".png", ".jpg", ".gif", ".tif", ".bmp", ".emf", ".wmf", ".svg", ".pdf"] {
        refuses(&mut drawing.s, &dir, "a.webp", json!({}), word);
    }
}

#[test]
fn a_picture_is_never_written_over_the_open_drawing_or_onto_a_folder() {
    let dir = Dir::new();
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="3"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let drawing_bytes = VsdxBuilder::new().page(PageSpec::new(1, "First").sheet(sheet)).build();
    for name in ["d.bmp", "d.emf", "d.jpg"] {
        std::fs::write(dir.path(name), &drawing_bytes).unwrap();
        let mut open = Session::isolated();
        run(&mut open, "file.open", json!({"path": dir.path(name)}));
        let error = open.execute("file.export", &json!({"path": dir.path(name)})).expect_err("the open drawing").to_string();
        assert!(error.contains("drawing's own file"), "{name}: {error}");
        assert_eq!(std::fs::read(dir.path(name)).unwrap(), drawing_bytes, "{name}: the drawing is as it was");
    }
    let mut drawing = R25::new();
    std::fs::create_dir(dir.path("folder.gif")).unwrap();
    let error = drawing.s.execute("file.export", &json!({"path": dir.path("folder.gif")})).expect_err("a folder").to_string();
    assert!(error.contains("folder"), "{error}");
    assert!(Path::new(&dir.path("folder.gif")).is_dir());
}

#[cfg(unix)]
#[test]
fn a_picture_is_never_written_through_a_link() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    std::fs::write(dir.path("other.txt"), b"another file").unwrap();
    std::os::unix::fs::symlink(dir.path("other.txt"), dir.path("l.emf")).unwrap();
    let error = drawing.s.execute("file.export", &json!({"path": dir.path("l.emf")})).expect_err("a link").to_string();
    assert!(error.contains("link"), "{error}");
    assert_eq!(std::fs::read(dir.path("other.txt")).unwrap(), b"another file");
}

#[test]
fn writing_a_picture_changes_nothing_in_the_drawing() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let before = snapshot(&drawing.s);
    let was_dirty = drawing.s.is_dirty();
    for name in ["a.jpg", "a.gif", "a.tif", "a.bmp", "a.emf"] {
        let params = drawing.selected();
        written(&mut drawing.s, &dir, name, if name.ends_with(".emf") { json!({}) } else { params });
    }
    let after = snapshot(&drawing.s);
    assert_eq!((after.document, after.revision, after.undo_steps), (before.document, before.revision, before.undo_steps));
    assert_eq!(drawing.s.is_dirty(), was_dirty);
}
