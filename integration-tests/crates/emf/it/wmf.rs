//! A part of a page as a Windows Metafile: the placeable record and the records, walked by hand, and what DiaCraft's own reader, which knows
//! nothing of the writer, makes of them.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the test's file offsets, counts and coordinates are small"
)]

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Cell, CellAddr, Document, ForeignData, Media, RowKey, SectionKey, Shape, ShapeType, Text, TextPart, Value};
use diacraft_emf::test_support::work;
use diacraft_emf::{EmfArea, EmfOptions, TextMode, export_area, is_nothing_drawn, wmf};
use diacraft_metafile::{Drawn, Image, Item, Paint, Picture, Seg};
use diacraft_render::export::ExportError;
use diacraft_render::{Limits, Renderer};
use kurbo::{BezPath, ParamCurve as _, ParamCurveNearest as _, Point, Rect, Shape as _};

use crate::support::read;

/// The units to the inch of a part no side of which passes 32,767 units.
const UNITS: f64 = 1440.0;

const POLYGON: u16 = 0x0324;
const POLYLINE: u16 = 0x0325;
const POLYPOLYGON: u16 = 0x0538;
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const MAGENTA: [u8; 4] = [255, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

/// One record: its function and its parameters as 16-bit words.
struct Rec {
    function: u16,
    params: Vec<u16>,
}

/// A walked file.
struct Walked {
    bbox: [i16; 4],
    inch: u16,
    objects: u16,
    records: Vec<Rec>,
}

fn set_at(shape: &mut Shape, addr: CellAddr, value: &str) {
    Arc::make_mut(&mut shape.sheet).set_cell(&addr, Cell::constant(Value::from_text(value))).unwrap();
}

fn set(shape: &mut Shape, name: &str, value: &str) {
    set_at(shape, CellAddr::direct(name), value);
}

/// A shape with its lower-left corner at (`x`, `y`), in inches, and nothing drawn yet.
fn shape(id: u32, x: f64, y: f64, w: f64, h: f64) -> Shape {
    let mut s = Shape::new(id);
    for (name, value) in [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", 0.0), ("LocPinY", 0.0), ("Angle", 0.0)] {
        set(&mut s, name, &value.to_string());
    }
    s
}

/// The rows of `Geometry` section 0.
fn geometry(shape: &mut Shape, rows: &[(&str, &[(&str, f64)])]) {
    for (i, (kind, cells)) in rows.iter().enumerate() {
        let key = RowKey::Ix(u32::try_from(i).unwrap());
        let section = SectionKey::new("Geometry", Some(0));
        Arc::make_mut(&mut shape.sheet).row_mut(&section, &key).unwrap().row_type = Some(Arc::from(*kind));
        for (name, value) in *cells {
            set_at(shape, CellAddr::in_row("Geometry", Some(0), key.clone(), name), &value.to_string());
        }
    }
}

fn polygon(id: u32, x: f64, y: f64, w: f64, h: f64, corners: &[(f64, f64)]) -> Shape {
    let mut s = shape(id, x, y, w, h);
    let mut rows: Vec<(&str, Vec<(&str, f64)>)> = Vec::new();
    for (i, (px, py)) in corners.iter().enumerate() {
        rows.push((if i == 0 { "MoveTo" } else { "LineTo" }, vec![("X", *px), ("Y", *py)]));
    }
    let rows: Vec<(&str, &[(&str, f64)])> = rows.iter().map(|(k, c)| (*k, c.as_slice())).collect();
    geometry(&mut s, &rows);
    s
}

fn rect(id: u32, x: f64, y: f64, w: f64, h: f64) -> Shape {
    polygon(id, x, y, w, h, &[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)])
}

/// `count` small green rectangles inside the part, with no outline.
fn rectangles(count: u32) -> Vec<Shape> {
    (1..=count)
        .map(|id| {
            let mut r = rect(id, 1.4, 1.4, 0.05, 0.05);
            set(&mut r, "FillForegnd", "#00C000");
            set(&mut r, "LinePattern", "0");
            r
        })
        .collect()
}

fn ellipse_rows(shape: &mut Shape, w: f64, h: f64) {
    geometry(shape, &[("Ellipse", &[("X", w / 2.0), ("Y", h / 2.0), ("A", w), ("B", h / 2.0), ("C", w / 2.0), ("D", h)])]);
}

fn ellipse(id: u32, x: f64, y: f64, w: f64, h: f64) -> Shape {
    let mut s = shape(id, x, y, w, h);
    ellipse_rows(&mut s, w, h);
    s
}

/// A linear gradient from red on the left to blue on the right.
fn red_to_blue(s: &mut Shape) {
    set(s, "LinePattern", "0");
    set(s, "FillGradientEnabled", "1");
    set(s, "FillGradientAngle", "0");
    for (ix, color, at) in [(0, "#FF0000", "0"), (1, "#0000FF", "1")] {
        set_at(s, CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), "GradientStopColor"), color);
        set_at(s, CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), "GradientStopPosition"), at);
    }
}

fn png_of(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(rgba).unwrap();
    writer.finish().unwrap();
    out
}

