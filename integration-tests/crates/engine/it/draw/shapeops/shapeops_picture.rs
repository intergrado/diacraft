//! A picture in a shape operation (`docs/commands/draw.md` "What is read of an operand"): a bitmap, a metafile or an SVG shown as a picture counts as the
//! rectangle of its box, and the operations that remove their shapes take it only with `drop_pictures: true`. Numbers are inches on a page of the default
//! scale.

use std::sync::Arc;

use diacraft_container::zip::Archive;
use diacraft_doc::{ForeignData, Media, RawAttrs, Shape, ShapeType};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapeops::shapeops::{
    Build, area, assert_near, assert_unchanged, doc, error_of, filled, ids, made, num, rect, section_count, session_with, top,
};
use crate::draw::shapeops::shapeops_cases::{Dir, id_of};
use crate::draw::shapeops::shapeops_group::group;
use crate::{blank_session, run, snapshot};

/// The seven operations that remove the shapes they work on.
const REMOVING: [&str; 7] = ["shape.union", "shape.combine", "shape.fragment", "shape.intersect", "shape.subtract", "shape.join", "shape.trim"];

/// A picture shape `id` with opposite corners (`x0`, `y0`) and (`x1`, `y1`), of `foreign_type`, holding `bytes` of `content`, with no fill, no line and no geometry of
/// its own, as a picture has.
fn picture(id: u32, (x0, y0, x1, y1): (f64, f64, f64, f64), foreign_type: &str, content: &str, bytes: &[u8]) -> Shape {
    let mut shape = Build::new(id, x1 - x0, y1 - y0)
        .pin((x0 + x1) / 2.0, (y0 + y1) / 2.0)
        .cell("FillPattern", diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0")))
        .cell("LinePattern", diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0")))
        .build();
    shape.kind = ShapeType::Foreign;
    let media = Media { part: Arc::from("visio/media/image1"), content_type: Arc::from(content), bytes: Arc::from(bytes) };
    shape.foreign = Some(Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", foreign_type)]),
        picture: Some(Arc::new(media)),
        ..ForeignData::default()
    }));
    shape
}

fn png_at(id: u32, at: (f64, f64, f64, f64)) -> Shape {
    picture(id, at, "Bitmap", "image/png", b"\x89PNG a picture for the tests")
}

/// The rectangle (1,1)-(3,3) and a picture (2,1.5)-(4,2.5) over its right part.
fn rect_and_picture() -> Vec<Shape> {
    vec![rect(1, (1.0, 1.0, 3.0, 3.0)).build(), png_at(2, (2.0, 1.5, 4.0, 2.5))]
}

fn pictures_left(s: &Session) -> usize {
    fn in_list(shapes: &diacraft_doc::ShapeList) -> usize {
        shapes.iter().map(|shape| usize::from(shape.foreign.is_some()) + in_list(&shape.children)).sum()
    }
    in_list(&doc(s).page(1).unwrap().shapes)
}

fn operate(s: &mut Session, command: &str, named: &[u32]) -> Json {
    run(s, command, json!({"ids": named, "drop_pictures": true}))
}

#[test]
fn union_gives_one_outline_of_the_rectangle_and_the_picture_and_the_picture_is_gone() {
    let mut s = session_with(rect_and_picture());
    let before = snapshot(&s);
    let id = made(&operate(&mut s, "shape.union", &[1, 2]));
    let d = doc(&s);
    assert_near("the outline of both boxes", area(d, id), 5.0);
    for (cell, want) in [("Width", 3.0), ("Height", 2.0), ("PinX", 2.5), ("PinY", 2.0)] {
        assert_near(cell, num(d, id, cell), want);
    }
    assert_eq!(top(d), [id]);
    assert_eq!(pictures_left(&s), 0, "the picture is gone");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "one Undo gives the picture's bytes back");
}

#[test]
fn subtract_of_the_picture_in_front_leaves_the_part_of_it_that_stands_out() {
    let mut s = session_with(rect_and_picture());
    let id = made(&operate(&mut s, "shape.subtract", &[2, 1]));
    let d = doc(&s);
    assert_near("what stands out", area(d, id), 1.0);
    assert_near("its left side", num(d, id, "PinX") - num(d, id, "Width") / 2.0, 3.0);
    assert!(filled(d, id, (3.5, 2.0)) && !filled(d, id, (2.5, 2.0)));
}

