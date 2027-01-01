//! Typing in a drawing that measures its lines by the height of the font: the rows of the open text, its caret and its selection stand where the lines are drawn.

use diacraft_engine::Session;
use diacraft_engine::doc::LineMeasure;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Rect};
use serde_json::json;

use crate::edit::text::editing::{click_at, frame_of, key, shape_ids};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

/// A flat drawing of another program: two rectangles of three lines in DejaVu Sans of 18 points, the first at 100 % and the second with lines of 18 points.
fn drawing() -> String {
    const NS: &str = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
        r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#
    );
    let style = |name: &str, height: &str| {
        format!(
            r#"<style:style style:name="{name}" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="top"/><style:paragraph-properties fo:line-height="{height}"/><style:text-properties fo:font-family="DejaVu Sans" fo:font-size="18pt"/></style:style>"#
        )
    };
    let shape = |name: &str, x: u8| {
        format!(
            r#"<draw:rect draw:style-name="{name}" draw:name="{name}" svg:x="{x}cm" svg:y="12cm" svg:width="5cm" svg:height="4cm"><text:p>one</text:p><text:p>two</text:p><text:p>three</text:p></draw:rect>"#
        )
    };
    let (styles, shapes) = ([style("A", "100%"), style("B", "18pt")].concat(), [shape("A", 4), shape("B", 11)].concat());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document {NS} office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:automatic-styles>{styles}<style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" style:print-orientation="portrait"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles><office:body><office:drawing><draw:page draw:name="page1" draw:master-page-name="Default">{shapes}</draw:page></office:drawing></office:body></office:document>"#
    )
}

/// Opens the text of the shape at `at` for typing and gives its rows on the screen.
fn rows(w: &mut Window, at: usize) -> Vec<Rect> {
    let id = shape_ids(w)[at];
    let (x, y, width, height) = frame_of(w, id);
    click_at(w, x + width / 2.0, y + height / 2.0);
    assert_eq!(w.state().selection(), [id]);
    key(w, Key::F2, Modifiers::NONE);
    w.rest();
    let rows = w.state().edited_text_rows();
    assert_eq!(rows.iter().map(|(_, text)| text.trim_end()).collect::<Vec<_>>(), ["one", "two", "three"]);
    rows.into_iter().map(|(row, _)| row).collect()
}

#[test]
fn the_rows_and_the_caret_of_the_open_text_stand_on_the_lines_that_are_drawn() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = TempDir::new("font-lines");
    let path = fixture::write(dir.path(), "a.fodg", drawing().as_bytes());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();

    let first = rows(&mut w, 0);
    let (drawn, _) = w.state().edited_text_drawing().expect("the picture of the open text");
    assert_eq!(drawn.line_measure, LineMeasure::Font, "the picture is of a drawing that measures its lines the same way");
    for (row, first_letter) in first.iter().zip([0, 4, 8]) {
        let caret = w.state().edited_text_caret_rect(first_letter).expect("a caret");
        assert!((caret.top() - row.top()).abs() < 1.0 && (caret.bottom() - row.bottom()).abs() < 1.0, "{caret:?} on {row:?}");
    }
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    let second = rows(&mut w, 1);
    // DejaVu Sans reaches 1901 up and 483 down of 2048: by so much the lines at 100 % are farther apart than those of the size.
    let share = f32::from(1901u16 + 483) / 2048.0;
    let pitch = |rows: &[Rect]| (rows[2].top() - rows[0].top()) / 2.0;
    assert!((pitch(&first) / pitch(&second) - share).abs() < 0.02, "{first:?} and {second:?}");
    assert!((first[0].height() / second[0].height() - share).abs() < 0.02, "{first:?} and {second:?}");
}
