//! What `file.export` is asked about a raster picture: the options of each
//! type, what is refused, and what a PNG with none of them still is.

use diacraft_render::Renderer;
use diacraft_render::export::export_png;
use serde_json::{Value, json};

use super::picture_types::{R25, Raster, refuses, written};
use crate::draw::shapes::edit::doc;
use crate::draw::shapes::edit_foreign::Dir;

/// The picture's parameters: R chosen at a display of 120 pixels to the inch, with these options.
fn chosen(drawing: &R25, options: Value) -> Value {
    let mut params = drawing.selected();
    params["options"] = options;
    params
}

/// The colour and opacity of the top left pixel of a PNG or a GIF.
fn corner(name: &str, bytes: &[u8]) -> [u8; 4] {
    if name.ends_with(".gif") {
        let mut options = ::gif::DecodeOptions::new();
        options.set_color_output(::gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(bytes).expect("a GIF");
        let frame = decoder.read_next_frame().expect("a frame").expect("a frame");
        return [frame.buffer[0], frame.buffer[1], frame.buffer[2], frame.buffer[3]];
    }
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("a PNG");
    let mut data = vec![0; reader.output_buffer_size().expect("a size")];
    let frame = reader.next_frame(&mut data).expect("a frame");
    let alpha = if frame.color_type.samples() == 4 { data[3] } else { 255 };
    [data[0], data[1], data[2], alpha]
}

#[test]
fn a_png_with_none_of_the_new_parameters_has_the_bytes_it_had() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for (name, extra, dpi) in [("a.png", json!({}), 96.0), ("b.png", json!({"dpi": 150}), 150.0), ("c.png", json!({"scope": "page"}), 96.0)] {
        let (_, bytes) = written(&mut drawing.s, &dir, name, extra);
        let today = export_png(&mut Renderer::new(), doc(&drawing.s), 1, dpi).expect("draws").bytes;
        assert_eq!(bytes, today, "{name}");
    }
}

#[test]
fn quality_100_in_baseline_is_a_baseline_jpg_and_101_is_refused() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let params = chosen(&drawing, json!({"quality": 100, "operation": "baseline"}));
    let (_, bytes) = written(&mut drawing.s, &dir, "a.jpg", params);
    let marker = |m: u8| bytes.windows(2).any(|w| w == [0xFF, m]);
    assert!(marker(0xC0) && !marker(0xC2), "a baseline frame");
    let params = chosen(&drawing, json!({"quality": 101}));
    refuses(&mut drawing.s, &dir, "b.jpg", params, "quality");
}

#[test]
fn a_custom_resolution_of_32_or_400_is_taken_and_31_or_401_refused() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for (name, ppi) in [("a.png", 32), ("b.png", 400)] {
        let params = chosen(&drawing, json!({"resolution": {"x": ppi, "y": ppi}}));
        let (answer, _) = written(&mut drawing.s, &dir, name, params);
        assert_eq!(answer["ppi"]["x"], f64::from(ppi), "{name}");
    }
    for ppi in [31, 401] {
        let params = chosen(&drawing, json!({"resolution": {"x": ppi, "y": ppi}}));
        refuses(&mut drawing.s, &dir, "c.png", params, "32");
    }
}

#[test]
fn a_dpi_has_no_upper_bound_of_400_and_cannot_be_given_with_a_resolution() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let mut params = drawing.selected();
    params["dpi"] = json!(600);
    let (answer, _) = written(&mut drawing.s, &dir, "a.png", params.clone());
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(1206), Some(606)), "{answer}");
    params["dpi"] = json!(2401);
    refuses(&mut drawing.s, &dir, "b.png", params.clone(), "dpi");
    params["dpi"] = json!(300);
    params["options"] = json!({"resolution": "screen"});
    refuses(&mut drawing.s, &dir, "b.png", params, "resolution");
}