/// A picture of `pw` by `ph` pixels filling a shape of `w` by `h` with its lower-left corner at (`x`, `y`).
fn picture(id: u32, (x, y, w, h): (f64, f64, f64, f64), (pw, ph): (u32, u32), rgba: &[u8]) -> Shape {
    let mut s = shape(id, x, y, w, h);
    s.kind = ShapeType::Foreign;
    let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(png_of(pw, ph, rgba)) };
    s.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() }));
    for (name, value) in [("ImgOffsetX", 0.0), ("ImgOffsetY", 0.0), ("ImgWidth", w), ("ImgHeight", h), ("FillPattern", 0.0), ("LinePattern", 0.0)] {
        set(&mut s, name, &value.to_string());
    }
    s
}

/// A drawing of one page, 11 by 8.5 inches, with these shapes.
fn drawing(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::new_blank();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for s in shapes {
        page.shapes.push(Arc::new(s));
    }
    doc
}

fn area(left: f64, bottom: f64, right: f64, top: f64) -> EmfArea {
    EmfArea { left, bottom, right, top }
}

/// The limits of the tests: none of time, since a window's frame stops after a stretch of wall-clock time and a busy machine would draw less.
fn untimed() -> Limits {
    Limits::unlimited_time()
}

fn try_export(doc: &Document, page: u32, a: &EmfArea, paper: Option<Rgba>) -> Result<Vec<u8>, ExportError> {
    wmf::export_area(&mut Renderer::new(), doc, page, a, paper, untimed()).map(|out| out.bytes)
}

fn export_on(doc: &Document, a: &EmfArea, paper: Option<Rgba>) -> Vec<u8> {
    try_export(doc, 1, a, paper).expect("exports")
}

fn export(doc: &Document, a: &EmfArea) -> Vec<u8> {
    export_on(doc, a, None)
}

/// The reader's picture of the same part written as a plain EMF, which the WMF is made of.
fn emf_of(doc: &Document, a: &EmfArea) -> Picture {
    let options = EmfOptions { paper: None, text: TextMode::AsOutlines, dual: false, ..EmfOptions::default() };
    let out = export_area(&mut Renderer::new(), doc, 1, a, &options, untimed()).expect("exports");
    read(&out.bytes)
}

/// Walks the file, holding every size it states to what is there.
fn walk(bytes: &[u8]) -> Walked {
    let word = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let dword = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!(dword(0), 0x9AC6_CDD7, "the placeable key");
    assert_eq!(word(4), 0, "the handle");
    let bbox = [word(6) as i16, word(8) as i16, word(10) as i16, word(12) as i16];
    let inch = word(14);
    assert_eq!(dword(16), 0, "reserved");
    assert_eq!(word(20), (0..10).fold(0, |sum, i| sum ^ word(2 * i)), "the checksum of the ten words before it");
    assert_eq!([word(22), word(24), word(26)], [1, 9, 0x0300], "a metafile in memory, a header of nine words, version 3");
    assert_eq!(dword(28) as usize * 2, bytes.len() - 22, "the size in words, from the header to the end");
    let (objects, largest) = (word(32), dword(34));
    assert_eq!(word(38), 0, "no members");

    let mut records = Vec::new();
    let mut at = 40;
    let mut max = 0;
    loop {
        let size = dword(at) as usize;
        let function = word(at + 4);
        assert!(size >= 3 && at + 2 * size <= bytes.len(), "record {function:#06x} of {size} words at {at}");
        max = max.max(size);
        records.push(Rec { function, params: (3..size).map(|i| word(at + 2 * i)).collect() });
        at += 2 * size;
        if function == 0 {
            assert_eq!(size, 3, "the end record");
            break;
        }
    }
    assert_eq!(at, bytes.len(), "nothing follows the end record");
    assert_eq!(largest as usize, max, "the largest record");
    Walked { bbox, inch, objects, records }
}

/// Every object is made in the lowest free slot, selected while it is there and deleted once; the header states the size of the table.
fn check_objects(file: &Walked) {
    let mut live: Vec<bool> = Vec::new();
    for r in &file.records {
        match r.function {
            0x02FA | 0x02FC => {
                let slot = live.iter().position(|used| !used).unwrap_or(live.len());
                if slot == live.len() {
                    live.push(true);
                } else {
                    live[slot] = true;
                }
            }
            0x012D => assert!(live[usize::from(r.params[0])], "selects a live object"),
            0x01F0 => {
                let slot = usize::from(r.params[0]);
                assert!(live[slot], "deletes a live object");
                live[slot] = false;
            }
            _ => {}
        }
    }
    assert_eq!(usize::from(file.objects), live.len(), "the header's count of objects");
}

/// A path of the reader, each coordinate times `k`.
fn bez(path: &diacraft_metafile::Path, k: f64) -> BezPath {
    let at = |q: [f32; 2]| Point::new(f64::from(q[0]) * k, f64::from(q[1]) * k);
    let mut out = BezPath::new();
    for seg in &path.segs {
        match *seg {
            Seg::Move(q) => out.move_to(at(q)),
            Seg::Line(q) => out.line_to(at(q)),
            Seg::Cubic(a, b, c) => out.curve_to(at(a), at(b), at(c)),
            Seg::Close => out.close_path(),
        }
    }
    out
}

/// Frame pixels to units of the file, `inch` of them to the inch.
fn to_units(inch: f64) -> f64 {
    inch / 96.0
}

