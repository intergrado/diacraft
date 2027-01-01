//! A stencil's sheet (`stencil::contact_sheet`): one tile for each master the Shapes window shows, inside the picture, each with its ink and its name.

use std::path::PathBuf;

use diacraft_engine::Session;
use diacraft_engine::stencil::contact_sheet::{MADE_AT, MAX_MASTERS, Sheet, SheetOptions, Tile, draw, fitted_view, ink_in, probe_ppi, size_for};
use diacraft_render::{Renderer, View, page_paper_size};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, cell, shape, typical_shape};
use serde_json::{Value, json};

const STENCIL_TYPE: &str = "application/vnd.ms-visio.stencil.main+xml";

/// A stencil file of this test's own, removed when it is dropped.
struct StencilFile(PathBuf);

impl StencilFile {
    fn with(name: &str, masters: Vec<MasterSpec>) -> StencilFile {
        let path = std::env::temp_dir().join(format!("contact-sheet-{}-{name}.vssx", std::process::id()));
        let builder = masters.into_iter().fold(VsdxBuilder::new().document_type(STENCIL_TYPE), VsdxBuilder::master);
        std::fs::write(&path, builder.build()).unwrap();
        StencilFile(path)
    }

    /// Opens the file in `session` and gives the id of the stencil.
    fn open(&self, session: &mut Session) -> String {
        let opened = session.execute("stencil.open", &json!({ "path": self.0.to_str().unwrap() })).unwrap();
        opened["id"].as_str().unwrap().to_owned()
    }
}

impl Drop for StencilFile {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).ok();
    }
}

fn session() -> Session {
    let mut session = Session::new();
    session.pin_clock(Some(MADE_AT));
    session
}

fn sheet_of(session: &mut Session, stencil: &str, options: &SheetOptions) -> Sheet {
    draw(session, stencil, &mut Renderer::new(), options).unwrap_or_else(|problem| panic!("{stencil}: {}", problem.message))
}

fn built_in(stencil: &str, options: &SheetOptions) -> Sheet {
    sheet_of(&mut session(), stencil, options)
}

/// The options with no paper, so that a pixel that is drawn on is ink.
fn clear() -> SheetOptions {
    SheetOptions { paper: None, ..SheetOptions::default() }
}

/// The masters the Shapes window shows of `stencil`, as `(id, name)`.
fn shown(stencil: &str) -> Vec<(String, String)> {
    let mut session = Session::new();
    session.execute("stencil.open", &json!({ "id": stencil })).unwrap();
    let listing = session.execute("stencil.list", &json!({})).unwrap();
    let entry = listing["stencils"].as_array().unwrap().iter().find(|entry| entry["id"] == json!(stencil)).unwrap().clone();
    let word = |master: &Value, key: &str| master[key].as_str().unwrap().to_owned();
    let masters = entry["masters"].as_array().unwrap();
    masters.iter().filter(|m| m["hidden"] != json!(true)).map(|m| (word(m, "id"), word(m, "name"))).collect()
}

/// The rows and columns of the drawn pixels of a box of the sheet, as `(row, column)`.
fn inked(sheet: &Sheet, x: u32, y: u32, width: u32, height: u32) -> Vec<(u32, u32)> {
    let drawn = |&(row, column): &(u32, u32)| {
        let at = (row as usize * sheet.picture.width as usize + column as usize) * 4 + 3;
        sheet.picture.rgba_premul[at] > 8
    };
    (y..y + height).flat_map(|row| (x..x + width).map(move |column| (row, column))).filter(drawn).collect()
}

fn in_tile(sheet: &Sheet, tile: &Tile) -> Vec<(u32, u32)> {
    inked(sheet, tile.x, tile.y, tile.width, tile.height)
}

/// How many pixels of the tile differ from those of `alone`, a picture of the tile's own size.
fn differing_pixels(sheet: &Sheet, tile: &Tile, alone: &[u8]) -> usize {
    let row = tile.width as usize * 4;
    let tile_row = |y: u32| &sheet.picture.rgba_premul[((tile.y + y) * sheet.picture.width + tile.x) as usize * 4..][..row];
    let pairs = (0..tile.height).flat_map(|y| tile_row(y).as_chunks::<4>().0.iter().zip(alone[y as usize * row..][..row].as_chunks::<4>().0));
    pairs.filter(|(a, b)| a != b).count()
}

fn overlap(a: &Tile, b: &Tile) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

