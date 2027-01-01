//! A tile that an `.odg` holds has no clear part: another program draws a clear part of a repeated picture black. The ground is the paper, white. The transparency of the whole fill is said beside
//! the picture by `draw:opacity`, which is that of the most opaque color the marks are painted in, and a fainter color is mixed over the ground.

use std::io::Cursor;

use diacraft_color::Rgba;
use diacraft_engine::stencil::{Units, ensure_master_in, find_master_in, stencils};
use diacraft_render::{TileColours, fill_tile_picture};
use diacraft_testkit::build::DocBuilder;
use diacraft_testkit::package::shape_with;

use super::odg_pattern_colours::{
    attribute, bitmap_styles, dots_in_white_and_black, fill_cells, images, odg, picture_pixels, saved_with, wearing, worn_frame,
};
use crate::run;
use crate::stencil::store::stencil_open::Dir;
use crate::support::odg_build::{part_of, without_ours};

/// The pixels of a PNG, straight RGBA.
fn pixels(png: &[u8]) -> Vec<[u8; 4]> {
    let mut reader = png::Decoder::new(Cursor::new(png)).read_info().expect("a PNG");
    let mut out = vec![0; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut out).expect("its pixels");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    out.as_chunks::<4>().0.iter().take((info.width * info.height) as usize).copied().collect()
}

/// The ids of the fill patterns that the stencils list.
fn fill_patterns() -> Vec<(&'static diacraft_engine::stencil::StencilSpec, String)> {
    let mut found = Vec::new();
    for stencil in stencils() {
        let listing = stencil.listing();
        let rows = listing.get("masters").and_then(|v| v.as_array()).into_iter().chain(listing.get("patterns").and_then(|v| v.as_array())).flatten();
        for row in rows.filter(|row| row.get("pattern").and_then(|v| v.as_str()) == Some("fill")) {
            found.push((stencil, row["id"].as_str().expect("an id").to_owned()));
        }
    }
    found
}

#[test]
fn no_pixel_of_the_tile_of_any_pattern_of_ours_is_clear() {
    let (red, blue) = (Rgba::rgb(255, 0, 0), Rgba::rgb(0, 0, 255));
    let faded = |c: Rgba, a: u8| Rgba { a, ..c };
    let colours = [
        ("no background", TileColours { first: red, second: faded(blue, 0) }),
        ("an opaque background", TileColours { first: red, second: blue }),
        ("a half clear background", TileColours { first: red, second: faded(blue, 128) }),
        ("a half clear fill", TileColours { first: faded(red, 128), second: faded(blue, 128) }),
    ];
    let patterns = fill_patterns();
    assert!(patterns.len() > 20, "{} fill patterns", patterns.len());
    for (stencil, id) in patterns {
        let spec = find_master_in(stencil, &id).unwrap_or_else(|| panic!("{id}: listed and not found"));
        let mut doc = DocBuilder::new().build();
        let made = ensure_master_in(&mut doc, spec, Units::Metric).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        let master = doc.master(made).unwrap_or_else(|| panic!("{id}: no master"));
        let name = master.unique_id.as_deref().or(master.name_u.as_deref()).unwrap_or("").to_owned();
        for (what, own) in colours {
            let picture = fill_tile_picture(&doc, &name, 200, own).unwrap_or_else(|| panic!("{id}: no tile picture"));
            let clear = pixels(&picture.png).into_iter().filter(|p| p[3] != 255).count();
            assert_eq!(clear, 0, "{id}, {what}: clear pixels");
        }
    }
}

/// What the styles of the picture fills of the drawing say of their opacity.
fn said(bytes: &[u8]) -> Vec<Option<String>> {
    bitmap_styles(&part_of(bytes, "content.xml")).iter().map(|props| attribute(props, "draw:opacity").map(str::to_owned)).collect()
}

/// Whether two colors are the same within a step of rounding in each channel.
fn near(found: [u8; 4], wanted: [u8; 4]) -> bool {
    found.iter().zip(wanted).all(|(&a, b)| a.abs_diff(b) <= 1)
}