#[test]
fn options_a_type_does_not_have_are_refused_before_anything_is_written() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for (name, options, word) in [
        ("a.jpg", json!({"interlace": true}), "interlace"),
        ("a.png", json!({"quality": 80}), "quality"),
        ("a.bmp", json!({"interlace": false}), "interlace"),
        ("a.tif", json!({"compression": "group4", "color_format": "true24"}), "Group 4"),
        ("a.png", json!({"surprise": 1}), "surprise"),
        ("a.tif", json!({"transparent_color": "#ffffff"}), "transparent_color"),
        ("a.png", json!({"compression": "lzw"}), "compression"),
        ("a.gif", json!({"background": "red"}), "background"),
        ("a.gif", json!({"rotation": "half"}), "rotation"),
        ("a.gif", json!({"size": {"width": 4, "height": 2}}), "unit"),
        ("a.emf", json!({}), "options"),
        ("a.svg", json!({}), "options"),
    ] {
        let params = chosen(&drawing, options);
        refuses(&mut drawing.s, &dir, name, params, word);
    }
}

#[test]
fn an_emf_takes_no_dpi_a_picture_no_text_and_only_png_svg_pdf_and_gif_can_be_transparent() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    refuses(&mut drawing.s, &dir, "a.emf", json!({"dpi": 96}), "dpi");
    refuses(&mut drawing.s, &dir, "a.jpg", json!({"text": "as_text"}), "text");
    refuses(&mut drawing.s, &dir, "a.emf", json!({"text": "as_text"}), "text");
    for name in ["a.jpg", "a.tif", "a.bmp", "a.emf"] {
        refuses(&mut drawing.s, &dir, name, json!({"transparent": true}), "transparent");
    }
    let params = json!({"transparent": true, "options": {"transparent_color": "#ff0000"}});
    refuses(&mut drawing.s, &dir, "a.png", params, "transparent");
    refuses(&mut drawing.s, &dir, "a.drawio", json!({"options": {}}), "options");
}

#[test]
fn a_transparent_picture_is_see_through_where_nothing_is_drawn() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    for (name, params) in [
        ("a.png", json!({"scope": "content", "transparent": true})),
        ("a.gif", json!({"scope": "content", "transparent": true})),
        ("b.png", json!({"scope": "content", "transparent": true, "options": {}})),
        ("b.gif", json!({"scope": "content", "options": {"transparent_color": "#ffffff"}})),
    ] {
        let (_, bytes) = written(&mut drawing.s, &dir, name, params);
        assert_eq!(corner(name, &bytes)[3], 0, "{name}");
    }
    let (_, bytes) = written(&mut drawing.s, &dir, "c.png", json!({"scope": "content"}));
    assert_eq!(corner("c.png", &bytes), [255, 255, 255, 255], "without it the paper is white");
}

#[test]
fn the_background_rotation_flip_and_compression_asked_are_the_files() {
    let dir = Dir::new();
    let mut drawing = R25::new();
    let params = chosen(&drawing, json!({"rotation": "left"}));
    let (answer, bytes) = written(&mut drawing.s, &dir, "a.png", params);
    assert_eq!((answer["width"].as_u64(), answer["height"].as_u64()), (Some(121), Some(241)), "{answer}");
    assert_eq!(Raster::of("a.png", &bytes).width, 121);
    let (_, bytes) = written(&mut drawing.s, &dir, "b.bmp", json!({"scope": "content", "options": {"background": "#00ff00"}}));
    assert_eq!(Raster::of("b.bmp", &bytes).pixel(0, 0), [0, 255, 0]);
    let (_, plain) = written(&mut drawing.s, &dir, "c.png", json!({"scope": "content"}));
    let (_, mirrored) = written(&mut drawing.s, &dir, "d.png", json!({"scope": "content", "options": {"flip_horizontal": true}}));
    let (plain, mirrored) = (Raster::of("c.png", &plain), Raster::of("d.png", &mirrored));
    assert_eq!(plain.pixel(0, plain.height - 30), mirrored.pixel(mirrored.width - 1, mirrored.height - 30), "mirrored left to right");
    let params = chosen(&drawing, json!({"compression": "group4"}));
    let (_, bytes) = written(&mut drawing.s, &dir, "a.tif", params);
    let mut decoder = ::tiff::decoder::Decoder::new(std::io::Cursor::new(bytes.as_slice())).expect("a TIFF");
    assert_eq!(decoder.get_tag_u32(::tiff::tags::Tag::Compression).expect("a compression"), 4);
}
