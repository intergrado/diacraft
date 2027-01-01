//! `diacraft-cli export` and `convert` to the picture types, with their options, run through the binary over drawings built in code.

use std::path::Path;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_render::export::{TextMode, export_png};
use diacraft_render::{Parallel, Renderer, default_threads};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::Value;

use super::export::drawing;
use crate::{TempDir, cli, json_lines, s, text};

/// The options this module adds to `export` and `convert`, as the help page labels them.
const OPTIONS: [&str; 23] = [
    "--part PART",
    "--shapes IDS",
    "--size SIZE",
    "--colors WORD",
    "--reduction WORD",
    "--compression WORD",
    "--quality N",
    "--interlace",
    "--no-interlace",
    "--progressive",
    "--background COLOR",
    "--transparent-color COLOR",
    "--rotate SIDE",
    "--flip WAY",
    "--pages PAGES",
    "--view AREA",
    "--color-as-black",
    "--no-background",
    "--no-properties",
    "--no-tags",
    "--pdf-a",
    "--minimum-size",
    "--contents-name TEXT",
];

/// A filled triangle in a shape 1 by 1 inch: it draws with no style sheet to say how.
pub(crate) const TRIANGLE: &str = r##"<Cell N="FillForegnd" V="#336699"/><Cell N="FillPattern" V="1"/><Section N="Geometry" IX="0">
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"##;

/// Exports `drawing` to `name` with `extra` and returns the line and the bytes written.
fn exported(dir: &TempDir, drawing: &Path, name: &str, extra: &[&str]) -> (Value, Vec<u8>) {
    let out = dir.path(name);
    let mut args = vec!["export", s(drawing), "--out", s(&out), "--bundled-fonts"];
    args.extend_from_slice(extra);
    let run = cli(&args, None);
    assert!(run.status.success(), "{args:?}: {}", text(&run.stderr));
    let line = json_lines(&run.stdout).remove(0);
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(line["bytes"].as_u64(), Some(bytes.len() as u64), "{name}");
    (line, bytes)
}

fn le16(bytes: &[u8], at: usize) -> u32 {
    u32::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]))
}

fn le32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn be16(bytes: &[u8], at: usize) -> u32 {
    u32::from(u16::from_be_bytes([bytes[at], bytes[at + 1]]))
}

/// The width and height of a PNG.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    let be32 = |at: usize| (be16(bytes, at) << 16) | be16(bytes, at + 2);
    (be32(16), be32(20))
}

/// The width and height of a JPG, from its start-of-frame marker.
fn jpg_size(bytes: &[u8]) -> (u32, u32) {
    let mut at = 2;
    while at + 9 < bytes.len() {
        assert_eq!(bytes[at], 0xFF, "a marker at {at}");
        if matches!(bytes[at + 1], 0xC0..=0xC2) {
            return (be16(bytes, at + 7), be16(bytes, at + 5));
        }
        at += 2 + be16(bytes, at + 2) as usize;
    }
    panic!("no start of frame");
}

/// The number under `tag` in the first directory of a TIFF.
fn tiff_tag(bytes: &[u8], tag: u32) -> u32 {
    let big = bytes.starts_with(b"MM");
    let u16_at = |at: usize| if big { be16(bytes, at) } else { le16(bytes, at) };
    let u32_at = |at: usize| if big { (be16(bytes, at) << 16) | be16(bytes, at + 2) } else { le32(bytes, at) };
    let directory = u32_at(4) as usize;
    for entry in 0..u16_at(directory) as usize {
        let at = directory + 2 + 12 * entry;
        if u16_at(at) == tag {
            return if u16_at(at + 2) == 3 { u16_at(at + 8) } else { u32_at(at + 8) };
        }
    }
    panic!("no tag {tag}");
}