#[test]
fn a_picture_that_is_the_first_shape_gives_a_white_fill_and_a_black_line() {
    for command in ["shape.union", "shape.subtract", "shape.combine"] {
        let mut s = session_with(rect_and_picture());
        let id = made(&operate(&mut s, command, &[2, 1]));
        let looks = run(&mut s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone();
        assert_eq!(
            (looks["fill"].clone(), looks["line"].clone(), looks["pattern"].clone()),
            (json!("#ffffff"), json!("#000000"), json!(1)),
            "{command}"
        );
    }
}

#[test]
fn a_rectangle_that_is_the_first_shape_keeps_its_own_look() {
    let mut shapes = rect_and_picture();
    shapes[0] = rect(1, (1.0, 1.0, 3.0, 3.0)).cell("FillForegnd", diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("#FF0000"))).build();
    let mut s = session_with(shapes);
    let id = made(&operate(&mut s, "shape.union", &[1, 2]));
    assert_eq!(run(&mut s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["fill"], json!("#ff0000"));
}

#[test]
fn a_turned_flipped_or_cropped_picture_counts_as_the_box_it_is_drawn_in() {
    let turned = |shape: &mut Shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(
            diacraft_doc::CellName::new("Angle"),
            diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&std::f64::consts::FRAC_PI_2.to_string())),
        );
    };
    let set = |shape: &mut Shape, name: &str, value: &str| {
        Arc::make_mut(&mut shape.sheet)
            .cells
            .insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(value)));
    };
    let mut shape = png_at(1, (3.0, 3.5, 5.0, 4.5));
    turned(&mut shape);
    let mut s = session_with(vec![shape]);
    let id = made(&operate(&mut s, "shape.union", &[1]));
    for (cell, want) in [("Width", 1.0), ("Height", 2.0), ("PinX", 4.0), ("PinY", 4.0)] {
        assert_near(&format!("turned: {cell}"), num(doc(&s), id, cell), want);
    }
    // Flipped about a local pin at its left side: it is drawn to the left of the pin.
    let mut shape = png_at(1, (3.0, 3.5, 5.0, 4.5));
    set(&mut shape, "LocPinX", "0");
    set(&mut shape, "FlipX", "1");
    set(&mut shape, "PinX", "3");
    let mut s = session_with(vec![shape]);
    let id = made(&operate(&mut s, "shape.union", &[1]));
    for (cell, want) in [("Width", 2.0), ("Height", 1.0), ("PinX", 2.0), ("PinY", 4.0)] {
        assert_near(&format!("flipped: {cell}"), num(doc(&s), id, cell), want);
    }
    // A crop changes what the box shows and not the box.
    let mut shape = png_at(1, (3.0, 3.5, 5.0, 4.5));
    set(&mut shape, "ImgOffsetX", "-0.5");
    set(&mut shape, "ImgWidth", "3");
    let mut s = session_with(vec![shape]);
    let id = made(&operate(&mut s, "shape.union", &[1]));
    for (cell, want) in [("Width", 2.0), ("Height", 1.0), ("PinX", 4.0), ("PinY", 4.0)] {
        assert_near(&format!("cropped: {cell}"), num(doc(&s), id, cell), want);
    }
}

#[test]
fn an_svg_picture_and_a_metafile_count_as_a_bitmap_does() {
    for (kind, content) in [("Bitmap", "image/svg+xml"), ("EnhMetaFile", "image/x-emf"), ("Metafile", "image/x-wmf")] {
        let mut s = session_with(vec![rect(1, (1.0, 1.0, 3.0, 3.0)).build(), picture(2, (2.0, 1.5, 4.0, 2.5), kind, content, b"not read")]);
        let id = made(&operate(&mut s, "shape.union", &[1, 2]));
        assert_near(&format!("{content}: the outline of both"), area(doc(&s), id), 5.0);
        assert_eq!(pictures_left(&s), 0, "{content}");
    }
}