#[test]
fn basic_shapes_give_a_tile_for_each_shown_master_in_order_inside_the_picture_each_with_ink() {
    let sheet = built_in("basic", &clear());
    let masters = shown("basic");
    let tiles: Vec<(String, String)> = sheet.tiles.iter().map(|tile| (tile.master.clone(), tile.name.clone())).collect();
    assert_eq!(tiles, masters);
    assert!(sheet.skipped.is_empty(), "{:?}", sheet.skipped);
    for (n, tile) in sheet.tiles.iter().enumerate() {
        assert!(tile.x + tile.width <= sheet.picture.width && tile.y + tile.height <= sheet.picture.height, "{} is inside", tile.name);
        assert!(!in_tile(&sheet, tile).is_empty(), "{} has ink", tile.name);
        for other in &sheet.tiles[n + 1..] {
            assert!(!overlap(tile, other), "{} and {}", tile.name, other.name);
        }
    }
}

#[test]
fn two_runs_of_a_sheet_give_the_same_bytes() {
    let options = SheetOptions { columns: 4, tile: 64, ..SheetOptions::default() };
    let (first, second) = (built_in("basic", &options), built_in("basic", &options));
    assert!(first.picture == second.picture, "the pictures differ");
    assert_eq!(first.tiles, second.tiles);
}

#[test]
fn the_picture_is_the_size_that_size_for_says() {
    for options in [SheetOptions::default(), SheetOptions { columns: 5, tile: 40, names: false, scale: 2.0, ..SheetOptions::default() }] {
        let sheet = built_in("basic", &options);
        assert_eq!((sheet.picture.width, sheet.picture.height), size_for(sheet.tiles.len(), &options));
        assert_eq!(sheet.picture.rgba_premul.len(), sheet.picture.width as usize * sheet.picture.height as usize * 4);
    }
}