/// The filled items as colour and path, in units.
fn fills(pic: &Picture, inch: f64) -> Vec<([u8; 4], BezPath)> {
    let mut out = Vec::new();
    for item in &pic.items {
        let Drawn::Path(p) = &item.drawn else { continue };
        let Some(fill) = &p.fill else { continue };
        let Paint::Solid(color) = fill.paint else { panic!("a solid fill") };
        out.push((color, bez(&p.path, to_units(inch))));
    }
    out
}

/// The box of every filled path, in units.
fn filled_box(pic: &Picture, inch: f64) -> Rect {
    fills(pic, inch).iter().map(|(_, path)| path.bounding_box()).reduce(|a, b| a.union(b)).expect("a fill")
}

/// What an item shows of its box: cut by every part of its clip, in units.
fn shown(pic: &Picture, item: &Item, inch: f64) -> Rect {
    let Drawn::Path(p) = &item.drawn else { panic!("a path") };
    let mut out = bez(&p.path, to_units(inch)).bounding_box();
    for part in &pic.clips[item.clip as usize].parts {
        out = out.intersect(bez(&part.path, to_units(inch)).bounding_box());
    }
    out
}

fn assert_box(got: Rect, want: Rect, tolerance: f64) {
    let off = [got.x0 - want.x0, got.y0 - want.y0, got.x1 - want.x1, got.y1 - want.y1];
    assert!(off.iter().all(|d| d.abs() <= tolerance), "{got:?} is not {want:?} to {tolerance}");
}

/// The one bitmap of a picture: its size, its straight RGBA pixels and its quad in units.
fn bitmap(pic: &Picture, inch: f64) -> (u32, u32, Vec<u8>, [Point; 3]) {
    let found: Vec<_> = pic
        .items
        .iter()
        .filter_map(|item| match &item.drawn {
            Drawn::Bitmap(b) => Some(b),
            _ => None,
        })
        .collect();
    assert_eq!(found.len(), 1, "one bitmap");
    let b = found[0];
    let Image::Rgba { width, height, data } = &b.image else { panic!("pixels") };
    let quad = b.quad.map(|q| Point::new(q[0] * to_units(inch), q[1] * to_units(inch)));
    (*width, *height, data.to_vec(), quad)
}

fn pixel(data: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let at = (y * width + x) as usize * 4;
    data[at..at + 4].try_into().unwrap()
}

/// The last of two bitmaps of a picture: its size, its straight RGBA pixels and its quad in units.
fn last_bitmap(pic: &Picture, inch: f64) -> (u32, u32, Vec<u8>, [Point; 3]) {
    let found: Vec<_> = pic
        .items
        .iter()
        .filter_map(|item| match &item.drawn {
            Drawn::Bitmap(b) => Some(b),
            _ => None,
        })
        .collect();
    assert_eq!(found.len(), 2, "two bitmaps");
    let Some(b) = found.last().copied() else { panic!("a last bitmap") };
    let Image::Rgba { width, height, data } = &b.image else { panic!("pixels") };
    let quad = b.quad.map(|q| Point::new(q[0] * to_units(inch), q[1] * to_units(inch)));
    (*width, *height, data.to_vec(), quad)
}

#[test]
fn a_rectangle_is_one_polygon_and_its_outline_at_true_size() {
    let mut r = rect(1, 1.0, 1.0, 2.0, 1.0);
    set(&mut r, "LineWeight", "0.0104");
    set(&mut r, "FillForegnd", "#FF9100");
    set(&mut r, "LineColor", "#1F4E79");
    let bytes = export(&drawing(vec![r]), &area(1.0 - 0.0052, 1.0 - 0.0052, 3.0052, 2.0052));

    let file = walk(&bytes);
    assert_eq!(file.inch, 1440);
    assert_eq!(file.bbox, [0, 0, 2895, 1455], "2.0104 by 1.0104 in");
    let head: Vec<u16> = file.records.iter().take(4).map(|r| r.function).collect();
    assert_eq!(head, [0x0103, 0x020B, 0x020C, 0x0102]);
    assert_eq!(file.records[0].params, [8], "MM_ANISOTROPIC");
    assert_eq!(file.records[1].params, [0, 0]);
    assert_eq!(file.records[2].params, [1455, 2895], "y before x");

    let pic = read(&bytes);
    assert_eq!((pic.width, pic.height), (193.0, 97.0));
    assert_eq!(pic.items.len(), 2, "the fill and its outline");
    let Drawn::Path(fill) = &pic.items[0].drawn else { panic!("a path") };
    let Drawn::Path(line) = &pic.items[1].drawn else { panic!("a path") };
    assert!(fill.stroke.is_none() && line.fill.is_none());
    assert_eq!(fill.fill.as_ref().unwrap().paint, Paint::Solid([0xFF, 0x91, 0x00, 0xFF]));
    assert_eq!(line.stroke.as_ref().unwrap().paint, Paint::Solid([0x1F, 0x4E, 0x79, 0xFF]));
    assert!((line.stroke.as_ref().unwrap().width - 1.0).abs() < 0.05, "0.0104 in is 15 units");
    let want = Rect::new(7.5, 7.5, 2887.5, 1447.5);
    assert_box(bez(&fill.path, to_units(UNITS)).bounding_box(), want, 1.5);
    assert_box(bez(&line.path, to_units(UNITS)).bounding_box(), want, 1.5);
}

