//! A cropped picture: `fo:clip` on the frame's own automatic graphic style is the four `Img` cells, formulas of `Width` and `Height`.

use diacraft_doc::Shape;
use diacraft_testkit_base::base64::base64;

use crate::package::flat::Flat;
use crate::support::drawing::{Drawing, cell, close, cm, formula, num, only};
use crate::support::picture_headers as headers;

/// The frame of the vectors, 8 by 4 cm.
const FRAME: &str = r#"<draw:frame draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="8cm" svg:height="4cm"><draw:image xlink:href="Pictures/p0"/></draw:frame>"#;

/// The four cells, and the frame's cell each is a share of.
const CELLS: [(&str, &str); 4] = [("ImgWidth", "Width"), ("ImgOffsetX", "Width"), ("ImgHeight", "Height"), ("ImgOffsetY", "Height")];

/// The first picture of V131: 96 by 48 pixels and no resolution, so 2.54 by 1.27 cm.
fn small() -> Vec<u8> {
    headers::png(96, 48, None)
}

/// A graphic style named `name` with `properties` on it, and `parent` when it is not empty.
fn style(name: &str, parent: &str, properties: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {properties}/></style:style>"#)
}

/// A drawing whose one frame holds `bytes`.
fn framed(bytes: &[u8], page: &str) -> Drawing {
    let mut drawing = Drawing::a4().page(page);
    drawing.files.push(("Pictures/p0".to_owned(), bytes.to_vec()));
    drawing
}

