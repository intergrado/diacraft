//! The rows of a line jump ride in DiaCraft's data beside the path that a save keeps (`docs/commands/file.md`): a path has no place for a jump, so a drawing
//! opened again had none. The rows are stamped with the path, which stays the file's own with its skew, and go when another program writes another one.

use diacraft_doc::Document;
use diacraft_odg::{Limits, SaveNote, Written, read};

use crate::ext::carry::repack;
use crate::write::plan::write_core::{num_of, open, open_bytes, part};
use crate::write::splice::routes::write_untouched_routes::{
    K2, K2_FILE, corners_of, engine_route, is_the_files, k2_model, k2_of, k2_on_a_page, route_at, same_corners, save, save_again, w1_drawing,
};

/// The jumps of K2 in `doc`: the place of each in the frame of the connector, along it, in inches.
fn jumps(doc: &Document) -> Vec<f64> {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == K2).unwrap();
    let route = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    let arcs = route.rows.iter().filter(|row| row.row_type.as_deref() == Some("ArcTo"));
    arcs.map(|row| row.cells.get("X").and_then(|cell| cell.value.as_ref()?.number()).unwrap()).collect()
}

/// The drawing that `saved` holds, with no word that rows were left out.
#[track_caller]
fn read_back(saved: &Written) -> Document {
    let (doc, report) = read(&saved.bytes, &Limits::default()).unwrap();
    assert_eq!(report.warned("diacraft_stale"), 0, "{:?}", report.warnings);
    doc
}

fn near(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4)
}

/// The route of the file with its jump at `y` centimetres down the page.
fn jumping_at(y: f64) -> Vec<(&'static str, (f64, f64))> {
    let place = |(kind, at): (&'static str, (f64, f64))| match kind {
        "ArcTo" => (kind, (at.0, y - 0.3)),
        "LineTo" if at.1 == 8.2 => (kind, (at.0, y)),
        _ => (kind, at),
    };
    engine_route(true).into_iter().map(place).collect()
}

/// The jump is there again, at its place, beside the file's own path, and a save of the drawing as it is writes nothing.
#[test]
fn a_jump_is_read_again_beside_the_path_that_the_save_kept() {
    let o = open(&w1_drawing(K2_FILE));
    for y in [8.2, 6.0] {
        let model = k2_model(&o.doc, &jumping_at(y));
        let saved = save(&model, &o);
        assert_eq!(saved.notes, vec![SaveNote::RouteNotWritten { page: 0, shape: K2 }]);
        assert!(is_the_files(&k2_of(&saved)), "{}", k2_of(&saved));
        let again = open_bytes(saved.bytes.clone());
        let back = read_back(&saved);
        assert!(jumps(&model).len() == 1 && near(&jumps(&back), &jumps(&model)), "{y}: {:?} is {:?}", jumps(&model), jumps(&back));
        assert!(same_corners(&corners_of(&back, K2), &corners_of(&o.doc, K2)), "{y}");
        let (plain, once_more) = (save(&again.doc, &again), save_again(&model, &saved));
        for (what, next) in [("opened again", plain), ("in the session", once_more)] {
            assert!(!next.edited && next.notes.is_empty() && next.bytes == saved.bytes, "{y}, {what}: {:?}", next.notes);
        }
    }
}

/// The jump goes, or goes elsewhere, in the session that made it or in another: the file shows what the drawing has, and its own path and skew stay in either case.
#[test]
fn a_jump_that_goes_or_moves_takes_its_rows_along_and_leaves_the_path() {
    let o = open(&w1_drawing(K2_FILE));
    let first = save(&k2_model(&o.doc, &jumping_at(8.2)), &o);
    for (what, rows) in [("gone", engine_route(false)), ("moved", jumping_at(6.0))] {
        for reopened in [false, true] {
            let again = open_bytes(first.bytes.clone());
            let model = k2_model(if reopened { &again.doc } else { &o.doc }, &rows);
            let second = if reopened { save(&model, &again) } else { save_again(&model, &first) };
            assert!(is_the_files(&k2_of(&second)), "{what}, reopened {reopened}: {}", k2_of(&second));
            let back = read_back(&second);
            assert!(near(&jumps(&back), &jumps(&model)), "{what}, reopened {reopened}: {:?} is {:?}", jumps(&model), jumps(&back));
            assert!(same_corners(&corners_of(&back, K2), &corners_of(&o.doc, K2)), "{what}, reopened {reopened}");
        }
    }
}