/// The areas and sections of the shapes a command made, sorted.
fn outlines(s: &Session, made: &[u32]) -> Vec<(String, usize)> {
    let d = doc(s);
    let mut found: Vec<(String, usize)> = made.iter().map(|id| (format!("{:.6}", area(d, *id)), section_count(d, *id))).collect();
    found.sort_unstable();
    found
}

#[test]
fn every_operation_reads_a_picture_as_a_rectangle_of_four_sides() {
    let plain = || vec![rect(1, (1.0, 1.0, 3.0, 3.0)).build(), rect(2, (2.0, 1.5, 4.0, 2.5)).build()];
    for command in REMOVING {
        for named in [&[1, 2][..], &[2, 1][..], &[2][..]] {
            let mut with_rect = session_with(plain());
            let want = ids(&operate(&mut with_rect, command, named), "ids");
            let mut with_picture = session_with(rect_and_picture());
            let got = ids(&operate(&mut with_picture, command, named), "ids");
            assert_eq!(outlines(&with_picture, &got), outlines(&with_rect, &want), "{command} {named:?}");
        }
    }
}

#[test]
fn without_drop_pictures_an_operation_that_would_remove_the_picture_is_refused_and_names_the_parameter() {
    for command in REMOVING {
        for params in [json!({"ids": [1, 2]}), json!({"ids": [1, 2], "drop_pictures": false}), json!({"ids": [2]})] {
            let mut s = session_with(rect_and_picture());
            let before = snapshot(&s);
            let error = error_of(&mut s, command, &params).to_string();
            assert!(error.contains("shape 2 is a picture or an embedded object") && error.contains("drop_pictures"), "{command} {params}: {error}");
            assert_unchanged(&s, &before, command);
        }
    }
}

#[test]
fn drop_pictures_takes_true_or_false_alone() {
    let mut s = session_with(rect_and_picture());
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.union", &json!({"ids": [1, 2], "drop_pictures": "yes"})).to_string();
    assert!(error.contains("`drop_pictures` must be true or false"), "{error}");
    assert_unchanged(&s, &before, "a wrong type");
}

