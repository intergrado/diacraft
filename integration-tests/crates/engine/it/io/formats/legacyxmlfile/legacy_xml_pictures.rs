//! The Windows metafiles of a legacy XML drawing, drawn on the page, exported, saved and copied. The metafiles are made here.

use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit_base::base64::base64_lines;
use diacraft_testkit_base::wmf;
use serde_json::{Value, json};

use crate::draw::copy::clip_picture::{Image, bundled, readback};
use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::doc;
use crate::io::formats::legacyxmlfile::legacy_xml_open::document;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

const RED: [u8; 4] = [255, 0, 0, 255];

/// Where, in the box of a picture 100 by 50 units, a point inside the red rectangle is (20 and 30 from the top left), as shares of the box from its lower
/// left corner.
const IN_THE_RECTANGLE: (f64, f64) = (0.2, 0.4);

fn cells(pairs: &[(&str, f64)]) -> String {
    pairs.iter().map(|(name, value)| format!("<{name}>{value}</{name}>")).collect()
}

/// The frame of a shape 2 by 1 at the pin `(x, y)`, pinned at its middle.
fn framed(x: f64, y: f64) -> String {
    let xform = cells(&[("PinX", x), ("PinY", y), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)]);
    format!("<XForm>{xform}</XForm>")
}

/// A picture's data: a Windows metafile as the metafile word of the format, mapped anisotropically.
fn data(bytes: &[u8]) -> String {
    format!("<ForeignData ForeignType='EnhMetaFile' MappingMode='8' ExtentX='5080' ExtentY='2540'>{}</ForeignData>", base64_lines(bytes, 76, "\r\n"))
}

/// The shape `id` at `(x, y)` that holds the metafile `bytes`.
fn picture_shape(id: u32, (x, y): (f64, f64), bytes: &[u8]) -> String {
    format!("<Shape ID='{id}' Type='Foreign'>{}{}</Shape>", framed(x, y), data(bytes))
}

/// A page of 10 by 7 inches that holds `shapes`.
fn page(shapes: &str) -> String {
    let size = cells(&[("PageWidth", 10.0), ("PageHeight", 7.0)]);
    format!("<Pages><Page ID='1' NameU='P' Name='P'><PageSheet><PageProps>{size}</PageProps></PageSheet><Shapes>{shapes}</Shapes></Page></Pages>")
}

/// Opens `name`, a document of this format with `body`, in a new session.
fn opened(dir: &Dir, name: &str, body: &str) -> (Session, Value) {
    let path = dir.write(name, document(body).as_bytes());
    let mut s = Session::isolated();
    let reply = run(&mut s, "file.open", json!({"path": path}));
    (s, reply)
}

/// The page of `s` as `file.export` writes it, in the file type of `extension`.
fn exported(s: &mut Session, dir: &Dir, extension: &str) -> Vec<u8> {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let name = format!("out{}.{extension}", MADE.fetch_add(1, Ordering::Relaxed));
    run(s, "file.export", json!({"path": dir.path(&name)}));
    dir.read(&name)
}

/// The pixel of the export of the first page where the paper point `(x, y)` is drawn, at 96 to the inch.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a point on the page gives a pixel count that is not negative")]
fn pixel(image: &Image, (x, y): (f64, f64)) -> [u8; 4] {
    let height = f64::from(image.height) / 96.0;
    image.pixel((x * 96.0) as u32, ((height - y) * 96.0) as u32)
}

/// The paper point inside the red rectangle of the picture that the shape `id` of the first page shows. A flat drawing that another program wrote may
/// number its first page 0.
fn inside(s: &Session, id: u32) -> (f64, f64) {
    let resolver = Resolver::new(doc(s));
    let page = doc(s).pages.iter().next().unwrap().id;
    let sheet = SheetRef::Shape(doc(s).find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on the first page")));
    let [pin_x, pin_y, width, height, loc_x, loc_y] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|name| {
        let held = resolver.resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell);
        held.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("shape {id} has no {name}"))
    });
    (pin_x - loc_x + IN_THE_RECTANGLE.0 * width, pin_y - loc_y + IN_THE_RECTANGLE.1 * height)
}

/// The `ID` of the first shape of the first page.
fn first_shape(s: &Session) -> u32 {
    doc(s).pages.iter().next().unwrap().shapes.get(0).unwrap().id
}

/// Holds the page of `s` to the red of the rectangle at each of `points`, in a PNG export.
#[track_caller]
fn red_at(s: &mut Session, dir: &Dir, points: &[(f64, f64)], what: &str) {
    let image = Image::of(&exported(s, dir, "png"));
    for point in points {
        assert_eq!(pixel(&image, *point), RED, "{what}: at {point:?}");
    }
}

