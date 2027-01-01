//! Files that declare an encoding of one byte a letter: `ISO-8859-1`, `latin1` and `windows-1252` are read as Windows-1252.

use diacraft_graphml::read;

const WORDS: [&str; 3] = ["Début", "Prüfung für Größe", "Preis in € – “netto”"];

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

fn graph(prolog: &str) -> String {
    let nodes: String = WORDS.iter().map(|word| format!(r#"<node id="{word}"/>"#)).collect();
    format!(r#"{prolog}<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph edgedefault="directed">{nodes}</graph></graphml>"#)
}

#[test]
fn a_graph_that_declares_windows_1252_or_a_name_of_it_is_read_with_its_words() {
    for encoding in ["windows-1252", "ISO-8859-1", "Latin1"] {
        let bytes = in_windows_1252(&graph(&format!(r#"<?xml version="1.0" encoding="{encoding}"?>"#)));
        let drawing = read(&bytes, 1 << 30).unwrap_or_else(|error| panic!("{encoding}: {error}"));
        let ids: Vec<&str> = drawing.graphs[0].nodes.iter().map(|node| node.id.as_str()).collect();
        assert_eq!(ids, WORDS, "{encoding}");
    }
    assert!(read(&in_windows_1252(&graph("")), 1 << 30).is_err(), "a file that declares nothing is UTF-8");
}
