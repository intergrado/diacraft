//! SVG files that declare an encoding of one byte a letter: `ISO-8859-1`, `latin1` and `windows-1252` are read as Windows-1252.

use diacraft_svg::read::{Limits, read, stated_size};

use crate::read_support::{text_of, top};

const WORDS: &str = "Preis in € – “netto” für Größe";

/// The bytes of `text`, one for each character, as Windows-1252 has them.
fn in_windows_1252(text: &str) -> Vec<u8> {
    let byte = |c: char| match c {
        '€' => 0x80,
        '–' => 0x96,
        '“' => 0x93,
        '”' => 0x94,
        _ => u8::try_from(u32::from(c)).unwrap(),
    };
    text.chars().map(byte).collect()
}

fn drawing(prolog: &str) -> String {
    format!(
        r#"{prolog}<svg xmlns="http://www.w3.org/2000/svg" width="4in" height="3in" viewBox="0 0 400 300"><text x="10" y="40">{WORDS}</text></svg>"#
    )
}

#[test]
fn a_drawing_that_declares_windows_1252_or_a_name_of_it_is_read_with_its_words() {
    for encoding in ["windows-1252", "ISO-8859-1", "latin1"] {
        let bytes = in_windows_1252(&drawing(&format!(r#"<?xml version="1.0" encoding="{encoding}"?>"#)));
        let selection = read(&bytes, &Limits::default()).unwrap_or_else(|e| panic!("{encoding}: {e:?}"));
        let shapes = top(&selection);
        assert_eq!(shapes.len(), 1, "{encoding}");
        assert_eq!(text_of(shapes[0]), WORDS, "{encoding}");
        assert_eq!(stated_size(&bytes, &Limits::default()).unwrap(), (4.0, 3.0), "{encoding}");
    }
    assert!(read(&in_windows_1252(&drawing("")), &Limits::default()).is_err(), "a file that declares nothing is UTF-8");
}