/// The white fill of the circle stands for the first color and the black line for the second. Where the two differ, the fill says the opacity of the more opaque one, and the fainter one is mixed over
/// white; the data of the file gives each cell back as it was.
#[test]
fn a_fainter_color_is_mixed_over_white_beside_the_opacity_of_the_more_opaque_one() {
    let dir = Dir::new();
    let mut s = saved_with(&dir, dots_in_white_and_black(), &wearing(1, 0.5, ("#ff0000", "#0000ff"), (0.5, 0.0)));
    let bytes = odg(&dir);
    assert_eq!(said(&bytes), [None], "the second color is opaque, so the fill is");
    let name = images(&bytes).into_iter().next().expect("a tile");
    let tile = picture_pixels(&bytes, &name);
    assert!(tile.pixels.iter().all(|p| p[3] == 255), "no clear pixel");
    assert!(near(tile.middle(), [255, 127, 127, 255]), "red half over white: {:?}", tile.middle());
    assert!(near(tile.pixels[0], [255, 255, 255, 255]), "the ground is white: {:?}", tile.pixels[0]);
    let id = 1;
    assert_eq!(fill_cells(&s, id).0[1..], ["#ff0000", "0.5", "#0000ff", "0"]);
    run(&mut s, "file.open", serde_json::json!({ "path": dir.path("case.odg") }));
    assert_eq!(fill_cells(&s, id).0, ["254", "#ff0000", "0.5", "#0000ff", "0"]);
}

/// A fill that is half clear as a whole says it beside the solid picture: the colors of the picture are the pure ones.
#[test]
fn a_half_clear_fill_says_its_opacity_beside_a_solid_picture() {
    let dir = Dir::new();
    let mut s = saved_with(&dir, dots_in_white_and_black(), &wearing(1, 0.5, ("#ff0000", "#0000ff"), (0.5, 0.5)));
    let bytes = odg(&dir);
    assert_eq!(said(&bytes), [Some("50%".to_owned())]);
    let name = images(&bytes).into_iter().next().expect("a tile");
    let tile = picture_pixels(&bytes, &name);
    assert!(tile.pixels.iter().all(|p| p[3] == 255), "no clear pixel");
    assert!(near(tile.middle(), [255, 0, 0, 255]), "{:?}", tile.middle());
    run(&mut s, "file.open", serde_json::json!({ "path": dir.path("case.odg") }));
    assert_eq!(fill_cells(&s, 1).0, ["254", "#ff0000", "0.5", "#0000ff", "0.5"]);
    run(&mut s, "file.save", serde_json::json!({}));
    assert!(odg(&dir) == bytes, "a second save with no edit writes the same bytes");
    // Without DiaCraft's own data another program shows the fill half clear.
    let plain = without_ours(&bytes);
    assert!(part_of(&plain, "content.xml").contains("draw:opacity=\"50%\""));
}

/// The half clear fill of a group that has a figure of its own comes back as it was.
#[test]
fn a_half_clear_tile_on_the_figure_of_a_group_comes_back() {
    let dir = Dir::new();
    let frame = worn_frame(0.5, ("#ff0000", "#0000ff"), (0.5, 0.5));
    let member = shape_with(
        2,
        "",
        r#"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="0.2"/><Cell N="Height" V="0.2"/><Cell N="LocPinX" V="0.1"/><Cell N="LocPinY" V="0.1"/>"#,
    );
    let group = shape_with(1, r#" Type="Group""#, &format!("{frame}<Shapes>{member}</Shapes>"));
    let mut s = saved_with(&dir, dots_in_white_and_black(), &group);
    let cells = fill_cells(&s, 1).0;
    let bytes = odg(&dir);
    run(&mut s, "file.open", serde_json::json!({ "path": dir.path("case.odg") }));
    assert_eq!(fill_cells(&s, 1).0, cells, "the figure's cells");
    run(&mut s, "file.save", serde_json::json!({}));
    assert!(odg(&dir) == bytes, "a second save with no edit writes the same bytes");
}