#[test]
fn the_sizes_the_checksum_and_the_objects_add_up() {
    let mut first = rect(1, 0.5, 0.5, 1.0, 1.0);
    set(&mut first, "FillForegnd", "#FF0000");
    let mut second = ellipse(2, 2.0, 0.5, 1.0, 1.0);
    set(&mut second, "FillForegnd", "#00FF00");
    set(&mut second, "LineColor", "#0000FF");
    set(&mut second, "LineWeight", "0.05");
    let third = rect(3, 0.5, 2.0, 1.0, 0.5);
    let file = walk(&export(&drawing(vec![first, second, third]), &area(0.0, 0.0, 4.0, 3.0)));

    check_objects(&file);
    assert!(file.records.iter().any(|r| r.function == POLYPOLYGON));
    assert!(file.records.iter().any(|r| matches!(r.function, POLYGON | POLYLINE)));
    assert!(file.records.iter().any(|r| r.function == 0x0106), "the fill rule is set");
}

#[test]
fn an_ellipse_stays_on_the_curve_the_emf_draws() {
    let mut e = ellipse(1, 1.0, 1.0, 2.0, 1.0);
    set(&mut e, "LinePattern", "0");
    let doc = drawing(vec![e]);
    let a = area(1.0, 1.0, 3.0, 2.0);
    let curve = fills(&emf_of(&doc, &a), UNITS).remove(0).1;
    let ring = fills(&read(&export(&doc, &a)), UNITS).remove(0).1;
    assert!(ring.segments().count() > 24, "a polygon of many sides");

    let distance = |path: &BezPath, p: Point| path.segments().map(|s| s.nearest(p, 1e-6).distance_sq).fold(f64::INFINITY, f64::min).sqrt();
    // A vertex is a whole unit (within 0.71 of the curve), and a side is flat to a quarter of a unit before it is rounded.
    for seg in ring.segments() {
        assert!(distance(&curve, seg.start()) <= 0.75, "vertex {:?}", seg.start());
    }
    for seg in curve.segments() {
        for i in 0..64 {
            let p = seg.eval(f64::from(i) / 64.0);
            assert!(distance(&ring, p) <= 1.0, "{p:?} of the curve is {} from the polygon", distance(&ring, p));
        }
    }
}

#[test]
fn a_dashed_line_is_drawn_as_its_dashes() {
    let mut line = shape(1, 1.0, 2.0, 2.0, 0.0);
    geometry(&mut line, &[("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("LineTo", &[("X", 2.0), ("Y", 0.0)])]);
    set_at(&mut line, CellAddr::in_section("Geometry", Some(0), "NoFill"), "1");
    set(&mut line, "LineWeight", "0.05");
    set(&mut line, "LineColor", "#800080");
    set(&mut line, "LineCap", "1");
    set(&mut line, "LinePattern", "2");
    let bytes = export(&drawing(vec![line]), &area(0.9, 1.9, 3.1, 2.1));
    check_objects(&walk(&bytes));

    let pic = read(&bytes);
    let mut boxes: Vec<Rect> = Vec::new();
    for item in &pic.items {
        let Drawn::Path(p) = &item.drawn else { panic!("a path") };
        let mut figure = BezPath::new();
        for el in bez(&p.path, to_units(UNITS)) {
            if matches!(el, kurbo::PathEl::MoveTo(_)) && !figure.elements().is_empty() {
                boxes.push(figure.bounding_box());
                figure = BezPath::new();
            }
            figure.push(el);
        }
        boxes.push(figure.bounding_box());
    }
    assert!(boxes.len() >= 3, "dashes: {boxes:?}");
    // The line is at y = 0.1 in from the top, 0.05 in thick.
    assert!(boxes.iter().all(|b| b.y0 >= 108.0 - 1.5 && b.y1 <= 180.0 + 1.5), "{boxes:?}");
    let inked: f64 = boxes.iter().map(Rect::width).sum();
    assert!(inked < 0.9 * 2880.0, "gaps between the dashes: {inked}");
}

#[test]
fn a_linear_gradient_is_bands_inside_the_shape() {
    let mut r = rect(1, 1.0, 1.0, 2.0, 1.0);
    red_to_blue(&mut r);
    let pic = read(&export(&drawing(vec![r]), &area(1.0, 1.0, 3.0, 2.0)));

    let bands = fills(&pic, UNITS);
    assert!(bands.len() >= 16, "{} bands", bands.len());
    for item in &pic.items {
        let inside = shown(&pic, item, UNITS);
        assert!(inside.x0 >= -1.5 && inside.y0 >= -1.5 && inside.x1 <= 2881.5 && inside.y1 <= 1441.5, "{inside:?}");
    }
    let at = |x: f64| bands.iter().rev().find(|(_, p)| p.winding(Point::new(x, 720.0)) != 0).expect("painted").0;
    let (left, right) = (at(20.0), at(2860.0));
    assert!(left[0] > 200 && left[2] < 60, "red on the left: {left:?}");
    assert!(right[2] > 200 && right[0] < 60, "blue on the right: {right:?}");
}

#[test]
fn a_half_see_through_square_over_another_gives_three_colours() {
    let mut under = rect(1, 0.5, 0.5, 1.0, 1.0);
    set(&mut under, "FillForegnd", "#FF9100");
    set(&mut under, "LinePattern", "0");
    let mut over = rect(2, 1.0, 1.0, 1.0, 1.0);
    set(&mut over, "FillForegnd", "#00C000");
    set(&mut over, "FillForegndTrans", "0.5");
    set(&mut over, "LinePattern", "0");
    let pic = read(&export(&drawing(vec![under, over]), &area(0.5, 0.5, 2.0, 2.0)));

    let mut colors: Vec<[u8; 4]> = fills(&pic, UNITS).iter().map(|(c, _)| *c).collect();
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), 3, "{colors:?}");
    assert!(colors.contains(&[0xFF, 0x91, 0x00, 0xFF]));
    assert!(colors.iter().all(|c| c[3] == 255), "every piece is opaque");
}

#[test]
fn a_word_is_shapes_where_the_emf_puts_them() {
    let mut s = shape(1, 1.0, 1.0, 3.0, 1.0);
    set(&mut s, "FillPattern", "0");
    set(&mut s, "LinePattern", "0");
    set_at(&mut s, CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), "0.5");
    let mut text = Text::default();
    text.parts.push(TextPart::Chars(Arc::from("Word")));
    s.text = Some(Arc::new(text));
    let doc = drawing(vec![s]);
    let a = area(1.0, 1.0, 4.0, 2.0);
    let bytes = export(&doc, &a);

    let file = walk(&bytes);
    assert!(!file.records.iter().any(|r| matches!(r.function, 0x0521 | 0x0A32 | 0x02FB)), "no text record and no font");
    let pic = read(&bytes);
    assert!(pic.items.iter().all(|item| !matches!(item.drawn, Drawn::Text(_))));
    let want = filled_box(&emf_of(&doc, &a), UNITS);
    assert!(want.width() > 1000.0, "the word is there: {want:?}");
    assert_box(filled_box(&pic, UNITS), want, 1.5);
}