/// The width and height in a raster picture's own header.
fn raster_size(format: &str, bytes: &[u8]) -> (u32, u32) {
    match format {
        "png" => png_size(bytes),
        "jpg" => jpg_size(bytes),
        "gif" => (le16(bytes, 6), le16(bytes, 8)),
        "bmp" => (le32(bytes, 18), le32(bytes, 22).cast_signed().unsigned_abs()),
        _ => (tiff_tag(bytes, 256), tiff_tag(bytes, 257)),
    }
}

fn line_size(line: &Value) -> (u32, u32) {
    let side = |key: &str| u32::try_from(line[key].as_u64().unwrap()).unwrap();
    (side("width"), side("height"))
}

#[test]
fn every_picture_type_is_written_and_starts_with_its_signature() {
    let dir = TempDir::new("export-types");
    let drawing = dir.write("d.vsdx", &drawing());
    let cases: [(&str, &str, &[&[u8]]); 11] = [
        ("p.png", "png", &[b"\x89PNG\r\n\x1a\n"]),
        ("p.jpg", "jpg", &[&[0xFF, 0xD8, 0xFF]]),
        ("p.JPEG", "jpg", &[&[0xFF, 0xD8, 0xFF]]),
        ("p.jfif", "jpg", &[&[0xFF, 0xD8, 0xFF]]),
        ("p.gif", "gif", &[b"GIF89a", b"GIF87a"]),
        ("p.tif", "tiff", &[b"II*\0", b"MM\0*"]),
        ("p.TIFF", "tiff", &[b"II*\0", b"MM\0*"]),
        ("p.bmp", "bmp", &[b"BM"]),
        ("p.emf", "emf", &[&[1, 0, 0, 0]]),
        ("p.wmf", "wmf", &[&[0xD7, 0xCD, 0xC6, 0x9A]]),
        ("p.jpe", "jpg", &[&[0xFF, 0xD8, 0xFF]]),
    ];
    for (name, format, signatures) in cases {
        let (line, bytes) = exported(&dir, &drawing, name, &[]);
        assert_eq!(line["format"], format, "{name}");
        assert_eq!(line["page"]["name"], "First page", "{name}");
        assert!(signatures.iter().any(|start| bytes.starts_with(start)), "{name}: {:?}", &bytes[..8]);
        for field in ["out", "width", "height", "bytes", "skipped"] {
            assert!(!line[field].is_null(), "{name}: {field} in {line}");
        }
        for field in ["scope", "ppi", "part"] {
            assert!(line.get(field).is_none(), "{name}: {field} in {line}");
        }
        if matches!(format, "emf" | "wmf") {
            assert!(line_size(&line).0 > 0 && line_size(&line).1 > 0, "{line}");
        } else {
            assert_eq!(raster_size(format, &bytes), line_size(&line), "{name}");
            assert_eq!(line_size(&line), (384, 288), "{name}: a 4 by 3 inch page at 96");
        }
    }
    assert_eq!(&std::fs::read(dir.path("p.emf")).unwrap()[40..44], b" EMF");
}

#[test]
fn the_size_the_resolution_and_the_turn_reach_the_picture() {
    let dir = TempDir::new("export-size");
    let drawing = dir.write("d.vsdx", &drawing());
    for (name, format, extra, size) in [
        ("a.png", "png", &["--size", "400x300"][..], (400, 300)),
        ("b.jpg", "jpg", &["--size", "400x300px"], (400, 300)),
        ("c.gif", "gif", &["--size", "4x2in"], (384, 192)),
        ("d.tif", "tiff", &["--size", "10x5cm"], (378, 189)),
        ("e.bmp", "bmp", &["--size", "400x300"], (400, 300)),
        ("f.jpg", "jpg", &["--dpi", "150"], (600, 450)),
        ("g.png", "png", &["--rotate", "left"], (288, 384)),
        ("h.bmp", "bmp", &["--rotate", "right"], (288, 384)),
    ] {
        let (line, bytes) = exported(&dir, &drawing, name, extra);
        assert_eq!(line_size(&line), size, "{name} {extra:?}");
        assert_eq!(raster_size(format, &bytes), size, "{name} {extra:?}");
    }
}

