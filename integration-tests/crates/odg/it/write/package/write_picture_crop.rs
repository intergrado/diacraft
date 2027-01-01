//! Writing a cropped picture (item 7): a picture whose box is not its frame gets `fo:clip` on its own automatic graphic style, and
//! the four `Img` cells ride in DiaCraft's data only when the attribute does not give them back.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape};
use diacraft_odg::package::Package;
use diacraft_odg::{Limits, Written};

use crate::support::drawing::{Drawing, cell, cm, formula, num};
use crate::support::picture_headers as headers;
use crate::write::package::write_picture::{frame_of, named, save, three, vsdx_picture};
use crate::write::plan::write_core::{Open, move_by, open, open_bytes, part, shape_mut};
use crate::write::shapes::write_new::push_shape;

const CELLS: [&str; 4] = ["ImgWidth", "ImgOffsetX", "ImgHeight", "ImgOffsetY"];

/// The clip of V131.
const V131: &str = "rect(0.1cm, 0.5cm, 0.2cm, 0.3cm)";

/// The box of V131.
const BOX: [f64; 4] = [1.459770, -0.172414, 1.309278, -0.206186];

/// What the frame of a saved picture's own automatic graphic style says of `fo:clip`.
fn clip_of(content: &str, name: &str) -> Option<String> {
    let frame = frame_of(content, name);
    let tag = &frame[..frame.find('>').unwrap()];
    let style = attribute(tag, "draw:style-name")?;
    let at = content.find(&format!("style:name=\"{style}\"")).unwrap_or_else(|| panic!("no style {style}: {content}"));
    let start = content[..at].rfind("<style:style").unwrap();
    let end = content[start..].find("</style:style>").or_else(|| content[start..].find("/>")).map(|e| start + e).unwrap();
    attribute(&content[start..end], "fo:clip")
}

fn attribute(tag: &str, name: &str) -> Option<String> {
    let from = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(tag[from..from + tag[from..].find('"')?].to_owned())
}

/// The `Img` cells that any XML part of the package names.
fn cells_beside(bytes: &[u8]) -> Vec<&'static str> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let parts: Vec<String> = package.entries().map(|e| e.name.clone()).filter(|n| n.ends_with(".xml")).collect();
    CELLS.into_iter().filter(|cell| parts.iter().any(|p| String::from_utf8_lossy(package.part(p).unwrap()).contains(cell))).collect()
}

/// Sets a cell of the shape to `formula` (none: a constant) with the value `inches`.
fn put(shape: &mut Shape, name: &str, formula: Option<&str>, inches: f64) {
    let cell = Cell::read(formula, Some(&inches.to_string()), Some("IN"), None, &mut 1_000);
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
}

/// Sets the box of the picture to `[ImgWidth, ImgOffsetX, ImgHeight, ImgOffsetY]`, each a share of the frame's `w` by `h` centimeters as a formula says it.
fn boxed(shape: &mut Shape, (w, h): (f64, f64), [iw, ix, ih, iy]: [f64; 4]) {
    put(shape, "ImgWidth", Some(&format!("Width*{iw}")), cm(w) * iw);
    put(shape, "ImgOffsetX", Some(&format!("Width*{ix}")), cm(w) * ix);
    put(shape, "ImgHeight", Some(&format!("Height*{ih}")), cm(h) * ih);
    put(shape, "ImgOffsetY", Some(&format!("Height*{iy}")), cm(h) * iy);
}

#[track_caller]
fn assert_box(shape: &Shape, (w, h): (f64, f64), [iw, ix, ih, iy]: [f64; 4], what: &str) {
    for (name, wanted) in CELLS.into_iter().zip([cm(w) * iw, cm(w) * ix, cm(h) * ih, cm(h) * iy]) {
        let said = cell(shape, name);
        assert!(said.is_some(), "{what}: no {name}");
        assert!((num(said) - wanted).abs() < 1e-5, "{what}: {name} is {} and not {wanted}", num(said));
    }
}