#[test]
fn a_windows_metafile_is_drawn_on_the_page_and_in_the_exports_as_drawn_shapes() {
    bundled();
    for (bytes, what) in [(wmf::rect_and_line(true), "a window"), (wmf::rect_and_line(false), "no window"), (wmf::placeable(), "a placeable header")]
    {
        let dir = Dir::new();
        // The frame of the `Foreign` section, where the file has one, else the shape's box.
        let foreign = "<Foreign><ImgOffsetX>0</ImgOffsetX><ImgOffsetY>0</ImgOffsetY><ImgWidth>2</ImgWidth><ImgHeight>1</ImgHeight></Foreign>";
        let shapes =
            format!("{}<Shape ID='2' Type='Foreign'>{}{foreign}{}</Shape>", picture_shape(1, (2.0, 2.0), &bytes), framed(6.0, 2.0), data(&bytes));
        let (mut s, reply) = opened(&dir, "a.vdx", &page(&shapes));
        assert_eq!(reply["imported"]["notes"], json!([]), "{what}");
        assert_eq!(reply["file"]["warnings"], json!([]), "{what}");
        let points = [inside(&s, 1), inside(&s, 2)];
        red_at(&mut s, &dir, &points, what);
        let image = Image::of(&exported(&mut s, &dir, "png"));
        assert_eq!(pixel(&image, (2.7, 2.3)), [255, 255, 255, 255], "{what}: beside the rectangle and the line");

        let svg = String::from_utf8(exported(&mut s, &dir, "svg")).unwrap().to_ascii_lowercase();
        assert!(svg.contains("#ff0000") && !svg.contains("<image"), "{what}: drawn as shapes and not as a picture of pixels");
        let pdf = readback::read(&exported(&mut s, &dir, "pdf"));
        assert!(!pdf.with_colour([255, 0, 0]).is_empty() && pdf.every_picture().is_empty(), "{what}");
    }
}