#[test]
fn the_part_is_the_page_the_content_or_the_chosen_shapes() {
    let dir = TempDir::new("export-part");
    let drawing = dir.write("d.vsdx", &drawing());
    let (page, _) = exported(&dir, &drawing, "page.png", &["--part", "page"]);
    assert_eq!(line_size(&page), (384, 288));
    let (content, _) = exported(&dir, &drawing, "content.png", &["--part", "content"]);
    assert!(line_size(&content).0 < 384 && line_size(&content).1 < 288, "{content}");
    // The red box is 2 by 1 inches, with no line.
    let (chosen, _) = exported(&dir, &drawing, "chosen.png", &["--part", "selection", "--shapes", "1"]);
    assert_eq!(line_size(&chosen), (192, 96));
    for name in ["s.svg", "s.pdf", "s.emf", "s.wmf"] {
        let (line, _) = exported(&dir, &drawing, name, &["--part", "selection", "--shapes", "1,2"]);
        assert!(line_size(&line).0 > 0, "{name}: {line}");
    }
}

#[test]
fn the_choices_of_a_type_reach_the_file() {
    let dir = TempDir::new("export-choices");
    let drawing = dir.write("d.vsdx", &drawing());
    let bytes = |name: &str, extra: &[&str]| exported(&dir, &drawing, name, extra).1;
    assert_eq!((bytes("i.png", &["--interlace"])[28], bytes("n.png", &["--no-interlace"])[28]), (1, 0));
    assert!(bytes("p.jpg", &["--progressive"]).windows(2).any(|w| w == [0xFF, 0xC2]), "a progressive JPG");
    assert!(bytes("low.jpg", &["--quality", "5"]).len() < bytes("high.jpg", &["--quality", "100"]).len());
    assert_eq!(tiff_tag(&bytes("b.tif", &["--colors", "bilevel"]), 258), 1, "one bit a sample");
    assert_eq!(tiff_tag(&bytes("z.tif", &["--compression", "lzw"]), 259), 5, "LZW");
    assert_eq!(le32(&bytes("r.bmp", &["--compression", "rle"]), 30), 1, "run lengths of 8 bits");
    let blue = bytes("blue.bmp", &["--background", "#0000FF", "--colors", "true"]);
    let at = le32(&blue, 10) as usize;
    assert_eq!(&blue[at..at + 3], [0xFF, 0, 0], "the corner of the page is the background");
    let see_through = bytes("t.gif", &["--transparent-color", "#FF0000"]);
    assert!(see_through.windows(4).any(|w| w[..3] == [0x21, 0xF9, 0x04] && w[3] & 1 == 1), "a see-through colour");
    let as_it_is = bytes("as.png", &["--size", "384x288"]);
    for (name, extra) in [("h.png", &["--flip", "horizontal"]), ("v.png", &["--flip", "vertical"]), ("w.png", &["--flip", "both"])] {
        assert_ne!(bytes(name, extra), as_it_is, "{extra:?}");
    }
    let sixteen = |name: &str, way: &str| bytes(name, &["--colors", "16", "--reduction", way]);
    assert_ne!(sixteen("c.bmp", "halftone"), sixteen("d.bmp", "none"), "the dots of a halftone");
}