#[test]
fn a_picture_keeps_its_pixels() {
    let rgba = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255];
    let bytes = export(&drawing(vec![picture(1, (1.0, 1.0, 1.0, 1.0), (2, 2), &rgba)]), &area(1.0, 1.0, 2.0, 2.0));
    walk(&bytes);
    let (w, h, data, quad) = bitmap(&read(&bytes), UNITS);
    assert_eq!((w, h), (2, 2));
    assert_eq!(data, rgba);
    for (got, want) in quad.iter().zip([(0.0, 0.0), (1440.0, 0.0), (0.0, 1440.0)]) {
        assert!(got.distance(Point::from(want)) <= 1.5, "{quad:?}");
    }
}

#[test]
fn a_see_through_picture_lies_on_the_paper() {
    let rgba = [255, 0, 0, 255, 0, 0, 255, 128];
    let doc = drawing(vec![picture(1, (1.0, 1.0, 2.0, 1.0), (2, 1), &rgba)]);
    let a = area(1.0, 1.0, 3.0, 2.0);
    let (_, _, white, _) = bitmap(&read(&export(&doc, &a)), UNITS);
    assert_eq!(white, [255, 0, 0, 255, 127, 127, 255, 255], "white under it when there is no paper");

    let pic = read(&export_on(&doc, &a, Some(Rgba { r: 255, g: 255, b: 0, a: 255 })));
    let (_, _, yellow, _) = bitmap(&pic, UNITS);
    assert_eq!(yellow, [255, 0, 0, 255, 127, 127, 128, 255], "over the paper's yellow");
}

