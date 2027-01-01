//! SVG and WebP pictures carried by the `.odg` and VSDX writers with a PNG stand-in, and read back.
//! Every file here is built in code.

use std::collections::BTreeMap;
use std::io::Cursor;
use std::sync::Arc;

use diacraft_doc::{Document, Media, Shape};
use diacraft_engine::{ClipboardOffer, Session};
use diacraft_testkit::fixtures::blank_session;
use diacraft_testkit::mxfile::{base64, escape_attr, mxfile, plain_page};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, shape_with};
use diacraft_testkit::picture::{SVG_RED, SVG_SHAPES, WEBP_2X2_PIXELS, webp_2x2};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawings

/// A picture shape 2 inches by 1 inch (100 px to the inch), stretched to its box, with `media` and `bytes` as its picture.
pub(crate) fn picture_cell(id: &str, x: f64, media: &str, bytes: &[u8]) -> String {
    let style = format!("shape=image;imageAspect=0;image=data:image/{media},{}", base64(bytes));
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{x}\" y=\"100\" width=\"200\" height=\"100\" as=\"geometry\"/></mxCell>",
        escape_attr(&style)
    )
}

/// A drawing file of one page with `cells`, opened as a new drawing.
pub(crate) fn drawing(cells: &str) -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("art.drawio", mxfile(&[plain_page("Page-1", cells)]).as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir)
}

pub(crate) fn opened(dir: &Dir, file: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(file) }));
    s
}

/// A VSDX file of one page whose shape 2 is a picture of the SVG part `page.svg` of the package's media, with `bytes` in it.
pub(crate) fn picture_file(bytes: &[u8]) -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    let cells = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="4"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="1" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/><Cell N="LinePattern" V="0"/><Cell N="FillPattern" V="0"/><ForeignData ForeignType="Bitmap"><Rel r:id="rId1"/></ForeignData>"#;
    let shape = shape_with(2, r#" Type="Foreign""#, cells);
    VsdxBuilder::new()
        .page(PageSpec::new(1, "P").sheet(sheet).shapes(&shape).rel("rId1", &format!("{OD}image"), "../media/page.svg"))
        .with(Pkg::new().part(&format!("{DIR}/media/page.svg"), "image/svg+xml", bytes))
        .build()
}

fn shapes_of(doc: &Document) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    for page in doc.pages.iter() {
        let mut stack: Vec<Arc<Shape>> = page.shapes.iter().rev().cloned().collect();
        while let Some(shape) = stack.pop() {
            stack.extend(shape.children.iter().rev().cloned());
            out.push(shape);
        }
    }
    out
}

/// The pictures of every page, in order: the content type and the bytes.
fn pictures(doc: &Document) -> Vec<(String, Vec<u8>)> {
    shapes_of(doc)
        .iter()
        .filter_map(|s| s.foreign.as_ref().and_then(|f| f.picture.as_ref()))
        .map(|m| (m.content_type.to_string(), m.bytes.to_vec()))
        .collect()
}

fn both_kinds() -> String {
    format!("{}{}", picture_cell("v", 100.0, "svg+xml", SVG_RED), picture_cell("w", 400.0, "webp", &webp_2x2()))
}

fn both_pictures() -> Vec<(String, Vec<u8>)> {
    vec![("image/svg+xml".to_owned(), SVG_RED.to_vec()), ("image/webp".to_owned(), webp_2x2())]
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

/// The entries of an `.odg` package, by name.
pub(crate) fn odg_entries(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = diacraft_odg::package::Package::read(bytes, &diacraft_odg::Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

fn text_of<'a>(entries: &'a BTreeMap<String, Vec<u8>>, name: &str) -> &'a str {
    std::str::from_utf8(&entries[name]).unwrap()
}

/// The parts of a VSDX package, by name.
pub(crate) fn vsdx_parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    package.parts().map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

fn vsdx_type_of(bytes: &[u8], name: &str) -> String {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    package.content_type(name).unwrap_or_default().to_owned()
}

/// The first part whose name ends in `suffix` (the format's folder is left out of the names written here).
fn ending<'a>(parts: &'a BTreeMap<String, Vec<u8>>, suffix: &str) -> (&'a str, &'a [u8]) {
    parts.iter().find(|(n, _)| n.ends_with(suffix)).map(|(n, b)| (n.as_str(), b.as_slice())).unwrap_or_else(|| panic!("no part ends in {suffix}"))
}

