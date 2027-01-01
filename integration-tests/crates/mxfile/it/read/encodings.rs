//! Files that declare an encoding of one byte a letter: `ISO-8859-1`, `latin1` and `windows-1252` are read as Windows-1252, in a file of pages, in a file
//! of one page, and in an SVG that holds a drawing.

use diacraft_mxfile::{Limits, read};

const WORDS: [&str; 2] = ["Prüfung für Größe", "Preis in € – “netto”"];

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

fn pages(bytes: &[u8], what: &str) -> Vec<String> {
    let read = read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: {} {}", e.class, e.words));
    (0..read.doc.pages.len()).filter_map(|at| read.doc.pages.get(at)).map(|page| page.name.to_string()).collect()
}

#[test]
fn a_file_that_declares_windows_1252_or_a_name_of_it_is_read_with_its_words() {
    let [first, second] = WORDS;
    for encoding in ["windows-1252", "ISO-8859-1", "latin1"] {
        let file = format!(r#"<?xml version="1.0" encoding="{encoding}"?><mxfile><diagram name="{first}"/><diagram name="{second}"/></mxfile>"#);
        assert_eq!(pages(&in_windows_1252(&file), encoding), WORDS, "{encoding}");
        let one = format!(r#"<?xml version="1.0" encoding="{encoding}"?><diagram name="{second}"><mxGraphModel/></diagram>"#);
        assert_eq!(pages(&in_windows_1252(&one), encoding), [second], "{encoding}");
    }
}

#[test]
fn an_svg_that_declares_windows_1252_gives_the_words_of_the_drawing_it_holds() {
    let content = format!(r#"&lt;mxfile&gt;&lt;diagram name="{}"/&gt;&lt;/mxfile&gt;"#, WORDS[0]).replace('"', "&quot;");
    let file = format!(
        r#"<?xml version="1.0" encoding="windows-1252"?><svg xmlns="http://www.w3.org/2000/svg" width="10" height="10" content="{content}"/>"#
    );
    assert_eq!(pages(&in_windows_1252(&file), "svg"), [WORDS[0]]);
}

#[test]
fn a_file_that_declares_nothing_and_is_not_utf_8_stays_refused() {
    let file = format!(r#"<mxfile><diagram name="{}"/></mxfile>"#, WORDS[0]);
    assert!(read(&in_windows_1252(&file), &Limits::default()).is_err());
}