#[test]
fn offset_keeps_the_picture_and_needs_no_parameter() {
    let mut s = session_with(rect_and_picture());
    let copies = ids(&run(&mut s, "shape.offset", json!({"ids": [2], "distance": 0.25})), "ids");
    assert_eq!(copies.len(), 2, "one copy outside and one inside the picture's box");
    assert_eq!(pictures_left(&s), 1, "the picture stays");
    let d = doc(&s);
    assert_near("outside", num(d, copies[0], "Width").max(num(d, copies[1], "Width")), 2.5);
    for id in copies {
        let looks = run(&mut s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone();
        assert_eq!((looks["line"].clone(), looks["pattern"].clone()), (json!("#000000"), json!(1)), "a copy of a picture has a line to be seen");
    }
}

#[test]
fn fit_curve_refuses_a_picture_in_the_words_of_today() {
    let mut s = session_with(rect_and_picture());
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.fit_curve", &json!({"ids": [2], "tolerance": 0.01})).to_string();
    assert!(error.contains("is a picture or an embedded object") && !error.contains("drop_pictures"), "{error}");
    assert_unchanged(&s, &before, "Fit Curve");
}

/// G: a rectangle (1,1)-(3,3) at the back and a picture (2,1.5)-(4,2.5), in the group's own frame from (1,1) to (4,3).
fn group_with_a_picture() -> Vec<Shape> {
    let members = vec![rect(2, (0.0, 0.0, 2.0, 2.0)).build(), png_at(3, (1.0, 0.5, 3.0, 1.5))];
    vec![group(1, (1.0, 1.0, 4.0, 3.0), members)]
}

#[test]
fn a_picture_in_a_group_counts_as_its_box_beside_the_other_members() {
    let mut s = session_with(group_with_a_picture());
    let before = snapshot(&s);
    let result = operate(&mut s, "shape.union", &[1]);
    assert_eq!(result["without_path"], json!(0), "{result}");
    assert_near("the outline of both boxes", area(doc(&s), made(&result)), 5.0);
    assert_eq!(pictures_left(&s), 0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap());
}

#[test]
fn a_group_that_holds_a_picture_is_refused_without_the_parameter_by_the_operations_that_remove_it() {
    for command in REMOVING {
        let mut s = session_with(group_with_a_picture());
        let before = snapshot(&s);
        let error = error_of(&mut s, command, &json!({"ids": [1]})).to_string();
        assert!(error.contains("shape 3 is a picture or an embedded object") && error.contains("drop_pictures"), "{command}: {error}");
        assert_unchanged(&s, &before, command);
    }
    let mut s = session_with(group_with_a_picture());
    let copies = ids(&run(&mut s, "shape.offset", json!({"ids": [1], "distance": 0.25})), "ids");
    assert_eq!(copies.len(), 4, "two copies of the rectangle and two of the picture's box");
    assert_eq!(pictures_left(&s), 1);
}

/// A shape of `Type` `Foreign` that stands for an object of another program or for ink, with a picture of itself beside it.
fn object(id: u32, foreign_type: &str) -> Shape {
    picture(id, (2.0, 1.5, 4.0, 2.5), foreign_type, "image/png", b"\x89PNG a picture of an object")
}

#[test]
fn an_embedded_object_or_ink_stays_refused_alone_and_in_a_group() {
    for foreign_type in ["Object", "Ink"] {
        for command in REMOVING {
            for params in [json!({"ids": [1, 2]}), json!({"ids": [1, 2], "drop_pictures": true})] {
                let mut s = session_with(vec![rect(1, (1.0, 1.0, 3.0, 3.0)).build(), object(2, foreign_type)]);
                let before = snapshot(&s);
                let error = error_of(&mut s, command, &params).to_string();
                assert!(
                    error.contains("shape 2 is an embedded object or ink") && !error.contains("drop_pictures"),
                    "{foreign_type} {command}: {error}"
                );
                assert_unchanged(&s, &before, command);
            }
            let held = vec![rect(2, (0.0, 0.0, 2.0, 2.0)).build(), object(3, foreign_type)];
            let mut s = session_with(vec![group(1, (1.0, 1.0, 4.0, 3.0), held)]);
            let before = snapshot(&s);
            let error = error_of(&mut s, command, &json!({"ids": [1], "drop_pictures": true})).to_string();
            assert!(error.contains("shape 3 is an embedded object or ink"), "{foreign_type} {command}: {error}");
            assert_unchanged(&s, &before, command);
        }
        let mut s = session_with(vec![object(1, foreign_type)]);
        let error = error_of(&mut s, "shape.offset", &json!({"ids": [1], "distance": 0.25})).to_string();
        assert!(error.contains("is an embedded object or ink"), "{foreign_type} Offset: {error}");
    }
}

#[test]
fn a_foreign_shape_with_no_picture_stays_refused_with_the_parameter() {
    let mut shape = rect(2, (2.0, 1.5, 4.0, 2.5)).build();
    shape.kind = ShapeType::Foreign;
    let mut s = session_with(vec![rect(1, (1.0, 1.0, 3.0, 3.0)).build(), shape]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.union", &json!({"ids": [1, 2], "drop_pictures": true})).to_string();
    assert!(error.contains("shape 2 is a picture or an embedded object"), "{error}");
    assert_unchanged(&s, &before, "no picture to take");
}

/// A position of an organization chart with a photograph: a shape with geometry of its own that shows picture data beside it.
fn with_a_photograph(id: u32, at: (f64, f64, f64, f64)) -> Shape {
    let mut shape = rect(id, at).build();
    shape.foreign = png_at(id, at).foreign;
    shape
}

#[test]
fn a_shape_that_shows_a_picture_beside_its_geometry_loses_it_only_with_the_parameter() {
    for command in REMOVING {
        for held in
            [vec![with_a_photograph(2, (2.0, 1.5, 4.0, 2.5))], vec![group(2, (2.0, 1.5, 4.0, 2.5), vec![with_a_photograph(3, (0.0, 0.0, 2.0, 1.0))])]]
        {
            let mut shapes = vec![rect(1, (1.0, 1.0, 3.0, 3.0)).build()];
            shapes.extend(held);
            let mut s = session_with(shapes);
            let before = snapshot(&s);
            let error = error_of(&mut s, command, &json!({"ids": [1, 2]})).to_string();
            assert!(error.contains("shows a picture") && error.contains("drop_pictures"), "{command}: {error}");
            assert_unchanged(&s, &before, command);
            operate(&mut s, command, &[1, 2]);
            assert_eq!(pictures_left(&s), 0, "{command}");
        }
    }
    let mut s = session_with(vec![with_a_photograph(1, (1.0, 1.0, 3.0, 3.0))]);
    let copies = ids(&run(&mut s, "shape.offset", json!({"ids": [1], "distance": 0.25})), "ids");
    assert_eq!((copies.len(), pictures_left(&s)), (2, 1), "Offset keeps the picture and needs no parameter");
}

/// Whether some entry of the package at `path` holds `bytes` (inflated), and whether some entry is a picture part.
fn packaged(path: &str, bytes: &[u8]) -> (bool, Vec<String>) {
    let data = std::fs::read(path).unwrap();
    let mut archive = Archive::read(&data, &diacraft_container::Limits::default()).unwrap();
    let (mut holds, mut parts) = (false, Vec::new());
    for at in 0..archive.entries().len() {
        let name = archive.entries()[at].name.clone();
        if ["visio/media/", "Pictures/", "blobs/"].iter().any(|folder| name.starts_with(folder)) {
            parts.push(name);
        }
        let Ok(found) = archive.inflate(at, &mut diacraft_container::Work::default()) else { continue };
        holds |= found.windows(bytes.len()).any(|window| window == bytes);
    }
    (holds, parts)
}

fn png_bytes() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, 16, 8);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[180_u8, 20, 20, 255].iter().copied().cycle().take(16 * 8 * 4).collect::<Vec<u8>>()).unwrap();
    }
    out
}