#[test]
fn an_option_the_type_has_not_or_a_value_it_cannot_take_is_refused_before_the_drawing_is_read() {
    let dir = TempDir::new("export-refused");
    // No drawing is there: a mistake in the line is told before anything is read.
    let missing = dir.path("nothing.vsdx");
    let cases: [(&str, &[&str], &str); 34] = [
        ("a.jpg", &["--quality", "101"], "--quality"),
        ("a.jpg", &["--quality", "1.5"], "--quality"),
        ("a.png", &["--quality", "90"], "--quality is for a JPG"),
        ("a.png", &["--part", "selection"], "--shapes"),
        ("a.png", &["--shapes", "1"], "--part selection"),
        ("a.png", &["--part", "page", "--shapes", "1"], "--part selection"),
        ("a.png", &["--part", "selection", "--shapes", "1,x"], "--shapes"),
        ("a.png", &["--part", "selection", "--shapes", ""], "--shapes"),
        ("a.png", &["--part", "whole"], "--part"),
        ("a.png", &["--size", "0x10"], "--size"),
        ("a.png", &["--size", "10"], "--size"),
        ("a.png", &["--size", "infx10"], "--size"),
        ("a.png", &["--colors", "cmyk"], "--colors"),
        ("a.jpg", &["--colors", "bilevel"], "--colors"),
        ("a.gif", &["--colors", "256"], "--colors"),
        ("a.png", &["--reduction", "few"], "--reduction"),
        ("a.jpg", &["--reduction", "none"], "--reduction"),
        ("a.bmp", &["--compression", "lzw"], "--compression"),
        ("a.png", &["--compression", "none"], "--compression"),
        ("a.jpg", &["--interlace"], "--interlace"),
        ("a.png", &["--interlace", "--no-interlace"], "--no-interlace"),
        ("a.png", &["--progressive"], "--progressive"),
        ("a.svg", &["--background", "#112233"], "--background"),
        ("a.png", &["--background", "red"], "--background"),
        ("a.jpg", &["--transparent-color", "#112233"], "--transparent-color"),
        ("a.gif", &["--transparent", "--transparent-color", "#112233"], "--transparent-color"),
        ("a.emf", &["--size", "10x10"], "--size"),
        ("a.jpg", &["--transparent"], "--transparent"),
        ("a.wmf", &["--dpi", "96"], "--dpi"),
        ("a.gif", &["--text", "outlines"], "--text"),
        ("a.pdf", &["--rotate", "left"], "--rotate"),
        ("a.jpg", &["--rotate", "up"], "--rotate"),
        ("a.jpg", &["--flip", "sideways"], "--flip"),
        ("a.html", &["--part", "content"], "--part"),
    ];
    for (name, extra, words) in cases {
        for command in ["export", "convert"] {
            // `convert` writes no web page, so it has nothing to say about its options.
            if command == "convert" && name == "a.html" {
                continue;
            }
            let out = dir.path(name);
            let mut args = vec![command, s(&missing), "--out", s(&out)];
            args.extend_from_slice(extra);
            let run = cli(&args, None);
            let stderr = text(&run.stderr);
            assert_eq!(run.status.code(), Some(2), "{args:?}: {stderr}");
            assert!(stderr.contains(words), "{args:?}: {stderr}");
            assert!(!out.exists() && run.stdout.is_empty(), "{args:?}");
        }
    }
    let run = cli(&["convert", s(&missing), "--out", s(&dir.path("a.vsdx")), "--quality", "50"], None);
    assert_eq!(run.status.code(), Some(2), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("--quality is for a picture"), "{}", text(&run.stderr));
}

#[test]
fn convert_writes_a_picture_type_and_never_the_drawing() {
    let dir = TempDir::new("convert-types");
    let original = drawing();
    let input = dir.write("a.vsdx", &original);
    let out = dir.path("b.tif");
    let run = cli(&["convert", s(&input), "--out", s(&out), "--bundled-fonts"], None);
    assert!(run.status.success(), "{}", text(&run.stderr));
    let line = json_lines(&run.stdout).remove(0);
    assert_eq!((line["in"].clone(), line["format"].clone()), ("vsdx".into(), "tiff".into()), "{line}");
    let written = std::fs::read(&out).unwrap();
    assert_eq!(raster_size("tiff", &written), line_size(&line));
    let run = cli(&["convert", s(&input), "--out", s(&dir.path("b"))], None);
    assert_eq!(run.status.code(), Some(2), "{}", text(&run.stderr));
    #[cfg(unix)]
    {
        let link = dir.path("link.jpg");
        std::os::unix::fs::symlink(&input, &link).unwrap();
        for command in ["export", "convert"] {
            let run = cli(&[command, s(&input), "--out", s(&link)], None);
            assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
            assert!(text(&run.stderr).contains("--out is the drawing itself"), "{}", text(&run.stderr));
            assert_eq!(std::fs::read(&input).unwrap(), original, "the drawing is as it was");
        }
    }
}