/// The value of attribute `name` in the start tag `tag`.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    tag.get(at..)?.split('"').next()
}

/// Every start tag of `element` in `xml`, in order.
fn tags<'a>(xml: &'a str, element: &str) -> Vec<&'a str> {
    let open = format!("<{element}");
    xml.match_indices(&open)
        .filter(|(at, _)| matches!(xml.as_bytes().get(at + open.len()), Some(b' ' | b'>' | b'/')))
        .map(|(at, _)| &xml[at..at + xml[at..].find('>').unwrap() + 1])
        .collect()
}

/// The size a PNG's header says.
fn png_size(png: &[u8]) -> (u32, u32) {
    assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A], "a PNG");
    let word = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (word(16), word(20))
}

/// The pixels of a PNG, straight RGBA.
fn png_pixels(png: &[u8]) -> Vec<u8> {
    let decoder = png::Decoder::new(Cursor::new(png));
    let mut reader = decoder.read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut out).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    out.truncate(info.buffer_size());
    out
}

/// What each `draw:frame` that holds a picture names: its images as (href, `draw:mime-type`), in order.
fn frames(content: &str) -> Vec<Vec<(String, Option<String>)>> {
    content
        .split("<draw:frame")
        .skip(1)
        .map(|rest| {
            let body = rest.split("</draw:frame>").next().unwrap();
            tags(body, "draw:image")
                .into_iter()
                .map(|t| (attribute(t, "xlink:href").unwrap_or_default().to_owned(), attribute(t, "draw:mime-type").map(str::to_owned)))
                .collect()
        })
        .collect()
}

/// The media type a manifest's row gives `name`.
fn manifest_type<'a>(manifest: &'a str, name: &str) -> Option<&'a str> {
    tags(manifest, "manifest:file-entry")
        .into_iter()
        .find(|t| attribute(t, "manifest:full-path") == Some(name))
        .and_then(|t| attribute(t, "manifest:media-type"))
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ .odg

/// The frame holds the original first and the PNG second, and reads back as the original.
#[test]
fn an_svg_and_a_webp_picture_are_one_frame_each_with_a_png_second_and_open_again() {
    let (mut s, dir) = drawing(&both_kinds());
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("art.odg") }));
    assert_eq!(saved["warnings"], json!([]), "{saved}");
    let entries = odg_entries(&dir.read("art.odg"));
    let content = text_of(&entries, "content.xml");
    let manifest = text_of(&entries, "META-INF/manifest.xml");
    let held = frames(content);
    assert_eq!(held.len(), 2, "{content}");
    for (frame, (media, ext, bytes, size)) in
        held.iter().zip([("image/svg+xml", "svg", SVG_RED.to_vec(), (300, 150)), ("image/webp", "webp", webp_2x2(), (2, 2))])
    {
        assert_eq!(frame.len(), 2, "{content}");
        let (first, first_type) = &frame[0];
        let (second, second_type) = &frame[1];
        assert!(first.starts_with("Pictures/image") && first.ends_with(&format!(".{ext}")), "{first}");
        assert_eq!(first_type.as_deref(), Some(media));
        assert_eq!(manifest_type(manifest, first), Some(media));
        assert_eq!(entries[first], bytes, "the original bytes unchanged");
        assert!(second.ends_with(".png"), "{second}");
        assert_eq!(second_type.as_deref(), Some("image/png"));
        assert_eq!(manifest_type(manifest, second), Some("image/png"));
        assert_eq!(png_size(&entries[second]), size, "{media}");
    }
    // The WebP's pixels, and the red of the SVG on a transparent ground.
    assert_eq!(png_pixels(&entries[&held[1][1].0]), WEBP_2X2_PIXELS);
    let red = png_pixels(&entries[&held[0][1].0]);
    assert_eq!(&red[(150 * 300 / 2 + 150) * 4..(150 * 300 / 2 + 150) * 4 + 4], &[255, 0, 0, 255], "the middle of the picture is the rectangle's red");

    // Read back, and saved again with no edit: every entry the same bytes.
    let mut back = opened(&dir, "art.odg");
    assert_eq!(pictures(back.document().unwrap()), both_pictures());
    run(&mut back, "file.save", json!({}));
    let after = odg_entries(&dir.read("art.odg"));
    assert_eq!(after.keys().collect::<Vec<_>>(), entries.keys().collect::<Vec<_>>());
    for (name, bytes) in &entries {
        assert_eq!(&after[name], bytes, "{name} is written back as it was");
    }
}