#[test]
fn a_windows_metafile_is_drawn_after_every_save() {
    bundled();
    for extension in ["vsdx", "odg", "diacraft"] {
        let dir = Dir::new();
        let (mut s, _) = opened(&dir, "a.vdx", &page(&picture_shape(1, (2.0, 2.0), &wmf::rect_and_line(false))));
        let saved = dir.path(&format!("saved.{extension}"));
        run(&mut s, "file.save_as", json!({"path": saved}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": saved}));
        check_session(&s).unwrap();
        let points = [inside(&s, first_shape(&s))];
        red_at(&mut s, &dir, &points, extension);
    }
}

#[test]
fn the_vsdx_holds_the_metafile_as_its_own_part() {
    let bytes = wmf::rect_and_line(true);
    let dir = Dir::new();
    let (mut s, _) = opened(&dir, "a.vdx", &page(&picture_shape(1, (2.0, 2.0), &bytes)));
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    let package = diacraft_opc::Package::read(&dir.read("saved.vsdx"), &diacraft_opc::Limits::default()).unwrap();
    let media = package.parts().find(|name| name.ends_with(".emf")).expect("a part named .emf").to_owned();
    assert_eq!(package.part(&media).unwrap(), bytes.as_slice());
    assert_eq!(package.content_type(&media), Some("image/x-emf"));
    let page_name = package.parts().find(|name| name.ends_with("/page1.xml")).expect("the page part").to_owned();
    let page_xml = String::from_utf8(package.part(&page_name).unwrap().to_vec()).unwrap();
    assert!(page_xml.contains("<ForeignData ForeignType=\"EnhMetaFile\""), "{page_xml}");
    let rels = package.rels(&page_name).unwrap();
    let file = media.rsplit('/').next().unwrap();
    assert!(rels.items.iter().any(|rel| rel.target.as_deref().is_some_and(|target| target.ends_with(file))), "{:?}", rels.items);
}

#[test]
fn a_windows_metafile_is_saved_in_a_flat_drawing_and_drawn_when_it_is_opened_again() {
    bundled();
    let dir = Dir::new();
    let (mut from, _) = opened(&dir, "a.vdx", &page(&picture_shape(1, (2.0, 2.0), &wmf::rect_and_line(true))));
    run(&mut from, "edit.copy", json!({"page": 1, "ids": [1]}));
    let flat = dir.write("a.fodg", &crate::support::odg_build::Drawing::new().page("").flat_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": flat}));
    let pasted = paste_from(&mut s, &fragment_of(&from));
    let id = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    let point = inside(&s, id);
    red_at(&mut s, &dir, &[point], "pasted");
    run(&mut s, "file.save", json!({}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": flat}));
    let point = inside(&s, first_shape(&s));
    red_at(&mut s, &dir, &[point], "the flat drawing opened again");
}

#[test]
fn a_windows_metafile_goes_along_in_a_copy_to_another_drawing() {
    bundled();
    let dir = Dir::new();
    let (mut from, _) = opened(&dir, "a.vdx", &page(&picture_shape(1, (2.0, 2.0), &wmf::rect_and_line(false))));
    run(&mut from, "edit.copy", json!({"page": 1, "ids": [1]}));
    let mut to = blank_session();
    let pasted = paste_from(&mut to, &fragment_of(&from));
    check_session(&to).unwrap();
    let id = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    let point = inside(&to, id);
    red_at(&mut to, &dir, &[point], "the other drawing");
}

/// The masters of a drawing: one picture 2 by 1.
fn masters() -> String {
    format!(
        "<Masters><Master ID='2' NameU='Pic' Name='Pic'><Shapes><Shape ID='5' Type='Foreign'>{}{}</Shape></Shapes></Master></Masters>",
        framed(1.0, 0.5),
        data(&wmf::rect_and_line(true))
    )
}

/// The shape `id` at `(x, y)` that is an instance of master 2.
fn instance(id: u32, (x, y): (f64, f64)) -> String {
    format!("<Shape ID='{id}' Type='Foreign' Master='2'><XForm>{}</XForm></Shape>", cells(&[("PinX", x), ("PinY", y)]))
}

#[test]
fn a_windows_metafile_is_drawn_in_a_group_and_in_each_instance_of_a_master() {
    bundled();
    let dir = Dir::new();
    let group = format!(
        "<Shape ID='1' Type='Group'>{}<Shapes>{}</Shapes></Shape>",
        framed(2.0, 5.0),
        picture_shape(2, (1.0, 0.5), &wmf::rect_and_line(false))
    );
    let shapes = format!("{group}{}{}", instance(3, (6.0, 2.0)), instance(4, (6.0, 5.0)));
    let (mut s, reply) = opened(&dir, "a.vdx", &format!("{}{}", masters(), page(&shapes)));
    assert_eq!(reply["imported"]["notes"], json!([]));
    // The group's box starts at (1, 4.5), and its member fills it: the point is 0.2 by 0.4 of the 2 by 1 of the box.
    let points = [(1.4, 4.9), inside(&s, 3), inside(&s, 4)];
    red_at(&mut s, &dir, &points, "as opened");
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    run(&mut s, "file.open", json!({"path": dir.path("saved.vsdx")}));
    red_at(&mut s, &dir, &points, "as saved and opened again");
}

#[test]
fn a_stencil_keeps_the_picture_of_its_master() {
    bundled();
    let dir = Dir::new();
    let (mut s, reply) = opened(&dir, "t.vsx", &format!("{}{}", masters(), page(&instance(1, (2.0, 2.0)))));
    assert_eq!(reply["imported"]["notes"], json!([]));
    let held = |s: &Session| doc(s).master(2).unwrap().shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.clone().unwrap();
    assert_eq!(held(&s).bytes.as_ref(), wmf::rect_and_line(true).as_slice());
    let points = [inside(&s, 1)];
    red_at(&mut s, &dir, &points, "as opened");
    let saved = dir.path("saved.vssx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    run(&mut s, "file.open", json!({"path": saved}));
    assert_eq!(held(&s).bytes.as_ref(), wmf::rect_and_line(true).as_slice());
    red_at(&mut s, &dir, &points, "as saved and opened again");
}

#[test]
fn the_words_after_the_open_count_what_is_still_left_out() {
    let dir = Dir::new();
    let pictured = picture_shape(1, (2.0, 2.0), &wmf::rect_and_line(true));
    let (_, reply) = opened(&dir, "a.vdx", &page(&pictured));
    assert_eq!((&reply["imported"]["notes"], &reply["file"]["warnings"]), (&json!([]), &json!([])));
    let object = format!("<Shape ID='2' Type='Foreign'>{}<ForeignData ForeignType='Object'>AAAA</ForeignData></Shape>", framed(6.0, 2.0));
    let (_, reply) = opened(&dir, "b.vdx", &page(&format!("{pictured}{object}")));
    let imported = diacraft_engine::import::Imported::from_json(&reply["imported"]).unwrap();
    let counted: Vec<(&str, u64)> = imported.notes.iter().map(|note| (note.class.as_str(), note.count)).collect();
    assert_eq!(counted, [("vdx_picture_left_out", 1)]);
}

/// A metafile whose later records say sizes past its bytes opens the drawing: the metafile is read when it is drawn, within the reader's limits.
#[test]
fn a_hostile_metafile_never_fails_the_open() {
    bundled();
    let dir = Dir::new();
    let mut bytes = wmf::rect_and_line(true);
    // The second record of the file, after the header of 18 bytes and the window's origin of 10.
    bytes[28..32].copy_from_slice(&u32::MAX.to_le_bytes());
    let (mut s, reply) = opened(&dir, "a.vdx", &page(&picture_shape(1, (2.0, 2.0), &bytes)));
    assert_eq!(reply["imported"]["notes"], json!([]));
    let png = Image::of(&exported(&mut s, &dir, "png"));
    assert_eq!((png.width, png.height), (960, 672));
}