#[test]
fn a_picture_that_cannot_be_written_is_said_in_the_words_an_export_has() {
    let dir = TempDir::new("export-unwritten");
    let drawing = dir.write("d.vsdx", &drawing());
    let nowhere = dir.path("no-such-folder").join("p.jpg");
    let folder = dir.path("folder.jpg");
    std::fs::create_dir(&folder).unwrap();
    for (out, words) in [(&nowhere, "a folder in the path is not there"), (&folder, "the path is a folder")] {
        let run = cli(&["export", s(&drawing), "--out", s(out)], None);
        assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
        assert!(text(&run.stderr).contains(&format!("cannot write the file: {words}")), "{}", text(&run.stderr));
    }
}

/// Such a name is a diagram inside a picture to the engine, with every page in it: `export` writes one page, so it writes no such file.
#[test]
fn export_never_puts_the_whole_drawing_inside_a_picture() {
    let dir = TempDir::new("export-drawio-name");
    let drawing = dir.write("d.vsdx", &framed());
    for name in ["p.drawio.svg", "p.DRAWIO.PNG"] {
        let out = dir.path(name);
        let run = cli(&["export", s(&drawing), "--page", "1", "--out", s(&out)], None);
        assert_eq!(run.status.code(), Some(2), "{name}: {}", text(&run.stderr));
        assert!(text(&run.stderr).contains("`convert` writes it"), "{name}: {}", text(&run.stderr));
        assert!(!out.exists(), "{name}");
    }
}