/// **The path is written once it is not the route that is left**, by the session that kept it for a jump and by one that opened the file: a route elsewhere, and a path in two pieces, which draws a gap.
#[test]
fn a_path_that_a_jump_kept_is_written_when_the_route_without_it_is_another() {
    let in_pieces = "M 9744 11192 L 9744 11300 M 9744 11500 L 9744 11804 L 7305 11804 L 7305 4172 L 7805 4172";
    let cases = [
        (K2_FILE, route_at(7.0, true), route_at(7.0, false), "M 9744 11192 v 612 h -2744 v -7632 h 805"),
        (in_pieces, engine_route(true), engine_route(false), "M 9744 11192 v 612 h -2439 v -7632 h 500"),
    ];
    for (path, with_a_jump, without, written) in cases {
        let o = open(&w1_drawing(path));
        let first = save(&k2_model(&o.doc, &with_a_jump), &o);
        assert!(k2_of(&first).contains(&format!("svg:d=\"{path}\"")), "{}", k2_of(&first));
        for reopened in [false, true] {
            let again = open_bytes(first.bytes.clone());
            let model = k2_model(if reopened { &again.doc } else { &o.doc }, &without);
            let second = if reopened { save(&model, &again) } else { save_again(&model, &first) };
            assert!(k2_of(&second).contains(&format!("svg:d=\"{written}\"")), "{path}, reopened {reopened}: {}", k2_of(&second));
            assert!(second.notes.is_empty() && jumps(&read_back(&second)).is_empty(), "{path}, reopened {reopened}: {:?}", second.notes);
            assert!(!save_again(&model, &second).edited, "{path}, reopened {reopened}");
        }
    }
}

/// A path that another program wrote is drawn as that program has it: the jump was on a leg of the one before, and nothing is said of it.
#[test]
fn a_path_of_another_program_drops_the_jump_without_a_word() {
    let o = open(&w1_drawing(K2_FILE));
    let saved = save(&k2_model(&o.doc, &jumping_at(8.2)), &o);
    let other = K2_FILE.replace("7305", "6305");
    let bytes = repack(&saved.bytes, "content.xml", |content| {
        assert!(content.contains(K2_FILE));
        content.replace(K2_FILE, &other)
    });
    let back = read_back(&Written { bytes, ..saved });
    let expected = k2_model(&o.doc, &route_at(6.305, false));
    assert!(jumps(&back).is_empty() && same_corners(&corners_of(&back, K2), &corners_of(&expected, K2)), "{:?}", corners_of(&back, K2));
}

/// The path goes down the page with the page's height, and the jump with it: the stamp is of the path's form and not of its place.
#[test]
fn a_page_that_grows_or_shrinks_keeps_the_jump() {
    let o = open(&w1_drawing(K2_FILE));
    let first = save(&k2_model(&o.doc, &route_at(7.305, true)), &o);
    for by in [2.0, -3.0] {
        let model = k2_on_a_page(&o.doc, by, true);
        for (what, saved) in [("at once", save(&model, &o)), ("later", save_again(&model, &first))] {
            let back = read_back(&saved);
            assert!(near(&jumps(&back), &jumps(&model)), "{by}, {what}: {:?} is {:?}", jumps(&model), jumps(&back));
            let end = |doc: &Document| num_of(doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == K2).unwrap(), "EndY");
            assert!((end(&back) - end(&model)).abs() < 1e-3, "{by}, {what}");
        }
    }
}

/// A path that no line can be read from has nothing to stamp the rows with. They would stand over every later route, so they stay out of the file, which draws what it drew.
#[test]
fn rows_beside_a_path_that_cannot_be_read_stay_out_of_the_file() {
    for path in ["M 4000 10000 X 5 6", "4000 10000 v 2000", "M 4000 10000 L 5"] {
        let o = open(&w1_drawing(path));
        let saved = save(&k2_model(&o.doc, &engine_route(true)), &o);
        assert_eq!(saved.notes.len(), 1, "{path}: {:?}", saved.notes);
        assert!(!part(&saved.bytes, "content.xml").contains("diacraft:s-Geometry"), "{path}");
        assert!(jumps(&read_back(&saved)).is_empty(), "{path}");
    }
}