/// A picture of the PNG as a `.vsdx` gives it, 8 by 4 cm, with the box `shares`, added to a drawing and saved.
fn saved_with(shares: [f64; 4], change: impl FnOnce(&mut Shape)) -> (Open, Written) {
    let mut o = three();
    let id = o.index.next_id(0).unwrap();
    let mut picture = vsdx_picture(id, "Picture.1", (2.0, 8.0, 8.0, 4.0), &headers::png(96, 48, None));
    boxed(&mut picture, (8.0, 4.0), shares);
    change(&mut picture);
    push_shape(&mut o.doc, picture);
    let saved = save(&o.doc, &o.bytes, &o.index).expect("the picture is written");
    (o, saved)
}

/// The clip is written from the box, and the cells are not carried beside it.
#[test]
fn a_cropped_picture_of_a_vsdx_is_written_with_fo_clip_and_no_cells_beside_it() {
    let (_, saved) = saved_with([1.25, -0.1, 1.0, 0.0], |_| {});
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(clip_of(&content, "Picture.1").as_deref(), Some("rect(0cm, 0.3048cm, 0cm, 0.2032cm)"), "{content}");
    assert_eq!(cells_beside(&saved.bytes), Vec::<&str>::new(), "{content}");
    let back = open_bytes(saved.bytes.clone());
    let shape = named(&back.doc, "Picture.1");
    assert_box(shape, (8.0, 4.0), [1.25, -0.1, 1.0, 0.0], "read again");
    assert_eq!(formula(cell(shape, "ImgWidth")), Some("Width*1.25"));
    assert_eq!(formula(cell(shape, "ImgOffsetX")), Some("Width*-0.1"));
    let again = save(&back.doc, &back.bytes, &back.index).unwrap();
    assert!(!again.edited, "a save of what was read is no edit");
}

#[test]
fn a_box_that_is_the_frame_writes_no_clip_and_one_inside_the_frame_writes_lengths_below_zero() {
    let (_, whole) = saved_with([1.0, 0.0, 1.0, 0.0], |_| {});
    assert!(!part(&whole.bytes, "content.xml").contains("fo:clip"), "the picture fills its frame");
    let (_, inside) = saved_with([0.5, 0.25, 1.0, 0.0], |_| {});
    let content = part(&inside.bytes, "content.xml");
    assert_eq!(clip_of(&content, "Picture.1").as_deref(), Some("rect(0cm, -1.27cm, 0cm, -1.27cm)"), "{content}");
    assert_eq!(cells_beside(&inside.bytes), Vec::<&str>::new());
}

/// A formula that does more than take a share of the frame is not given back by the attribute: the cell rides beside it.
#[test]
fn a_box_with_a_formula_of_its_own_rides_beside_the_clip() {
    // (A formula that names no other `Img` cell, so that the search below finds its own cell alone.)
    let own = "(Width*1.25-Width)*-0.4";
    let (_, saved) = saved_with([1.25, -0.1, 1.0, 0.0], |s| put(s, "ImgOffsetX", Some(own), cm(8.0) * -0.1));
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(clip_of(&content, "Picture.1").as_deref(), Some("rect(0cm, 0.3048cm, 0cm, 0.2032cm)"), "{content}");
    assert_eq!(cells_beside(&saved.bytes), ["ImgOffsetX"], "{content}");
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(formula(cell(named(&back.doc, "Picture.1"), "ImgOffsetX")), Some(own));
}

