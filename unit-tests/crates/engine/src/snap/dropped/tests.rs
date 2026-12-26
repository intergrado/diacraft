use diacraft_testkit::fixtures::blank_document;
use serde_json::json;

use super::*;

/// The preview keeps what the new shape names, and its size and places are as they were before the words were kept.
#[test]
fn a_preview_keeps_the_categories_the_dropped_shape_names_and_its_size_and_places() {
    let doc = blank_document();
    let preview = |id: &str| drop_preview(&doc, 1, DropMaster::Stock(stencil::find_master(id).unwrap()), (4.0, 5.0)).unwrap();
    const MM: f64 = 1.0 / 25.4;
    let near = |a: f64, b: f64| (a - b).abs() < 1.0e-6;
    let (member, separator, class) = (preview("uml-class.member"), preview("uml-class.separator"), preview("uml-class.class"));
    assert_eq!(member.categories(), ["Member"]);
    assert_eq!(separator.categories(), ["Separator"]);
    assert!(class.categories().is_empty(), "{:?}", class.categories());
    assert!(preview("rectangle").categories().is_empty());
    assert!(near(member.width(), 48.0 * MM) && near(member.height(), 6.35 * MM), "{} {}", member.width(), member.height());
    assert!(member.points_at((4.0, 5.0)).is_empty());
    // The fixture page is a US one, so the Class is the US variant, in inches.
    assert!(near(class.width(), 2.5) && near(class.height(), 1.03125), "{} {}", class.width(), class.height());
    assert_eq!(class.points_at((4.0, 5.0)).len(), 4);
}

/// A line with a thickness is previewed as thick as the drop makes it. Catches a preview that takes the master's height where the drop scales it, as a wall's in a metric drawing.
#[test]
fn a_walls_preview_is_as_thick_as_the_wall_the_drop_makes() {
    let mut s = crate::Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    let spec = stencil::find_master("walls-shell-structure.wall").unwrap();
    let preview = drop_preview(s.document().unwrap(), 1, DropMaster::Stock(spec), (4.0, 5.0)).unwrap();
    let made = s.execute("shape.drop", &json!({"master": "walls-shell-structure.wall", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let (width, height) = (made["width"].as_f64().unwrap(), made["height"].as_f64().unwrap());
    let off = (preview.width() - width).abs().max((preview.height() - height).abs());
    assert!(off < 1.0e-6, "{} by {} previewed, {width} by {height} made", preview.width(), preview.height());
}

/// What a window draws for a master it cannot drop on a copy follows the page's type as the drop does: the size in drawing units on a page of type 0, the size on paper beyond the range.
#[test]
fn the_size_of_a_master_on_paper_follows_the_type_of_the_page() {
    let mut s = crate::Session::with_test_document(blank_document()).unwrap();
    let size = |s: &crate::Session| size_on_paper(s.document().unwrap(), 1, (1.5, 1.0));
    assert_eq!(size(&s), (1.5, 1.0));
    s.execute("page.scale", &json!({"preset": "arch_1_4"})).unwrap();
    let (width, height) = size(&s);
    assert!((width - 1.5).abs() < 1.0e-9 && (height - 1.0).abs() < 1.0e-9, "{width} by {height}");
    s.execute("sheet.set_cell", &json!({"page": 1, "cell": "DrawingScaleType", "formula": "0"})).unwrap();
    let (width, height) = size(&s);
    assert!((width - 1.5 / 48.0).abs() < 1.0e-9 && (height - 1.0 / 48.0).abs() < 1.0e-9, "{width} by {height}");
}
