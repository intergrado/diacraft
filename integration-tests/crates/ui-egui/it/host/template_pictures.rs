//! The pictures of the templates in a browser: the web module carries none, so the window asks its host for the file of them the first time the File view draws their
//! tiles, shows the frame's diagram until it is here and when it cannot be had, and shows the pictures when it comes, with no click. The host of these tests answers
//! when the test says (`assets.rs`).

use std::sync::Arc;

use diacraft_ui_egui::{Asset, Bytes, Fetch, template_previews};

use super::assets::{Fake, no_splash_window};
use crate::support::{Rest, Window, press};

/// A window with `host`, on the File view's New page, reached as a person reaches it.
fn new_page(host: &Arc<Fake>) -> Window {
    let mut w = no_splash_window(host);
    press(&mut w, "tab.File");
    w.rest();
    assert_eq!(host.wanted(Asset::TemplatePreviews), 0, "the Home page has no template tile, so nothing is asked for");
    press(&mut w, "backstage.New");
    w.rest();
    w
}

/// The names of the textures made of pictures of templates: one is made only when a picture is painted.
fn pictures(w: &Window) -> Vec<String> {
    let textures = w.ctx.tex_manager();
    let textures = textures.read();
    textures.allocated().map(|(_, meta)| meta.name.clone()).filter(|name| name.starts_with("template-picture-")).collect()
}

fn ready(bytes: Vec<u8>) -> Fetch {
    Fetch::Ready(Bytes::Shared(Arc::from(bytes)))
}

fn assert_tiles_and_nothing_broke(w: &Window) {
    assert!(w.state().element("backstage.tile.template.basic_flowchart").is_some(), "the tile is there to be pressed");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_new_page_asks_for_the_pictures_and_they_appear_without_a_click_when_they_come() {
    let host = Arc::new(Fake::default());
    let mut w = new_page(&host);
    assert!(host.wanted(Asset::TemplatePreviews) >= 1, "the New page asked for the pictures");
    assert_eq!(pictures(&w), Vec::<String>::new(), "no picture while they are on their way");
    assert_tiles_and_nothing_broke(&w);
    host.answer(Asset::TemplatePreviews, ready(template_previews::seams::file()));
    w.step();
    w.step();
    let shown = pictures(&w);
    assert!(shown.iter().any(|name| name.starts_with("template-picture-basic_flowchart-")), "the pictures appear: {shown:?}");
    assert_tiles_and_nothing_broke(&w);
}

#[test]
fn pictures_that_cannot_be_had_leave_the_frames_diagrams_and_say_nothing() {
    let host = Arc::new(Fake::default());
    host.answer(Asset::TemplatePreviews, Fetch::Failed("the server answered 404 for the illustration".to_owned()));
    let w = new_page(&host);
    assert_eq!(pictures(&w), Vec::<String>::new());
    assert!(w.state().notice().is_none(), "a picture is no reason for a notice");
    assert_tiles_and_nothing_broke(&w);
}

#[test]
fn a_file_with_wrong_offsets_shows_no_picture_where_the_offset_is_wrong_and_the_others_where_it_is_right() {
    let host = Arc::new(Fake::default());
    host.answer(Asset::TemplatePreviews, ready(b"diacraft-previews 1\nbasic_flowchart\t100000\t10\n\n".to_vec()));
    let w = new_page(&host);
    assert_eq!(pictures(&w), Vec::<String>::new(), "an offset past the end");
    assert_tiles_and_nothing_broke(&w);

    let png = template_previews::png("basic_flowchart").unwrap();
    let header = format!("diacraft-previews 1\nbasic_flowchart\t0\t{}\numl_class\t5\t100000\n\n", png.len());
    let host = Arc::new(Fake::default());
    host.answer(Asset::TemplatePreviews, ready([header.as_bytes(), png].concat()));
    let w = new_page(&host);
    let shown = pictures(&w);
    assert!(!shown.is_empty() && shown.iter().all(|name| name.starts_with("template-picture-basic_flowchart-")), "only the right one: {shown:?}");
    assert_tiles_and_nothing_broke(&w);
}