/// A page with `hidden` boxes on a layer that is not visible, and one box that is.
fn layered(hidden: u32) -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="5"/><Cell N="PageHeight" V="4"/><Section N="Layer"><Row IX="0"><Cell N="Name" V="hid"/><Cell N="Visible" V="0"/></Row></Section>"#;
    let boxed = |id: u32, layer: &str| {
        let cells = format!(r#"<Cell N="PinX" V="{id}"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>{layer}"#);
        shape(id, &(cells + TRIANGLE))
    };
    let shapes: String = (1..=hidden).map(|id| boxed(id, r#"<Cell N="LayerMember" V="0"/>"#)).collect::<String>() + &boxed(4, "");
    VsdxBuilder::new().page(PageSpec::new(1, "Top").sheet(sheet).shapes(&shapes)).build()
}

/// The shapes of a hidden layer are in an SVG, not drawn: a person is told how many, and nothing else is changed by it.
#[test]
fn an_svg_that_holds_shapes_of_hidden_layers_says_so_on_standard_error() {
    let dir = TempDir::new("export-hidden");
    for (hidden, words) in [(1, "The file holds 1 shape of a hidden layer, not drawn."), (2, "The file holds 2 shapes of hidden layers, not drawn.")]
    {
        let drawing = dir.write(&format!("{hidden}.vsdx"), &layered(hidden));
        for command in ["export", "convert"] {
            let out = dir.path(&format!("{command}{hidden}.svg"));
            let run = cli(&[command, s(&drawing), "--out", s(&out), "--bundled-fonts"], None);
            assert!(run.status.success(), "{}", text(&run.stderr));
            assert!(text(&run.stderr).contains(words), "{command}: {}", text(&run.stderr));
            assert_eq!(json_lines(&run.stdout)[0]["hidden_shapes"], hidden, "{command}");
        }
        let run = cli(&["export", s(&drawing), "--out", s(&dir.path("p.png")), "--bundled-fonts"], None);
        assert!(run.status.success() && !text(&run.stderr).contains("hidden layer"), "{}", text(&run.stderr));
    }
    let drawing = dir.write("none.vsdx", &layered(0));
    let run = cli(&["export", s(&drawing), "--out", s(&dir.path("none.svg")), "--bundled-fonts"], None);
    assert!(run.status.success() && !text(&run.stderr).contains("hidden layer"), "{}", text(&run.stderr));
}

/// Page 1 of `doc` written by the renderer's own writers, in the type `kind`: what `export` wrote before it went through `file.export`.
pub(crate) fn drawn_by_the_writers(mut doc: Document, kind: &str) -> Vec<u8> {
    diacraft_engine::draw_stand_ins(&mut doc);
    let page = doc.page_numbered(1).unwrap();
    let (paper, text, title) = (Some(Rgba::WHITE), TextMode::AsText, Some(page.name.to_string()));
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_paper(paper);
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let made = match kind {
        "png" => export_png(&mut renderer, &doc, page.id, 96.0),
        "svg" => {
            let options = diacraft_svg::SvgOptions { paper, text, title, ..Default::default() };
            diacraft_svg::export_page(&mut renderer, &doc, page.id, &options)
        }
        _ => diacraft_pdf::export_page(&mut renderer, &doc, page.id, &diacraft_pdf::PdfOptions { paper, text, title, ..Default::default() }),
    };
    made.unwrap().bytes
}

/// A page with a box on it and a background page with another: three fixtures of the bytes.
fn framed() -> Vec<u8> {
    let sheet = r#"<Cell N="PageWidth" V="5"/><Cell N="PageHeight" V="4"/>"#;
    let cells = |x: u32| format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="2"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#);
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Top").attrs(r#" BackPage="2""#).sheet(sheet).shapes(&shape(1, &(cells(2) + TRIANGLE))))
        .page(PageSpec::new(2, "Frame").attrs(r#" Background="1""#).sheet(sheet).shapes(&shape(5, &(cells(4) + TRIANGLE))))
        .build()
}

#[test]
fn the_png_svg_and_pdf_of_todays_options_are_the_bytes_the_renderers_writers_give() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = TempDir::new("export-bytes");
    let flow = b"flowchart LR\n  A[Start] --> B{Decide}\n  B -->|yes| C[(Store)]\n  B -->|no| D([End])\n";
    let fixtures: [(&str, Vec<u8>); 3] = [("d.vsdx", drawing()), ("f.vsdx", framed()), ("flow.mmd", flow.to_vec())];
    for (name, bytes) in fixtures {
        let path = dir.write(name, &bytes);
        for kind in ["png", "svg", "pdf"] {
            let doc = if name == "flow.mmd" {
                diacraft_engine::mermaidfile::read_unattended(&bytes, name).unwrap().unwrap().0
            } else {
                diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap().0
            };
            let (_, written) = exported(&dir, &path, &format!("{name}.{kind}"), &[]);
            assert!(written == drawn_by_the_writers(doc, kind), "{name} {kind}: the bytes differ from the writers'");
        }
    }
}

/// The lines of `help` that label `label`: a row of the page.
fn rows(help: &str, label: &str) -> usize {
    help.lines().filter(|line| line.trim_start().strip_prefix(label).is_some_and(|rest| rest.starts_with(' ') || rest.is_empty())).count()
}

#[test]
fn the_help_and_the_manual_pages_name_each_option_once() {
    let help = cli(&["--help"], None);
    let help = text(&help.stdout);
    for label in OPTIONS {
        assert_eq!(rows(&help, label), 1, "{label} in the help");
    }
    for page in ["diacraft-cli-export", "diacraft-cli-convert"] {
        let man = cli(&["man", page], None);
        let man = text(&man.stdout);
        let listed = man.split(".SH OPTIONS").nth(1).unwrap_or_else(|| panic!("{page} has options"));
        for label in OPTIONS {
            let option = label.split(' ').next().unwrap_or_default();
            let bold = format!("\\fB{}\\fR", option.replace('-', "\\-"));
            assert_eq!(listed.lines().filter(|line| line.starts_with(&bold)).count(), 1, "{option} in {page}");
        }
    }
}

#[test]
fn the_completions_list_the_values_of_the_new_options() {
    let script = text(&cli(&["completions", "bash"], None).stdout);
    for (option, values) in [
        ("--colors", "bilevel 16 256 high true gray16 gray256 rgb ycc gray cmyk"),
        ("--compression", "none group3 packbits group4 lzw modified_huffman rle"),
        ("--reduction", "none adaptive diffusion halftone"),
        ("--part", "page content selection"),
        ("--rotate", "left right"),
        ("--flip", "horizontal vertical both"),
    ] {
        let listed = script.lines().skip_while(|line| line.trim() != format!("{option})")).nth(1).unwrap_or_default();
        assert!(listed.contains(values), "{option}: {listed}");
    }
}

/// The stream inflated.
fn inflated(bytes: &[u8]) -> Vec<u8> {
    let limits = diacraft_container::inflate::Limits { max_out: 1 << 26, ratio: None };
    diacraft_container::inflate::gzip(bytes, &limits, &mut diacraft_container::Work::default()).expect("a gzip stream")
}

/// `.emz`, `.wmz` and `.svgz` are written by `export` and `convert`, each the plain file in one gzip stream, with the plain file's choices.
#[test]
fn export_and_convert_write_the_compressed_types() {
    let dir = TempDir::new("cli-compressed");
    let path = dir.write("d.vsdx", &drawing());
    for (packed, plain) in [("emz", "emf"), ("wmz", "wmf"), ("svgz", "svg")] {
        let (_, plain_bytes) = exported(&dir, &path, &format!("p.{plain}"), &[]);
        let (line, bytes) = exported(&dir, &path, &format!("a.{packed}"), &[]);
        assert_eq!(line["format"], packed);
        assert_eq!(line["plain_bytes"].as_u64(), Some(plain_bytes.len() as u64), "{packed}");
        assert_eq!(inflated(&bytes), plain_bytes, "{packed}");
        let out = dir.path(&format!("c.{packed}"));
        let run = cli(&["convert", s(&path), "--out", s(&out), "--bundled-fonts"], None);
        assert!(run.status.success(), "{packed}: {}", text(&run.stderr));
        assert_eq!(inflated(&std::fs::read(&out).unwrap()), plain_bytes, "convert {packed}");
    }
}

/// The choices of the plain type are the compressed type's too, and no other: `--dpi` is refused with a metafile, `--transparent` with a `.wmz`, and a diagram in a picture has no
/// compressed form.
#[test]
fn the_compressed_types_refuse_what_the_plain_types_refuse() {
    let dir = TempDir::new("cli-compressed-refusals");
    let path = dir.write("d.vsdx", &drawing());
    for (name, extra) in
        [("a.emz", &["--dpi", "150"][..]), ("a.wmz", &["--transparent"][..]), ("a.emz", &["--text", "outlines"][..]), ("a.drawio.svgz", &[][..])]
    {
        let out = dir.path(name);
        let mut args = vec!["export", s(&path), "--out", s(&out), "--bundled-fonts"];
        args.extend_from_slice(extra);
        let run = cli(&args, None);
        assert_eq!(run.status.code(), Some(2), "{name} {extra:?}: {}", text(&run.stderr));
        assert!(!out.exists(), "{name}: nothing is written");
    }
    // The words of a name that no type ends in list them, for `export` and for `convert`.
    for command in ["export", "convert"] {
        let run = cli(&[command, s(&path), "--out", s(&dir.path("a.webp"))], None);
        let words = text(&run.stderr);
        for ending in [".emz", ".wmz", ".svgz"] {
            assert!(words.contains(ending), "{command}: {words}");
        }
    }
    let (_, see_through) = exported(&dir, &path, "see.svgz", &["--transparent", "--text", "outlines"]);
    let (_, plain) = exported(&dir, &path, "see.svg", &["--transparent", "--text", "outlines"]);
    assert_eq!(inflated(&see_through), plain);
}