/// A drawing kept in DiaCraft's own format holds the pictures' bytes, and a save of what it reopens as writes them the same way.
#[test]
fn the_native_format_keeps_the_bytes_and_a_later_save_writes_the_stand_ins_again() {
    let (mut s, dir) = drawing(&both_kinds());
    run(&mut s, "file.save_as", json!({ "path": dir.path("art.diacraft") }));
    let mut native = opened(&dir, "art.diacraft");
    assert_eq!(pictures(native.document().unwrap()), both_pictures());
    run(&mut native, "file.save_as", json!({ "path": dir.path("art.odg") }));
    let entries = odg_entries(&dir.read("art.odg"));
    assert_eq!(frames(text_of(&entries, "content.xml")).iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
    assert_eq!(pictures(opened(&dir, "art.odg").document().unwrap()), both_pictures());
}

/// A drawing whose pictures are `media`, built as a `.diacraft` so that no importer judges the bytes first.
#[expect(clippy::cast_precision_loss, reason = "the test's media list holds fewer than a hundred pictures, exact in f64")]
fn native_with(media: &[(&str, &[u8])]) -> (Session, Dir) {
    let cells: String = (0..media.len()).map(|i| picture_cell(&format!("p{i}"), 100.0 + 300.0 * i as f64, "svg+xml", SVG_RED)).collect();
    let (s, dir) = drawing(&cells);
    let mut doc = s.document().unwrap().clone();
    let mut page = (*doc.pages.get(0).unwrap().clone()).clone();
    for (at, (kind, bytes)) in media.iter().enumerate() {
        let mut shape = (**page.shapes.get(at).unwrap()).clone();
        let mut foreign = (**shape.foreign.as_ref().unwrap()).clone();
        foreign.picture = Some(Arc::new(Media { part: Arc::from("pic"), content_type: Arc::from(*kind), bytes: Arc::from(*bytes) }));
        shape.foreign = Some(Arc::new(foreign));
        page.shapes.set(at, Arc::new(shape)).unwrap();
    }
    doc.pages.set(0, Arc::new(page)).unwrap();
    let written = diacraft_native::write(&doc, &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap();
    dir.write("made.diacraft", &written.bytes);
    (opened(&dir, "made.diacraft"), dir)
}

/// An SVG whose root is not `svg` is carried first, with a placeholder PNG of the frame's size second, and the save says which shape.
#[test]
fn an_svg_that_cannot_be_drawn_is_carried_with_a_placeholder_and_a_note() {
    let bad: &[u8] = b"<picture xmlns=\"http://www.w3.org/2000/svg\"/>";
    let (mut s, dir) = native_with(&[("image/svg+xml", bad)]);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("bad.odg") }));
    let warnings = saved["warnings"].to_string();
    assert!(warnings.contains("could not be drawn"), "{warnings}");
    let name = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    assert!(warnings.contains(&format!("Sheet.{name}")) || warnings.contains("picture of"), "{warnings}");
    let entries = odg_entries(&dir.read("bad.odg"));
    let held = frames(text_of(&entries, "content.xml"));
    assert_eq!(held[0].len(), 2);
    assert_eq!(entries[&held[0][0].0], bad);
    assert_eq!(png_size(&entries[&held[0][1].0]), (300, 150));
}

/// Bytes of no kind are written in `.odg` as they are: writing a picture needs no drawing of it.
#[test]
fn bytes_of_no_kind_are_written_in_an_odg_as_they_are() {
    let (kind, bytes) = ("application/octet-stream", &b"nothing"[..]);
    let (mut s, dir) = native_with(&[(kind, bytes)]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("any.odg") }));
    let entries = odg_entries(&dir.read("any.odg"));
    let held = frames(text_of(&entries, "content.xml"));
    assert_eq!((held[0].len(), &held[0][0].0[..]), (1, "Pictures/image1.bin"), "{held:?}");
    assert_eq!(entries[&held[0][0].0], bytes);
}