/// A picture of `bytes` whose own automatic graphic style `gr1` says `fo:clip="said"`.
fn cropped(bytes: &[u8], said: &str) -> Drawing {
    framed(bytes, FRAME).auto(&style("gr1", "", &format!(r#"fo:clip="{said}""#)))
}

/// The numbers the four cells' formulas multiply `Width` or `Height` by, in the order of [`CELLS`]; `None` for a shape with none of the four.
fn shares(shape: &Shape) -> Option<[f64; 4]> {
    if CELLS.iter().all(|(name, _)| cell(shape, name).is_none()) {
        return None;
    }
    Some(CELLS.map(|(name, of)| {
        let said = formula(cell(shape, name)).unwrap_or_else(|| panic!("{name} has no formula"));
        let number = said.strip_prefix(&format!("{of}*")).unwrap_or_else(|| panic!("{name}: {said}"));
        number.parse().unwrap_or_else(|_| panic!("{name}: {said}"))
    }))
}

/// The four formulas of the frame's picture as they are written, in the order of [`CELLS`].
fn formulas(shape: &Shape) -> [String; 4] {
    CELLS.map(|(name, _)| formula(cell(shape, name)).unwrap_or_else(|| panic!("{name} has no formula")).to_owned())
}

/// The shares for a picture `pw` by `ph` (any one unit) cut by `[top, right, bottom, left]` in the same unit.
fn wanted(pw: f64, ph: f64, [t, r, b, l]: [f64; 4]) -> [f64; 4] {
    [pw / (pw - l - r), -l / (pw - l - r), ph / (ph - t - b), -b / (ph - t - b)]
}

#[track_caller]
fn assert_shares(got: Option<[f64; 4]>, expected: [f64; 4], what: &str) {
    let got = got.unwrap_or_else(|| panic!("{what}: no Img cells"));
    for (at, (g, e)) in got.iter().zip(expected).enumerate() {
        assert!((g - e).abs() < 2e-6, "{what}: cell {at}: {g} is not {e} ({got:?} against {expected:?})");
    }
}

fn shares_of(drawing: &Drawing) -> Option<[f64; 4]> {
    shares(only(&drawing.read().0))
}

/// The four lengths are cut from the picture at its own size, commas may be missing, and any unit reads.
#[test]
fn the_crop_of_v131_is_the_four_cells_as_formulas_of_the_frame() {
    let (doc, report) = cropped(&small(), "rect(0.1cm, 0.5cm, 0.2cm, 0.3cm)").read();
    let shape = only(&doc);
    assert_eq!(formulas(shape), ["Width*1.45977", "Width*-0.172414", "Height*1.309278", "Height*-0.206186"]);
    close(num(cell(shape, "Width")), cm(8.0));
    // Each value is what its formula gives.
    close(num(cell(shape, "ImgWidth")), cm(8.0) * 1.45977);
    close(num(cell(shape, "ImgOffsetX")), cm(8.0) * -0.172414);
    close(num(cell(shape, "ImgHeight")), cm(4.0) * 1.309278);
    close(num(cell(shape, "ImgOffsetY")), cm(4.0) * -0.206186);
    assert_eq!(report.warned("picture_crop_size_unknown"), 0);
    let same = wanted(2.54, 1.27, [0.1, 0.5, 0.2, 0.3]);
    for said in ["rect(0.1cm 0.5cm 0.2cm 0.3cm)", "rect(1mm, 0.19685in, 2mm, 3mm)", "rect( 0.1cm,0.5cm,0.2cm,0.3cm )"] {
        assert_shares(shares_of(&cropped(&small(), said)), same, said);
    }
}

/// The frame's size plays no part: the same part of the picture fills a frame twice as wide.
#[test]
fn a_frame_made_wider_shows_the_same_part_of_the_picture() {
    let page = FRAME.replace(r#"svg:width="8cm""#, r#"svg:width="16cm""#);
    let drawing = framed(&small(), &page).auto(&style("gr1", "", r#"fo:clip="rect(0.1cm, 0.5cm, 0.2cm, 0.3cm)""#));
    let (doc, _) = drawing.read();
    let shape = only(&doc);
    assert_eq!(formulas(shape), ["Width*1.45977", "Width*-0.172414", "Height*1.309278", "Height*-0.206186"]);
    close(num(cell(shape, "ImgWidth")), cm(16.0) * 1.45977);
}

#[test]
fn each_side_cuts_by_itself_and_two_at_once() {
    let cases = [
        ("top", "rect(0.2cm, 0cm, 0cm, 0cm)", [0.2, 0.0, 0.0, 0.0]),
        ("right", "rect(0cm, 0.5cm, 0cm, 0cm)", [0.0, 0.5, 0.0, 0.0]),
        ("bottom", "rect(0cm, 0cm, 0.3cm, 0cm)", [0.0, 0.0, 0.3, 0.0]),
        ("left", "rect(0cm, 0cm, 0cm, 0.4cm)", [0.0, 0.0, 0.0, 0.4]),
        ("top and bottom", "rect(0.2cm, 0cm, 0.3cm, 0cm)", [0.2, 0.0, 0.3, 0.0]),
        ("left and right", "rect(0cm, 0.5cm, 0cm, 0.4cm)", [0.0, 0.5, 0.0, 0.4]),
    ];
    for (what, said, sides) in cases {
        assert_shares(shares_of(&cropped(&small(), said)), wanted(2.54, 1.27, sides), what);
    }
}

/// The picture's own size is its pixels at its own resolution, each axis by itself; 96 dots an inch where it states none.
#[test]
fn a_png_has_its_own_resolution_along_each_axis_and_96_where_it_states_none() {
    let said = "rect(0.05cm, 0.2cm, 0.1cm, 0.1cm)";
    let sides = [0.05, 0.2, 0.1, 0.1];
    // The second picture: 300 dots an inch is 0.813 by 0.406 cm.
    let (doc, _) = cropped(&headers::png(96, 48, Some((11811, 11811, 1))), said).read();
    assert_eq!(formulas(only(&doc)), ["Width*1.585023", "Width*-0.195008", "Height*1.585023", "Height*-0.390016"]);
    // 5000 dots a meter across and 10000 down: 19.2 by 4.8 mm.
    let got = shares_of(&cropped(&headers::png(96, 48, Some((5000, 10000, 1))), said));
    assert_shares(got, wanted(1.92, 0.48, sides), "two axes");
    for (what, phys) in
        [("no pHYs", None), ("unit 0", Some((10000, 10000, 0))), ("zero", Some((0, 0, 1))), ("too fine", Some((u32::MAX, u32::MAX, 1)))]
    {
        assert_shares(shares_of(&cropped(&headers::png(96, 48, phys), said)), wanted(2.54, 1.27, sides), what);
    }
}

/// A JPEG's size is that of its JFIF density; the Exif resolution is never used.
#[test]
fn a_jpeg_takes_the_density_of_jfif_and_never_the_resolution_of_exif() {
    let said = "rect(0.05cm, 0.2cm, 0.1cm, 0.1cm)";
    let sides = [0.05, 0.2, 0.1, 0.1];
    let at_96 = wanted(2.54, 1.27, sides);
    let cases = [
        ("an inch", headers::jpeg(96, 48, Some((1, 300, 300)), None), wanted(0.8128, 0.4064, sides)),
        ("a centimeter", headers::jpeg(100, 50, Some((2, 100, 100)), None), wanted(1.0, 0.5, sides)),
        ("unit 0", headers::jpeg(96, 48, Some((0, 300, 300)), None), at_96),
        ("Exif alone", headers::jpeg(96, 48, None, Some(300)), at_96),
        ("JFIF and Exif", headers::jpeg(96, 48, Some((1, 96, 96)), Some(300)), at_96),
        ("neither", headers::jpeg(96, 48, None, None), at_96),
    ];
    for (what, bytes, expected) in cases {
        assert_shares(shares_of(&cropped(&bytes, said)), expected, what);
    }
}

#[test]
fn every_other_format_takes_the_size_of_its_header() {
    let said = "rect(0cm, 0cm, 0cm, 0.1cm)";
    let sides = [0.0, 0.0, 0.0, 0.1];
    let cases = [
        ("BMP", headers::bmp(96, 48, 5000), 1.92, 0.96),
        ("BMP with no resolution", headers::bmp(96, 48, 0), 2.54, 1.27),
        ("GIF", headers::gif(96, 48), 2.54, 1.27),
        ("WebP", headers::webp(96, 48), 2.54, 1.27),
        ("TIFF in centimeters", headers::tiff(100, 50, 100, 3), 1.0, 0.5),
        ("TIFF in inches", headers::tiff(96, 48, 96, 2), 2.54, 1.27),
        ("SVG with its size", headers::svg(r#"width="2cm" height="1cm""#), 2.0, 1.0),
        ("SVG in px", headers::svg(r#"width="96px" height="48""#), 2.54, 1.27),
        ("SVG with a view box", headers::svg(r#"viewBox="0 0 192 96""#), 5.08, 2.54),
        ("EMF", headers::emf(2000, 1000), 2.0, 1.0),
        ("WMF", headers::wmf(1440, 720, 1440), 2.54, 1.27),
        ("SVM", headers::svm(2000, 1000, 0), 2.0, 1.0),
    ];
    for (what, bytes, pw, ph) in cases {
        assert_shares(shares_of(&cropped(&bytes, said)), wanted(pw, ph, sides), what);
    }
}

/// A length below 0 leaves room at that side, and the picture is drawn smaller in the frame.
#[test]
fn lengths_below_zero_make_the_picture_smaller_than_the_frame() {
    let (doc, _) = cropped(&small(), "rect(-0.1cm, -0.5cm, -0.2cm, -0.3cm)").read();
    let shape = only(&doc);
    assert_eq!(formulas(shape), ["Width*0.760479", "Width*0.08982", "Height*0.808917", "Height*0.127389"]);
}

/// What LibreOffice passes over gives no cell and no warning.
#[test]
fn what_libreoffice_passes_over_gives_no_cell() {
    for said in [
        "rect(0.1cm, auto, 0.2cm, 0.3cm)",
        "rect(0.1cm, 0.5cm, 0.2cm)",
        "rect(0cm, 0cm, 0cm, 0cm)",
        "rect(0.1cm, 0.5cm, 0.2cm, 0.3cm, 0.1cm)",
        "rect(0.1, 0.5cm, 0.2cm, 0.3cm)",
        "rect(10%, 0.5cm, 0.2cm, 0.3cm)",
        "rect(none, 0.5cm, 0.2cm, 0.3cm)",
        "RECT(0.1cm, 0.5cm, 0.2cm, 0.3cm)",
        "inset(0.1cm, 0.5cm, 0.2cm, 0.3cm)",
        "rect (0.1cm, 0.5cm, 0.2cm, 0.3cm)",
        "auto",
        "",
    ] {
        let (doc, report) = cropped(&small(), said).read();
        assert_eq!(shares(only(&doc)), None, "{said:?}");
        for class in ["picture_crop_size_unknown", "picture_crop_unreadable", "picture_crop_nothing_left"] {
            assert_eq!(report.warned(class), 0, "{said:?}: {class}");
        }
    }
    assert_eq!(shares_of(&framed(&small(), FRAME).auto(&style("gr1", "", r#"draw:fill="none""#))), None, "no attribute");
}

/// A crop that cannot be made says so, and leaves the shape with no cell.
#[test]
fn a_crop_that_cannot_be_made_is_warned_of() {
    let cases = [
        ("picture_crop_nothing_left", small(), "rect(0cm, 2cm, 0cm, 1cm)"),
        ("picture_crop_nothing_left", small(), "rect(0.7cm, 0cm, 0.6cm, 0cm)"),
        ("picture_crop_unreadable", small(), "rect(0.1cm, 1..5cm, 0.2cm, 0.3cm)"),
        ("picture_crop_size_unknown", b"%PDF-1.4".to_vec(), "rect(0cm, 0.1cm, 0cm, 0cm)"),
        ("picture_crop_size_unknown", b"\x89PNG\r\n\x1a\n".to_vec(), "rect(0cm, 0.1cm, 0cm, 0cm)"),
    ];
    for (class, bytes, said) in cases {
        let (doc, report) = cropped(&bytes, said).read();
        assert_eq!(shares(only(&doc)), None, "{said:?}");
        assert_eq!(report.warned(class), 1, "{said:?}: {class}");
    }
}

/// V132 (R59 item 5): only the frame's own automatic graphic style counts.
#[test]
fn the_crop_counts_on_the_frames_own_style_alone() {
    const CLIP: &str = r#"fo:clip="rect(0.1cm, 0.5cm, 0.2cm, 0.3cm)""#;
    let parent = framed(&small(), FRAME).auto(&style("gr1", "base", r#"draw:fill="none""#)).common(&style("base", "", CLIP));
    let standard = framed(&small(), FRAME).auto(&style("gr1", "standard", r#"draw:fill="none""#)).common(&style("standard", "", CLIP));
    let default = framed(&small(), FRAME)
        .auto(&style("gr1", "", r#"draw:fill="none""#))
        .common(&format!(r#"<style:default-style style:family="graphic"><style:graphic-properties {CLIP}/></style:default-style>"#));
    let named = framed(&small(), FRAME).common(&style("gr1", "", CLIP));
    for (what, drawing) in [("the parent", parent), ("standard", standard), ("the default style", default), ("a common style", named)] {
        assert_eq!(shares_of(&drawing), None, "{what}");
    }
}

/// An inline picture of a flat drawing is cropped as a picture in a package is.
#[test]
fn a_flat_drawing_crops_its_inline_picture() {
    let data = base64(&small());
    let frame = format!(
        r#"<draw:frame draw:style-name="gr1" svg:width="8cm" svg:height="4cm"><draw:image><office:binary-data>{data}</office:binary-data></draw:image></draw:frame>"#
    );
    let drawing = Drawing::a4().page(&frame).auto(&style("gr1", "", r#"fo:clip="rect(0.1cm, 0.5cm, 0.2cm, 0.3cm)""#));
    let (doc, _) = Flat::of(&drawing).read();
    assert_shares(shares(only(&doc)), wanted(2.54, 1.27, [0.1, 0.5, 0.2, 0.3]), "flat");
}

/// The crop is the shown picture's: the SVG of a frame, not the PNG that stands for it.
#[test]
fn a_frame_with_a_replacement_picture_is_cropped_by_the_size_of_the_picture_it_shows() {
    let mut drawing = Drawing::a4().page(
        r#"<draw:frame draw:style-name="gr1" svg:width="8cm" svg:height="4cm"><draw:image xlink:href="Pictures/a.svg"/><draw:image xlink:href="Pictures/a.png"/></draw:frame>"#,
    );
    drawing.files.push(("Pictures/a.svg".to_owned(), headers::svg(r#"width="2cm" height="1cm""#)));
    drawing.files.push(("Pictures/a.png".to_owned(), headers::png(200, 100, None)));
    let drawing = drawing.auto(&style("gr1", "", r#"fo:clip="rect(0cm, 0cm, 0cm, 0.1cm)""#));
    assert_shares(shares_of(&drawing), wanted(2.0, 1.0, [0.0, 0.0, 0.0, 0.1]), "SVG");
}

/// A frame of an object shows its replacement picture whole: the crop is of a picture the frame is, not of a stand-in.
#[test]
fn a_frame_that_stands_for_an_object_keeps_no_crop() {
    let mut drawing = Drawing::a4().page(
        r#"<draw:frame draw:style-name="gr1" svg:width="8cm" svg:height="4cm"><draw:object xlink:href="./Object 1"/><draw:image xlink:href="ObjectReplacements/Object 1"/></draw:frame>"#,
    );
    drawing.files.push(("ObjectReplacements/Object 1".to_owned(), small()));
    let drawing = drawing.auto(&style("gr1", "", r#"fo:clip="rect(0cm, 0cm, 0cm, 0.1cm)""#));
    assert_eq!(shares_of(&drawing), None);
}
