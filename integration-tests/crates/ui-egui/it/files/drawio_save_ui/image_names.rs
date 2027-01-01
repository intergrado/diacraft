//! The names that the browser's name card gives to pictures, with the drawing inside and without.

use super::*;

/// The browser's cards list the image types after `.drawio`, and an export of one is delivered with every page inside.
#[test]
fn the_name_cards_offer_the_image_types_and_an_export_delivers_one() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    two_pages(&mut w);
    export(&mut w);
    let order: Vec<f32> = ["png", "svg", "pdf", "drawio", "drawio.svg", "drawio.png"]
        .iter()
        .map(|e| w.state().element(&format!("name_card.kind.{e}")).unwrap_or_else(|| panic!("{e}")).rect.top())
        .collect();
    assert!(order.windows(2).all(|p| p[0] < p[1]), "{order:?}");
    assert_eq!(w.query_all_by_label_contains(SVG_LABEL).count(), 1);
    assert_eq!(w.query_all_by_label_contains(PNG_LABEL).count(), 1);
    press(&mut w, "name_card.kind.drawio.svg");
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(delivered(&page), ["Drawing1.drawio.svg"]);
    let bytes = page.delivered.lock().unwrap()[0].1.clone();
    let (opened, result) = open_delivered(&bytes);
    assert_eq!(result["file"]["form"], "svg");
    assert_eq!(opened.document().unwrap().pages.iter().map(|p| p.shapes.len()).collect::<Vec<_>>(), [1, 1], "every page");
    assert!(note(&w).first().is_some_and(|s| s.contains("Drawing1.drawio.svg")), "{:?}", note(&w));
}

/// In the browser: an image opened is offered under its own name, and the card asks before it saves under it; picking another type keeps the stem.
#[test]
fn the_name_card_of_an_opened_image_keeps_its_stem_and_asks_about_its_name() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    let dir = TempDir::new("drawio-image-page");
    memfs::use_on_this_thread(false);
    let source = image_of_a_diagram(&dir, "flow.drawio.png");
    let bytes = std::fs::read(source).unwrap();
    memfs::use_on_this_thread(true);
    open_in_page(&mut w, &page, "flow.drawio.png", bytes);
    key(&mut w, Key::S, ctrl());
    assert!(w.state().name_card_open());
    press(&mut w, "name_card.kind.drawio");
    press(&mut w, "name_card.kind.drawio.svg");
    press(&mut w, "name_card.kind.diacraft");
    press(&mut w, "name_card.kind.drawio.png");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(w.state().replace_prompt_open(), "the name is the file's that was opened: no part of it was lost or doubled");
    press(&mut w, "replace.replace");
    w.rest();
    assert_eq!(delivered(&page), ["flow.drawio.png"]);
    let (_, result) = open_delivered(&page.delivered.lock().unwrap()[0].1.clone());
    assert_eq!(result["file"]["form"], "png");
}

/// The type of a name with spaces at its ends is read as if they were not there, as the file is called without them.
#[test]
fn an_export_name_with_spaces_at_its_ends_keeps_its_type() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    two_pages(&mut w);
    export(&mut w);
    type_name(&mut w, "  plan.drawio.svg  ");
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(delivered(&page), ["plan.drawio.svg"]);
    let bytes = page.delivered.lock().unwrap()[0].1.clone();
    let (opened, result) = open_delivered(&bytes);
    assert_eq!(result["file"]["form"], "svg");
    assert_eq!(opened.document().unwrap().pages.len(), 2, "every page");
}

/// A long name is cut before its type, and both parts of the type stay: the picture holds the drawing.
#[test]
fn a_long_export_name_keeps_the_drawing_inside_the_picture() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    two_pages(&mut w);
    export(&mut w);
    type_name(&mut w, &format!("{}.drawio.svg", "é".repeat(100)));
    press(&mut w, "name_card.save");
    w.rest();
    let bytes = page.delivered.lock().unwrap()[0].1.clone();
    let (opened, result) = open_delivered(&bytes);
    assert_eq!(result["file"]["form"], "svg");
    assert_eq!(opened.document().unwrap().pages.len(), 2);
}

/// A cut that falls behind `drawio` or `excalidraw` in the middle of a name does not make it a picture that holds the drawing.
#[test]
fn a_plain_image_name_is_still_plain_after_shortening() {
    for (prefix, stem, extension) in [(74, "drawio", "svg"), (74, "DrawIO", "PNG"), (72, "excalidraw", "png"), (72, "Excalidraw", "SVG")] {
        let name = format!("{}a.{stem}-final.{extension}", "é".repeat(prefix));
        let path = place(&name);
        assert_eq!(path.extension().unwrap(), extension);
        assert!(diacraft_engine::file::DrawioImage::of_path(&path).is_none(), "{path:?}");
        assert!(diacraft_engine::file::ExcalidrawExport::of_path(&path).is_none(), "{path:?}");
    }
}

/// The same in the window: the file of a page asked for as a plain picture holds that page alone, and not the drawing's other pages.
#[test]
fn shortening_a_plain_svg_name_does_not_embed_a_drawing() {
    let _memory = Memory::on();
    let page = Arc::new(Page::default());
    let mut w = page_window(&page);
    two_pages(&mut w);
    export(&mut w);
    type_name(&mut w, &format!("{}a.drawio-final.svg", "é".repeat(74)));
    press(&mut w, "name_card.save");
    w.rest();
    let bytes = page.delivered.lock().unwrap()[0].1.clone();
    let (opened, result) = open_delivered(&bytes);
    assert_eq!(opened.document().unwrap().pages.len(), 1);
    assert_eq!(result["file"]["variant"], "svg");
}