/// A WMF picture is written in `.odg` with the bytes it has, as the picture its frame shows.
#[test]
fn a_wmf_is_written_in_an_odg_as_it_is() {
    let wmf = [0xD7, 0xCD, 0xC6, 0x9A, 0, 0, 0, 0];
    let (mut s, dir) = native_with(&[("image/x-wmf", &wmf)]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("drawn.odg") }));
    let entries = odg_entries(&dir.read("drawn.odg"));
    let held = frames(text_of(&entries, "content.xml"));
    assert_eq!(held[0].len(), 1, "one picture: {held:?}");
    let name = &held[0][0].0;
    assert!(std::path::Path::new(name).extension().is_some_and(|end| end == "wmf"), "{name}");
    assert_eq!(entries[name], wmf);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ VSDX

/// The picture parts of a saved VSDX file: for each `ForeignData` of the first page, its attributes and the part its `Rel` reaches.
fn foreign_data(parts: &BTreeMap<String, Vec<u8>>) -> Vec<(String, String)> {
    let page = std::str::from_utf8(ending(parts, "/pages/page1.xml").1).unwrap();
    let rels = std::str::from_utf8(ending(parts, "/pages/_rels/page1.xml.rels").1).unwrap();
    page.split("<ForeignData ")
        .skip(1)
        .map(|rest| {
            let body = rest.split("</ForeignData>").next().unwrap();
            let attrs = format!("<x {}", &body[..body.find('>').unwrap()]);
            let rel = tags(body, "Rel").into_iter().next().and_then(|t| attribute(t, "r:id")).unwrap();
            let target =
                tags(rels, "Relationship").into_iter().find(|t| attribute(t, "Id") == Some(rel)).and_then(|t| attribute(t, "Target")).unwrap();
            let name = target.rsplit_once("../").map_or(target, |(_, tail)| tail);
            (attrs, name.to_owned())
        })
        .collect()
}

/// The shape shows a PNG, the original rides as DiaCraft's own part, and reads back as the original.
#[test]
fn an_svg_and_a_webp_picture_show_as_png_with_the_originals_as_diacrafts_own_parts() {
    let (mut s, dir) = drawing(&both_kinds());
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("art.vsdx") }));
    assert!(saved["checked"]["classes"].as_array().is_some_and(Vec::is_empty), "{saved}");
    let bytes = dir.read("art.vsdx");
    let parts = vsdx_parts(&bytes);
    let shown = foreign_data(&parts);
    assert_eq!(shown.len(), 2, "{shown:?}");
    let (mut pngs, solution) = (Vec::new(), std::str::from_utf8(ending(&parts, "/solutions/solution1.xml").1).unwrap().to_owned());
    for ((attrs, name), size) in shown.iter().zip([(300, 150), (2, 2)]) {
        assert_eq!(attribute(attrs, "ForeignType"), Some("Bitmap"), "{attrs}");
        assert_eq!(attribute(attrs, "CompressionType"), Some("PNG"), "{attrs}");
        let (full, png) = ending(&parts, name);
        assert_eq!(vsdx_type_of(&bytes, full), "image/png");
        assert_eq!(png_size(png), size);
        pngs.push((full.to_owned(), png.to_vec()));
    }
    assert_eq!(png_pixels(&pngs[1].1), WEBP_2X2_PIXELS, "the WebP's pixels");
    for (suffix, media, original) in [(".svg", "image/svg+xml", SVG_RED.to_vec()), (".webp", "image/webp", webp_2x2())] {
        let (name, held) = ending(&parts, suffix);
        assert!(name.starts_with("/diacraft/blob"), "{name}");
        assert_eq!(vsdx_type_of(&bytes, name), media);
        assert_eq!(held, original, "{name}: the original bytes unchanged");
    }
    // The solution's items name the page, the shape's ID and the PNG part.
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    for (shape, (png, _)) in page.shapes.iter().zip(&pngs) {
        let item = tags(&solution, "dc:item")
            .into_iter()
            .find(|t| attribute(t, "kind") == Some("picture") && attribute(t, "id") == Some(&shape.id.to_string()))
            .unwrap_or_else(|| panic!("no item for shape {}: {solution}", shape.id));
        assert_eq!(attribute(item, "of"), Some(page.id.to_string().as_str()));
        assert!(solution.contains(&format!("part=\"{png}\"")), "{png}: {solution}");
    }

    // Read back: the originals, and a save with no edit writes the same parts.
    let mut back = opened(&dir, "art.vsdx");
    assert_eq!(pictures(back.document().unwrap()), both_pictures());
    run(&mut back, "file.save", json!({}));
    let after = vsdx_parts(&dir.read("art.vsdx"));
    assert_eq!(after, parts, "every part as it was");
}