#[test]
fn a_turned_picture_is_placed_upright() {
    let mut p = picture(1, (2.0, 2.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
    set(&mut p, "LocPinX", "0.5");
    set(&mut p, "LocPinY", "0.5");
    set(&mut p, "Angle", &std::f64::consts::FRAC_PI_6.to_string());
    let half = f64::midpoint(30f64.to_radians().cos(), 30f64.to_radians().sin());
    let bytes = export(&drawing(vec![p]), &area(2.0 - half, 2.0 - half, 2.0 + half, 2.0 + half));
    walk(&bytes);

    let (w, h, data, quad) = bitmap(&read(&bytes), UNITS);
    let side = 2.0 * half * UNITS;
    for (got, want) in quad.iter().zip([(0.0, 0.0), (side, 0.0), (0.0, side)]) {
        assert!(got.distance(Point::from(want)) <= 20.0, "upright over the turned square's box: {quad:?}");
    }
    assert!(w >= 128 && h >= 128, "96 to the inch at least: {w} by {h}");
    assert_eq!(pixel(&data, w, w / 2, h / 2), RED);
    assert_eq!(pixel(&data, w, 1, 1), WHITE, "outside the turned square");
    assert_eq!(pixel(&data, w, w - 2, h - 2), WHITE);
}

#[test]
fn a_shape_under_a_round_clip_is_cut_to_it() {
    let mut e = ellipse(1, 1.0, 1.0, 2.0, 1.0);
    red_to_blue(&mut e);
    let pic = read(&export(&drawing(vec![e]), &area(1.0, 1.0, 3.0, 2.0)));

    let bands = fills(&pic, UNITS);
    assert!(bands.len() >= 16, "{} bands", bands.len());
    for (_, band) in &bands {
        for el in band.elements() {
            if let kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) = el {
                let out = ((p.x - 1440.0) / 1441.5).hypot((p.y - 720.0) / 721.5);
                assert!(out <= 1.0, "{p:?} is outside the ellipse");
            }
        }
    }
    for p in [Point::new(20.0, 720.0), Point::new(2860.0, 720.0), Point::new(1440.0, 20.0), Point::new(1440.0, 720.0)] {
        assert!(bands.iter().any(|(_, band)| band.winding(p) != 0), "{p:?} is painted");
    }
}

#[test]
fn a_picture_under_a_round_clip_is_white_outside_it() {
    let mut p = picture(1, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
    ellipse_rows(&mut p, 1.0, 1.0);
    set(&mut p, "ClippingPath", "Geometry1.Path");
    let (w, h, data, _) = bitmap(&read(&export(&drawing(vec![p]), &area(1.0, 1.0, 2.0, 2.0))), UNITS);
    assert!(w >= 96 && h >= 96, "{w} by {h}");
    assert_eq!(pixel(&data, w, w / 2, h / 2), RED);
    assert_eq!(pixel(&data, w, 1, 1), WHITE);
    assert_eq!(pixel(&data, w, w - 2, h - 2), WHITE);
}

#[test]
fn a_picture_over_a_shape_shows_the_shape_in_what_the_picture_leaves_clear() {
    let blue = || {
        let mut r = rect(1, 0.0, 0.0, 3.0, 3.0);
        set(&mut r, "FillForegnd", "#0000FF");
        set(&mut r, "LinePattern", "0");
        r
    };
    let a = area(0.0, 0.0, 3.0, 3.0);

    let mut p = picture(2, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
    set(&mut p, "LocPinX", "0.5");
    set(&mut p, "LocPinY", "0.5");
    set(&mut p, "Angle", &std::f64::consts::FRAC_PI_4.to_string());
    let (w, h, data, _) = bitmap(&read(&export(&drawing(vec![blue(), p]), &a)), UNITS);
    assert_eq!(pixel(&data, w, 1, 1), BLUE, "the corner of a turned picture");
    assert_eq!(pixel(&data, w, w - 2, h - 2), BLUE, "the far corner of a turned picture");
    assert_eq!(pixel(&data, w, w / 2, h / 2), RED, "the turned picture itself");

    let mut p = picture(2, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
    ellipse_rows(&mut p, 1.0, 1.0);
    set(&mut p, "ClippingPath", "Geometry1.Path");
    let (w, h, data, _) = bitmap(&read(&export(&drawing(vec![blue(), p]), &a)), UNITS);
    assert_eq!(pixel(&data, w, 1, 1), BLUE, "the corner outside a round picture");
    assert_eq!(pixel(&data, w, w - 2, h - 2), BLUE, "the far corner outside a round picture");
    assert_eq!(pixel(&data, w, w / 2, h / 2), RED, "the round picture itself");

    let clear = [255, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 255];
    let p = picture(2, (1.0, 1.0, 1.0, 1.0), (2, 2), &clear);
    let (_, _, data, _) = bitmap(&read(&export(&drawing(vec![blue(), p]), &a)), UNITS);
    assert_eq!(pixel(&data, 2, 0, 0), RED, "the clear picture's own pixel");
    assert_eq!(pixel(&data, 2, 1, 0), BLUE, "a clear pixel over the blue shape");
    assert_eq!(pixel(&data, 2, 0, 1), BLUE, "another clear pixel over the blue shape");
}

#[test]
fn many_rectangles_and_an_opaque_upright_picture_need_no_ground() {
    let mut shapes = rectangles(20_000);
    shapes.push(picture(20_001, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16)));
    let doc = drawing(shapes);
    work::reset();
    let bytes = export(&doc, &area(0.0, 0.0, 3.0, 3.0));
    assert!(!bytes.is_empty());
    assert_eq!(work::ground_renders(), 0, "an opaque upright picture needs no ground");
}

#[test]
fn many_rectangles_and_a_turned_picture_render_the_ground_once() {
    let mut shapes = rectangles(20_000);
    let mut p = picture(20_001, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
    set(&mut p, "LocPinX", "0.5");
    set(&mut p, "LocPinY", "0.5");
    set(&mut p, "Angle", &std::f64::consts::FRAC_PI_4.to_string());
    shapes.push(p);
    let doc = drawing(shapes);
    work::reset();
    let bytes = export(&doc, &area(0.0, 0.0, 3.0, 3.0));
    assert!(!bytes.is_empty());
    assert_eq!(work::ground_renders(), 1, "one render for all the rectangles before the turned picture");
    let asks = work::look_asks();
    assert!(asks <= 20_000, "{asks} boxes asked for 20,000 rectangles");
}

#[test]
fn many_rectangles_without_a_picture_ask_nothing_of_the_ground() {
    let doc = drawing(rectangles(20_000));
    work::reset();
    let bytes = export(&doc, &area(0.0, 0.0, 3.0, 3.0));
    assert!(!bytes.is_empty());
    assert_eq!(work::look_asks(), 0, "a part with no picture asks nothing of the ground");
}

#[test]
fn many_turned_pictures_over_many_rectangles_ask_at_most_64_boxes_a_path() {
    let mut shapes = rectangles(500);
    for i in 0..500u32 {
        let mut p = picture(i + 501, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
        set(&mut p, "LocPinX", "0.5");
        set(&mut p, "LocPinY", "0.5");
        set(&mut p, "Angle", &std::f64::consts::FRAC_PI_4.to_string());
        shapes.push(p);
    }
    let doc = drawing(shapes);
    work::reset();
    let bytes = export(&doc, &area(0.0, 0.0, 3.0, 3.0));
    assert!(!bytes.is_empty());
    let asks = work::look_asks();
    assert!(asks <= 64 * 500, "{asks} boxes asked for 500 paths");
}

#[test]
fn a_second_turned_picture_shows_the_first_picture_and_the_rectangle_between() {
    let mut base = rect(1, 0.0, 0.0, 3.0, 3.0);
    set(&mut base, "FillForegnd", "#00C000");
    set(&mut base, "LinePattern", "0");
    let first = picture(2, (0.5, 0.5, 1.0, 1.0), (4, 4), &RED.repeat(16));
    let mut over = rect(3, 1.0, 1.0, 0.5, 0.5);
    set(&mut over, "FillForegnd", "#0000FF");
    set(&mut over, "LinePattern", "0");
    let mut second = picture(4, (1.0, 1.0, 0.6, 0.6), (4, 4), &MAGENTA.repeat(16));
    set(&mut second, "LocPinX", "0.3");
    set(&mut second, "LocPinY", "0.3");
    set(&mut second, "Angle", &std::f64::consts::FRAC_PI_4.to_string());
    let pic = read(&export(&drawing(vec![base, first, over, second]), &area(0.0, 0.0, 3.0, 3.0)));

    let (w, h, data, _) = last_bitmap(&pic, UNITS);
    assert_eq!(pixel(&data, w, w / 2, h / 2), MAGENTA, "the second picture's own pixels");
    let corners = [pixel(&data, w, 1, 1), pixel(&data, w, w - 2, 1), pixel(&data, w, 1, h - 2), pixel(&data, w, w - 2, h - 2)];
    assert_eq!(corners.iter().filter(|p| **p == RED).count(), 3, "the first picture: {corners:?}");
    assert_eq!(corners.iter().filter(|p| **p == BLUE).count(), 1, "the rectangle over it: {corners:?}");
}

/// The picture under it is twice as wide as its frame, which shows its blue half alone.
#[test]
fn a_see_through_picture_shows_the_part_of_a_cropped_picture_that_lies_under_it() {
    for (offset, size, pixels, colors) in [("ImgOffsetX", "ImgWidth", (2, 1), [RED, BLUE]), ("ImgOffsetY", "ImgHeight", (1, 2), [BLUE, RED])] {
        let mut cropped = picture(1, (0.5, 0.5, 2.0, 2.0), pixels, &colors.concat());
        set(&mut cropped, offset, "-2");
        set(&mut cropped, size, "4");
        let clear = [255, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 255];
        let over = picture(2, (1.0, 1.0, 1.0, 1.0), (2, 2), &clear);
        let pic = read(&export(&drawing(vec![cropped, over]), &area(0.0, 0.0, 3.0, 3.0)));

        let (w, _, data, _) = last_bitmap(&pic, UNITS);
        assert_eq!([pixel(&data, w, 1, 0), pixel(&data, w, 0, 1)], [BLUE; 2], "{size}: what is clear shows the half in the frame");
        assert_eq!([pixel(&data, w, 0, 0), pixel(&data, w, 1, 1)], [RED; 2], "{size}: the picture's own pixels");
    }
}

/// A measurement of time, read by a person: 20,000 rectangles alone, with an opaque picture and with a turned one, and 500 turned
/// pictures over 500 rectangles.
#[test]
#[ignore = "a measurement of time, read by a person"]
fn the_ground_of_a_large_part_is_measured() {
    let a = area(0.0, 0.0, 3.0, 3.0);
    let none = drawing(rectangles(20_000));
    let mut shapes = rectangles(20_000);
    shapes.push(picture(20_001, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16)));
    let opaque = drawing(shapes);
    let mut shapes = rectangles(20_000);
    let mut p = picture(20_001, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
    set(&mut p, "LocPinX", "0.5");
    set(&mut p, "LocPinY", "0.5");
    set(&mut p, "Angle", &std::f64::consts::FRAC_PI_4.to_string());
    shapes.push(p);
    let turned = drawing(shapes);
    let mut shapes = rectangles(500);
    for i in 0..500u32 {
        let mut p = picture(i + 501, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
        set(&mut p, "LocPinX", "0.5");
        set(&mut p, "LocPinY", "0.5");
        set(&mut p, "Angle", &std::f64::consts::FRAC_PI_4.to_string());
        shapes.push(p);
    }
    let many = drawing(shapes);
    for (name, doc) in [
        ("20,000 rectangles", &none),
        ("with one opaque picture", &opaque),
        ("with one turned picture", &turned),
        ("500 turned pictures over 500 rectangles", &many),
    ] {
        let start = std::time::Instant::now();
        let bytes = export(doc, &a);
        println!("{name}: {:.3} s, {} bytes", start.elapsed().as_secs_f64(), bytes.len());
    }
}

/// A measurement of time, read by a person: 500 turned pictures over one shape.
#[test]
#[ignore = "a measurement of time, read by a person"]
fn many_turned_pictures_are_exported() {
    let mut r = rect(1, 0.0, 0.0, 3.0, 3.0);
    set(&mut r, "FillForegnd", "#0000FF");
    set(&mut r, "LinePattern", "0");
    let mut shapes = vec![r];
    for i in 0..500u32 {
        let mut p = picture(i + 2, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
        set(&mut p, "LocPinX", "0.5");
        set(&mut p, "LocPinY", "0.5");
        set(&mut p, "Angle", &std::f64::consts::FRAC_PI_4.to_string());
        shapes.push(p);
    }
    let doc = drawing(shapes);
    let a = area(0.0, 0.0, 3.0, 3.0);
    let start = std::time::Instant::now();
    let bytes = export(&doc, &a);
    println!("500 turned pictures exported in {:.3} s, {} bytes", start.elapsed().as_secs_f64(), bytes.len());
}

#[test]
fn a_see_through_fill_over_a_picture_is_mixed_into_it() {
    let p = picture(1, (1.0, 1.0, 1.0, 1.0), (4, 4), &RED.repeat(16));
    let mut veil = rect(2, 1.5, 1.0, 0.5, 1.0);
    set(&mut veil, "FillForegnd", "#0000FF");
    set(&mut veil, "FillForegndTrans", "0.5");
    set(&mut veil, "LinePattern", "0");
    let pic = read(&export(&drawing(vec![p, veil]), &area(1.0, 1.0, 2.0, 2.0)));

    let (w, h, data, _) = bitmap(&pic, UNITS);
    assert!(fills(&pic, UNITS).is_empty(), "no opaque piece over the picture");
    assert_eq!(pixel(&data, w, w / 4, h / 2), RED);
    let mixed = pixel(&data, w, 3 * w / 4, h / 2);
    assert!(mixed[0].abs_diff(127) <= 2 && mixed[1] == 0 && mixed[2].abs_diff(128) <= 2 && mixed[3] == 255, "{mixed:?}");
}

#[test]
fn a_large_part_keeps_its_size_with_fewer_units_to_the_inch() {
    let mut r = rect(1, 0.0, 0.0, 60.0, 40.0);
    set(&mut r, "FillForegnd", "#00FF00");
    set(&mut r, "LinePattern", "0");
    let bytes = export(&drawing(vec![r]), &area(0.0, 0.0, 60.0, 40.0));
    let file = walk(&bytes);
    assert_eq!(file.inch, 546);
    assert_eq!(file.bbox, [0, 0, 32760, 21840]);
    let pic = read(&bytes);
    assert!((pic.width - 5760.0).abs() < 1.0e-6 && (pic.height - 3840.0).abs() < 1.0e-6, "60 by 40 in: {} by {}", pic.width, pic.height);
    assert_box(filled_box(&pic, 546.0), Rect::new(0.0, 0.0, 32760.0, 21840.0), 1.5);
}

#[test]
fn what_passes_sixteen_bits_is_cut_and_not_bent() {
    let mut t = polygon(1, 0.0, 0.0, 100.0, 1.0, &[(0.0, 0.0), (100.0, 0.0), (0.0, 1.0), (0.0, 0.0)]);
    set(&mut t, "LinePattern", "0");
    let pic = read(&export(&drawing(vec![t]), &area(0.0, 0.0, 1.0, 1.0)));

    let shape = fills(&pic, UNITS).remove(0).1;
    // One inch along, the long edge is 0.99 in high: 14.4 units below the top of the part.
    assert!(shape.winding(Point::new(1440.0, 17.0)) != 0, "the edge keeps its slope");
    assert!(shape.winding(Point::new(1440.0, 11.0)) == 0);
    assert!(shape.winding(Point::new(2.0, 1438.0)) != 0);
}

#[test]
fn an_empty_part_is_refused_as_nothing_drawn() {
    let err = try_export(&drawing(Vec::new()), 1, &area(0.0, 0.0, 1.0, 1.0), None).expect_err("nothing to draw");
    assert!(is_nothing_drawn(&err), "{err:?}");
}

#[test]
fn a_page_that_is_not_there_is_refused() {
    let err = try_export(&drawing(Vec::new()), 9, &area(0.0, 0.0, 1.0, 1.0), None).expect_err("no page 9");
    assert!(matches!(err, ExportError::NoSuchPage(9)), "{err:?}");
}

#[test]
fn the_same_part_gives_the_same_bytes() {
    let mut r = rect(1, 0.5, 0.5, 1.0, 1.0);
    red_to_blue(&mut r);
    let p = picture(2, (2.0, 0.5, 1.0, 1.0), (4, 4), &RED.repeat(16));
    let doc = drawing(vec![r, p]);
    let a = area(0.0, 0.0, 4.0, 2.0);
    assert_eq!(export(&doc, &a), export(&doc, &a));
}