#[test]
fn a_hidden_master_is_left_out() {
    let master = |id, name| MasterSpec::new(id, name).shapes(&typical_shape(1));
    let file = StencilFile::with("hidden", vec![master(1, "Shown"), master(2, "Secret").attrs(r#" Hidden="1""#), master(3, "Also shown")]);
    let mut session = session();
    let id = file.open(&mut session);
    let sheet = sheet_of(&mut session, &id, &clear());
    let names: Vec<&str> = sheet.tiles.iter().map(|tile| tile.name.as_str()).collect();
    assert_eq!(names, ["Shown", "Also shown"]);
}

#[test]
fn a_master_that_draws_nothing_leaves_an_empty_frame_with_its_name_and_is_told() {
    let nothing = MasterSpec::new(2, "Nothing").shapes(&shape(1, &cell("Width", "1")));
    let file = StencilFile::with("nothing", vec![MasterSpec::new(1, "Box").shapes(&typical_shape(1)), nothing]);
    let mut session = session();
    let id = file.open(&mut session);
    let sheet = sheet_of(&mut session, &id, &clear());
    let skipped: Vec<(&str, &str)> = sheet.skipped.iter().map(|s| (s.name.as_str(), s.why.as_str())).collect();
    assert_eq!(skipped, [("Nothing", "it draws nothing")]);
    let empty = &sheet.tiles[1];
    let frame = in_tile(&sheet, empty);
    let (left, right) = (frame.iter().map(|p| p.1).min().unwrap(), frame.iter().map(|p| p.1).max().unwrap());
    assert!(left > empty.x && right < empty.x + empty.width - 1 && right - left > empty.width / 2, "a frame inside the tile: {left} to {right}");
    let middle = inked(&sheet, empty.x + empty.width / 4, empty.y + empty.height / 4, empty.width / 2, empty.height / 2);
    assert!(middle.is_empty(), "the frame is empty");
    assert!(!inked(&sheet, empty.x, empty.y + empty.height, empty.width, sheet.picture.height - empty.height).is_empty(), "with its name");
}

#[test]
fn each_name_stands_under_its_tile_and_a_long_one_takes_two_lines() {
    let long = "A master whose name goes on and on past what two lines of a tile can hold, however it is broken";
    let master = |id, name| MasterSpec::new(id, name).shapes(&typical_shape(1));
    let file = StencilFile::with("names", vec![master(1, "Box"), master(2, long)]);
    let mut session = session();
    let id = file.open(&mut session);
    let sheet = sheet_of(&mut session, &id, &clear());
    // The default tile has 33 pixels under it: two lines of 9 pt and a gap.
    assert_eq!(sheet.picture.height, 96 + 33);
    let under = |tile: &Tile, from: u32, to: u32| inked(&sheet, tile.x, tile.y + tile.height + from, tile.width, to - from);
    let (short, long) = (&sheet.tiles[0], &sheet.tiles[1]);
    assert!(!under(short, 0, 14).is_empty() && !under(long, 0, 14).is_empty(), "the first lines");
    assert!(under(short, 17, 33).is_empty(), "a short name takes one line");
    assert!(!under(long, 17, 28).is_empty(), "a long name takes a second");
    assert!(under(long, 30, 33).is_empty(), "and no third");
}

#[test]
fn without_names_the_cells_are_square() {
    let options = SheetOptions { names: false, ..clear() };
    let sheet = built_in("basic", &options);
    assert_eq!(sheet.picture.height, 96 * sheet.tiles.len().div_ceil(8) as u32);
    let named = built_in("basic", &clear());
    assert!(named.picture.height > sheet.picture.height);
}

#[test]
fn a_list_master_draws_the_items_its_drop_makes() {
    let mut drawn = session();
    drawn.execute("file.new", &json!({ "units": "us" })).unwrap();
    let page = drawn.document().unwrap().first_foreground_page().unwrap().id;
    let (width, height) = page_paper_size(drawn.document().unwrap(), page).unwrap();
    let params = json!({ "master": "uml-class.class", "stencil": "uml-class", "page": page, "x": width / 2.0, "y": height / 2.0 });
    drawn.execute("shape.drop", &params).unwrap();
    let doc = drawn.document().unwrap();
    assert_eq!(doc.page(page).unwrap().shapes.len(), 4, "the class and the three items its drop makes");
    // The drop drawn alone, its ink found as the sheet finds it and fitted into a tile of 256 pixels.
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    let ppi = probe_ppi(width, height);
    let first = renderer.render(doc, page, &View::fit_page(doc, page, ppi).unwrap());
    let ink = ink_in(&first.rgba_premul, first.width, ppi, (0.0, height)).unwrap().paper;
    let alone = renderer.render(doc, page, &fitted_view(ink, (256, 256), 256 / 24, 4.0 * 96.0));

    let sheet = built_in("uml-class", &SheetOptions { tile: 256, names: false, ..clear() });
    let tile = sheet.tiles.iter().find(|tile| tile.master == "uml-class.class").expect("the sheet has a tile for the class");
    let differing = differing_pixels(&sheet, tile, &alone.rgba_premul);
    // A line of an item's text is several hundred pixels at this size.
    assert!(differing < 128, "the tile is the drawing of the class with its items: {differing} pixels differ");
}

#[test]
fn a_sheet_past_the_sides_of_a_picture_is_refused_with_the_numbers_before_anything_is_drawn() {
    let mut session = session();
    let options = SheetOptions { columns: 1, tile: 512, scale: 4.0, ..SheetOptions::default() };
    let problem = draw(&mut session, "basic", &mut Renderer::new(), &options).unwrap_err();
    assert!(problem.message.contains("2048 by ") && problem.message.ends_with("a picture is at most 16384 pixels a side"), "{}", problem.message);
    assert!(session.document().is_none(), "no drawing was made");
}

#[test]
fn a_stencil_of_more_than_the_most_masters_is_refused_before_anything_is_drawn() {
    let count = u32::try_from(MAX_MASTERS).unwrap() + 1;
    let masters = (1..=count).map(|n| MasterSpec::new(n, &format!("M{n}")).shapes(&shape(1, &cell("Width", "1")))).collect();
    let file = StencilFile::with("many", masters);
    let mut session = session();
    let id = file.open(&mut session);
    let problem = draw(&mut session, &id, &mut Renderer::new(), &SheetOptions::default()).unwrap_err();
    assert_eq!(problem.message, "the stencil has 2001 shapes: a sheet takes at most 2000");
    assert!(session.document().is_none(), "no drawing was made");
}

#[test]
fn a_sheet_with_no_columns_is_refused() {
    let options = SheetOptions { columns: 0, ..SheetOptions::default() };
    assert!(draw(&mut session(), "basic", &mut Renderer::new(), &options).is_err());
}

/// The rows that hold ink in the part of the tile that is `eighth` of the width of its ink from its left edge: a level line is a few rows high there, one that steps is as high as its step.
fn rows_at_the_left(sheet: &Sheet, tile: &Tile) -> u32 {
    let ink = in_tile(sheet, tile);
    let (left, right) = (ink.iter().map(|p| p.1).min().unwrap(), ink.iter().map(|p| p.1).max().unwrap());
    let near: Vec<u32> = ink.iter().filter(|p| p.1 <= left + (right - left) / 8).map(|p| p.0).collect();
    near.iter().max().unwrap() - near.iter().min().unwrap() + 1
}

#[test]
fn a_level_line_master_is_drawn_as_it_is_and_not_as_a_drop_routes_it() {
    // The drop routes a long level line with a step in it; the sheet shows the master.
    let options = SheetOptions { tile: 200, ..clear() };
    let sheet = built_in("tqm", &options);
    let tile = sheet.tiles.iter().find(|tile| tile.master == "tqm.no-result").unwrap();
    let rows = rows_at_the_left(&sheet, tile);
    assert!(rows <= 8, "a level line near its begin is {rows} rows high");
}