/// The second half: with DiaCraft's solution part gone, the picture is the PNG.
#[test]
fn without_diacrafts_solution_part_the_picture_is_the_png() {
    let (mut s, dir) = drawing(&picture_cell("v", 100.0, "svg+xml", SVG_RED));
    run(&mut s, "file.save_as", json!({ "path": dir.path("art.vsdx") }));
    let bytes = dir.read("art.vsdx");
    let png = vsdx_parts(&bytes).into_iter().find(|(n, _)| n.ends_with(".png") && n.contains("/media/")).unwrap().1;
    // The package without the solution parts, their relationships and DiaCraft's parts, and without the rows that named them.
    let mut archive = diacraft_container::zip::Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|e| e.name.clone()).collect();
    let mut writer = diacraft_container::zip::ArchiveWriter::new();
    for (at, name) in names.iter().enumerate() {
        if name.contains("solutions/") || name.starts_with("diacraft/") {
            continue;
        }
        let data = archive.inflate(at, &mut diacraft_container::Work::default()).unwrap();
        let data = if name.ends_with("document.xml.rels") || name == "[Content_Types].xml" { without_rows(&data, "solution") } else { data };
        writer.add(name, &data, diacraft_container::zip::Method::Deflated).unwrap();
    }
    dir.write("bare.vsdx", &writer.finish().unwrap());
    assert_eq!(pictures(opened(&dir, "bare.vsdx").document().unwrap()), [("image/png".to_owned(), png)]);
}

/// The elements of a part that hold `word` taken out: each row or override of the content types and of a relationships part is one element.
fn without_rows(data: &[u8], word: &str) -> Vec<u8> {
    let xml = std::str::from_utf8(data).unwrap();
    let mut out = String::new();
    let mut rest = xml;
    while let Some(at) = rest.find('<') {
        let end = at + rest[at..].find('>').unwrap() + 1;
        out.push_str(&rest[..at]);
        if !rest[at..end].contains(word) {
            out.push_str(&rest[at..end]);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out.into_bytes()
}

/// An SVG whose root is not `svg` is written as a placeholder PNG, the bytes riding, and the save says which shape.
#[test]
fn an_svg_that_cannot_be_drawn_shows_a_placeholder_in_a_vsdx_file_and_a_note() {
    let bad: &[u8] = b"<picture xmlns=\"http://www.w3.org/2000/svg\"/>";
    let (mut s, dir) = native_with(&[("image/svg+xml", bad)]);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("bad.vsdx") }));
    let warnings = saved["warnings"].to_string();
    assert!(warnings.contains("could not be drawn for a VSDX file: its SVG rides as DiaCraft's own data"), "{warnings}");
    let parts = vsdx_parts(&dir.read("bad.vsdx"));
    let (_, name) = foreign_data(&parts).into_iter().next().unwrap();
    assert_eq!(png_size(ending(&parts, &name).1), (300, 150));
    assert_eq!(ending(&parts, ".svg").1, bad);

    // Another program's file, whose part stays in the file as it was: the save keeps the part and says so.
    let dir = Dir::new();
    let file = picture_file(bad);
    dir.write("part.vsdx", &file);
    let mut s = opened(&dir, "part.vsdx");
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("kept.vsdx") }));
    let warnings = saved["warnings"].to_string();
    assert!(
        warnings.contains("could not be drawn for a VSDX file: its SVG stays in the file as it was, and other programs may show it"),
        "{warnings}"
    );
    assert!(!warnings.contains("rides as DiaCraft's own data"), "{warnings}");
    let kept_parts = vsdx_parts(&dir.read("kept.vsdx"));
    assert_eq!(ending(&kept_parts, "/media/page.svg").1, bad);
}

