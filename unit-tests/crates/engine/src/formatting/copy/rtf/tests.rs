use super::super::{Align, CharLook, Para, Piece, Rgb, Rich};
use super::{half_points, write};

fn one(font: &str, size: f64, text: &str) -> Rich {
    Rich {
        looks: vec![CharLook {
            font: font.to_owned(),
            size,
            color: Rgb(1, 2, 3),
            bold: false,
            italic: false,
            underline: false,
            double_underline: false,
        }],
        paragraphs: vec![Para { align: Align::Left, rtl: false, pieces: vec![Piece { look: 0, text: text.to_owned() }] }],
    }
}

#[test]
fn a_hostile_face_name_cannot_leave_the_font_table() {
    let rtf = write(&one("Ev{il};}\\ \u{0}é", 12.0, "x"), 1_000).unwrap();
    assert!(rtf.contains(r"{\f0\fnil Ev\{il\}\}\\ \u233?;}"), "{rtf}");
    let long = write(&one(&"a".repeat(10_000), 12.0, "x"), 1_000).unwrap();
    assert!(long.contains(&format!(r"\fnil {};}}", "a".repeat(128))), "{long}");
    assert!(write(&one(" ; ", 12.0, "x"), 1_000).unwrap().contains(r"\fnil Arial;"));
}

#[test]
fn a_size_that_is_no_size_is_held_to_what_a_reader_takes() {
    assert_eq!([12.0, 10.5, 0.0, -3.0, 1.0e9, f64::NAN, f64::INFINITY].map(half_points), [24, 21, 1, 1, 3_276, 24, 24]);
}

#[test]
fn a_document_past_its_budget_is_none() {
    let rich = one("Arial", 12.0, &"é".repeat(100));
    let whole = write(&rich, usize::MAX).unwrap();
    assert_eq!(write(&rich, whole.len()).as_deref(), Some(whole.as_str()));
    assert_eq!(write(&rich, whole.len() - 1), None);
    assert_eq!(write(&rich, 0), None);
}

#[test]
fn a_selection_with_no_run_still_names_a_font() {
    let rich = Rich { looks: Vec::new(), paragraphs: vec![Para { align: Align::Center, rtl: false, pieces: Vec::new() }; 2] };
    assert_eq!(
        write(&rich, 1_000).as_deref(),
        Some(r"{\rtf1\ansi\ansicpg1252\deff0\uc1{\fonttbl{\f0\fnil Arial;}}{\colortbl;}\pard\plain\qc\par\pard\plain\qc}")
    );
}