/// A drawing whose one picture, `Picture.1`, is cropped by `said`.
fn cropped(said: &str) -> Drawing {
    let mut drawing = Drawing::a4()
        .page(
            r#"<draw:frame draw:name="Picture.1" draw:style-name="gr9" svg:x="2cm" svg:y="2cm" svg:width="8cm" svg:height="4cm"><draw:image xlink:href="Pictures/p0.png"/></draw:frame>"#,
        )
        .auto(&format!(r#"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties fo:clip="{said}"/></style:style>"#));
    drawing.files.push(("Pictures/p0.png".to_owned(), headers::png(96, 48, None)));
    drawing
}

fn id_of(o: &Open) -> u32 {
    named(&o.doc, "Picture.1").id
}

#[test]
fn a_cropped_drawing_keeps_its_bytes_and_its_clip_through_a_move() {
    let mut o = open(&cropped(V131));
    let same = save(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!same.edited, "no change");
    assert_eq!(same.bytes, o.bytes);
    let id = id_of(&o);
    move_by(&mut o.doc, 0, id, 1.0, 0.0);
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(clip_of(&content, "Picture.1").as_deref(), Some(V131), "{content}");
    assert_eq!(cells_beside(&saved.bytes), Vec::<&str>::new(), "{content}");
    assert_box(named(&open_bytes(saved.bytes).doc, "Picture.1"), (8.0, 4.0), BOX, "read again");
}

#[test]
fn a_changed_box_is_written_as_a_changed_clip() {
    let mut o = open(&cropped(V131));
    let id = id_of(&o);
    boxed(shape_mut(&mut o.doc, 0, id), (8.0, 4.0), [2.0, -0.5, 1.0, 0.0]);
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(clip_of(&content, "Picture.1").as_deref(), Some("rect(0cm, 0.635cm, 0cm, 0.635cm)"), "{content}");
    assert_eq!(cells_beside(&saved.bytes), Vec::<&str>::new(), "{content}");
    assert_box(named(&open_bytes(saved.bytes).doc, "Picture.1"), (8.0, 4.0), [2.0, -0.5, 1.0, 0.0], "read again");
}

#[test]
fn a_crop_taken_away_is_taken_out_of_the_file() {
    let mut o = open(&cropped(V131));
    let id = id_of(&o);
    boxed(shape_mut(&mut o.doc, 0, id), (8.0, 4.0), [1.0, 0.0, 1.0, 0.0]);
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(clip_of(&content, "Picture.1"), None, "{content}");
    assert_eq!(cells_beside(&saved.bytes), Vec::<&str>::new(), "{content}");
    let back = open_bytes(saved.bytes);
    assert_eq!(cell(named(&back.doc, "Picture.1"), "ImgWidth").and(Some(())), None);
}

/// The attribute does not depend on the frame: a wider frame keeps it, and the same part of the picture fills it.
#[test]
fn a_frame_made_wider_keeps_its_clip() {
    let mut o = open(&cropped(V131));
    let id = id_of(&o);
    let shape = shape_mut(&mut o.doc, 0, id);
    put(shape, "Width", None, cm(16.0));
    put(shape, "LocPinX", Some("Width*0.5"), cm(8.0));
    boxed(shape, (16.0, 4.0), BOX);
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(clip_of(&content, "Picture.1").as_deref(), Some(V131), "{content}");
    assert!(frame_of(&content, "Picture.1").contains(r#"svg:width="16cm""#), "{content}");
    assert_box(named(&open_bytes(saved.bytes).doc, "Picture.1"), (16.0, 4.0), BOX, "read again");
}

/// An attribute that LibreOffice passes over is not the drawing's to lose.
#[test]
fn a_clip_that_gives_no_cell_is_kept_as_it_is() {
    for said in ["rect(0.1cm, auto, 0.2cm, 0.3cm)", "rect(0cm, 2cm, 0cm, 1cm)"] {
        let mut o = open(&cropped(said));
        let id = id_of(&o);
        move_by(&mut o.doc, 0, id, 1.0, 0.0);
        let saved = save(&o.doc, &o.bytes, &o.index).unwrap();
        let content = part(&saved.bytes, "content.xml");
        assert_eq!(clip_of(&content, "Picture.1").as_deref(), Some(said), "{content}");
    }
}