/// Across `.odg`, VSDX and `.odg` again, the originals are unchanged and each file shows each picture.
#[test]
fn the_originals_come_back_unchanged_through_odg_and_vsdx_and_odg_again() {
    let (mut s, dir) = drawing(&both_kinds());
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let mut a = opened(&dir, "a.odg");
    run(&mut a, "file.save_as", json!({ "path": dir.path("b.vsdx") }));
    let parts = vsdx_parts(&dir.read("b.vsdx"));
    assert_eq!(foreign_data(&parts).len(), 2);
    let mut b = opened(&dir, "b.vsdx");
    assert_eq!(pictures(b.document().unwrap()), both_pictures());
    run(&mut b, "file.save_as", json!({ "path": dir.path("c.odg") }));
    let entries = odg_entries(&dir.read("c.odg"));
    let held = frames(text_of(&entries, "content.xml"));
    assert_eq!(held.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2], "each frame shows its picture and holds one PNG");
    assert_eq!(entries[&held[0][0].0], SVG_RED);
    assert_eq!(entries[&held[1][0].0], webp_2x2());
    assert_eq!(pictures(opened(&dir, "c.odg").document().unwrap()), both_pictures());
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the paste

/// A pasted SVG becomes editable shapes, so no paste makes an SVG picture of pasted bytes. A picture that holds SVG bytes reaches another
/// drawing by a copy and a paste of the shape; it is saved as `.odg` and as VSDX and opens with the SVG's bytes in both.
#[test]
fn a_pasted_svg_picture_is_saved_in_both_formats_and_opens_with_its_bytes() {
    let (mut from, _from_dir) = drawing(&picture_cell("v", 100.0, "svg+xml", SVG_RED));
    let id = from.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run(&mut from, "edit.copy", json!({ "ids": [id] }));
    let fragment = from.clipboard_fragment().unwrap().expect("the clipboard holds shapes").fragment;
    for file in ["pasted.odg", "pasted.vsdx"] {
        let dir = Dir::new();
        let mut saved = blank_session();
        saved.receive_clipboard(ClipboardOffer::Shapes(&fragment)).unwrap();
        run(&mut saved, "edit.paste", json!({}));
        assert_eq!(pictures(saved.document().unwrap()), [("image/svg+xml".to_owned(), SVG_RED.to_vec())]);
        run(&mut saved, "file.save_as", json!({ "path": dir.path(file) }));
        assert_eq!(pictures(opened(&dir, file).document().unwrap()), [("image/svg+xml".to_owned(), SVG_RED.to_vec())], "{file}");
    }
}

/// An open draws within its bounds (the lead's budget rule): of 200 different SVG pictures at most 128 have a stand-in, whatever the time
/// allows, and a save then makes a PNG for every one.
#[test]
fn an_open_of_many_pictures_draws_no_more_than_its_bound_and_a_save_draws_them_all() {
    let svg = |n: usize| {
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 4 4\"><!--{n}--><rect width=\"4\" height=\"4\" fill=\"#080\"/></svg>")
    };
    let cells: String = (0..200)
        .map(|n| {
            let style = format!("shape=image;imageAspect=0;image=data:image/svg+xml,{}", base64(svg(n).as_bytes()));
            format!(
                "<mxCell id=\"p{n}\" value=\"\" style=\"{}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"{}\" width=\"8\" height=\"8\" as=\"geometry\"/></mxCell>",
                escape_attr(&style),
                10 * (n % 20),
                10 * (n / 20)
            )
        })
        .collect();
    let (mut s, dir) = drawing(&cells);
    let drawn = |doc: &Document| {
        shapes_of(doc).iter().filter_map(|s| s.foreign.as_ref().and_then(|f| f.picture.as_ref())).filter(|m| doc.stand_ins.png(m).is_some()).count()
    };
    assert_eq!(pictures(s.document().unwrap()).len(), 200);
    run(&mut s, "file.save_as", json!({ "path": dir.path("many.diacraft") }));
    let back = opened(&dir, "many.diacraft");
    let first = drawn(back.document().unwrap());
    assert!((1..=128).contains(&first), "{first}");

    let mut back = back;
    let saved = run(&mut back, "file.save_as", json!({ "path": dir.path("many.vsdx") }));
    assert!(saved["warnings"].as_array().into_iter().flatten().all(|w| !w.as_str().unwrap_or_default().contains("could not be drawn")), "{saved}");
    let parts = vsdx_parts(&dir.read("many.vsdx"));
    assert_eq!(foreign_data(&parts).len(), 200, "each shape shows a PNG");
    assert_eq!(parts.iter().filter(|(name, _)| name.ends_with(".svg")).count(), 200, "each original once");
}