#[test]
fn a_save_after_the_operation_holds_no_unused_picture_part() {
    let dir = Dir::new();
    let file = dir.path("shot.png");
    let bytes = png_bytes();
    std::fs::write(&file, &bytes).unwrap();
    for extension in ["vsdx", "odg", "diacraft"] {
        let mut s = blank_session();
        let square = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})));
        let photo = id_of(&run(&mut s, "insert.picture", json!({"path": file, "x": 2.5, "y": 2.0, "width": 2.0, "height": 1.0})));
        let held = dir.path(&format!("held.{extension}"));
        run(&mut s, "file.save_as", json!({"path": held}));
        assert!(packaged(&held, &bytes).0, "{extension}: the file holds the picture before (a control)");
        run(&mut s, "shape.union", json!({"ids": [square, photo], "drop_pictures": true}));
        // The drawing that was saved, saved again, and a second file of the same drawing.
        run(&mut s, "file.save", json!({}));
        let other = dir.path(&format!("other.{extension}"));
        run(&mut s, "file.save_as", json!({"path": other}));
        for path in [&held, &other] {
            let (holds, parts) = packaged(path, &bytes);
            assert!(!holds && parts.is_empty(), "{extension} {path}: holds {holds}, parts {parts:?}");
        }
        // Opened again from a file of this format, the same: the save splices into what it was read from.
        let mut again = blank_session();
        let square = id_of(&run(&mut again, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})));
        let photo = id_of(&run(&mut again, "insert.picture", json!({"path": file, "x": 2.5, "y": 2.0, "width": 2.0, "height": 1.0})));
        let source = dir.path(&format!("source.{extension}"));
        run(&mut again, "file.save_as", json!({"path": source}));
        let mut opened = blank_session();
        run(&mut opened, "file.open", json!({"path": source}));
        run(&mut opened, "shape.union", json!({"ids": [square, photo], "drop_pictures": true}));
        run(&mut opened, "file.save", json!({}));
        let (holds, parts) = packaged(&source, &bytes);
        assert!(!holds && parts.is_empty(), "{extension} opened and saved: holds {holds}, parts {parts:?}");
    }
}