/// The PNG stand-in of an SVG picture is held, and the session's count of what it holds counts it (`session/held.rs`, `Held::of`: "the PNG stand-ins of pictures are no content,
/// and are held all the same", and `held::plan` adds what an edit drew). The count made by walking every document the session holds (`Session::model_held_exact`: "the same count,
/// made by walking every document the session holds, whole") is the one a save puts in its place (`Session::recount`), so the two must agree while the count says it is exact.
#[test]
fn the_count_made_whole_holds_the_stand_ins_the_kept_count_holds() {
    let dir = Dir::new();
    let path = dir.write("red.svg", SVG_RED);
    let mut s = blank_session();
    run(&mut s, "insert.picture", json!({ "path": path }));
    let pngs = s.document().map_or(0, |doc| doc.stand_ins.bytes());
    assert!(pngs > 0, "the SVG picture shows a PNG stand-in");
    assert_eq!(s.model_held_drifted(), Some(false), "the kept count says it is exact");
    assert_eq!(s.model_held(), s.model_held_exact(), "the kept count and the count made whole agree ({pngs} bytes of stand-ins)");
}

/// A second picture gives the drawing a new stand-in cache, a copy of the first one's, while the old cache stays held by the undo step. Both caches are held, so the kept count holds the whole new cache.
/// (Both pictures lie on the page, which therefore keeps its size: the count of an edit that only adds is exact.)
#[test]
fn a_new_stand_in_cache_is_held_whole_while_the_old_one_stays_in_an_undo_step() {
    let dir = Dir::new();
    let red = dir.write("red.svg", SVG_RED);
    let shapes = dir.write("shapes.svg", SVG_SHAPES);
    let mut s = blank_session();
    run(&mut s, "insert.picture", json!({ "path": red, "x": 1.0, "y": 1.0 }));
    let first = s.document().map_or(0, |doc| doc.stand_ins.bytes());
    assert!(first > 0, "the first SVG picture shows a PNG stand-in");
    run(&mut s, "insert.picture", json!({ "path": shapes, "x": 4.0, "y": 4.0 }));
    let second = s.document().map_or(0, |doc| doc.stand_ins.bytes());
    assert!(second > first, "the second picture gives the drawing a new stand-in cache");
    assert_eq!(s.model_held_drifted(), Some(false), "the kept count says it is exact");
    assert_eq!(s.model_held(), s.model_held_exact(), "the kept count and the count made whole agree after the new cache is drawn");
}

/// A picture that passes the edge of the page makes the page grow (Auto Size), which carries the first picture's shape and writes the page's cells. The count may then be more than what is held,
/// by what the old and the new cells share, and is never less.
#[test]
fn a_picture_that_makes_the_page_grow_leaves_the_kept_count_no_less_than_what_is_held() {
    let dir = Dir::new();
    let red = dir.write("red.svg", SVG_RED);
    let shapes = dir.write("shapes.svg", SVG_SHAPES);
    let mut s = blank_session();
    run(&mut s, "insert.picture", json!({ "path": red, "x": 1.0, "y": 1.0 }));
    let height = |s: &diacraft_engine::Session| {
        let page = s.document().and_then(|doc| doc.pages.get(0)).expect("a page");
        format!("{:?}", page.sheet.cell("PageHeight").map(|cell| &cell.value))
    };
    let before = height(&s);
    // (Its lower edge is below the page's.)
    run(&mut s, "insert.picture", json!({ "path": shapes, "x": 4.0, "y": 1.0 }));
    assert_ne!(height(&s), before, "the page grew");
    let (kept, exact) = (s.model_held().expect("a count"), s.model_held_exact().expect("a count"));
    assert!(kept >= exact, "the kept count {kept} is no less than what is held, {exact}");
}
