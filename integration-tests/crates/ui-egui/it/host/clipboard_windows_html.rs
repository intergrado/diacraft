//! The `HTML Format` block Windows' clipboard takes: the header's byte offsets, the document, and the zero byte that ends a text block.

use diacraft_engine::external::{self, Content, Kind, Read};
use diacraft_ui_egui::system_clipboard::cf_html;

/// The offset that the header of `block` names `name`.
fn offset(block: &str, name: &str) -> usize {
    let line = block.lines().find(|line| line.starts_with(name)).unwrap();
    line[name.len() + 1..].trim().parse().unwrap()
}

/// The words DiaCraft's own paste reads from `block`.
fn pasted(block: &[u8]) -> String {
    match external::read(Kind::CfHtml, block).unwrap() {
        Read::Content(read) => match read.content {
            Content::Text(text) => text.to_string(),
            other => panic!("not text: {other:?}"),
        },
        other => panic!("nothing to paste: {other:?}"),
    }
}

/// A text block of Windows ends with a zero byte: one follows the document of V1, no offset counts it, and DiaCraft's own paste reads the block with it and without it.
#[test]
fn the_windows_html_ends_with_a_zero_byte_that_no_offset_counts() {
    let block = cf_html("<b>Alpha</b> Ünïcødé");
    assert_eq!((block.len(), block.last()), (198, Some(&0)), "The 197 bytes and the zero");
    let text = std::str::from_utf8(&block).unwrap();
    let offsets = ["StartHTML", "StartFragment", "EndFragment", "EndHTML"].map(|name| offset(text, name));
    assert_eq!(offsets, [105, 139, 163, 197], "the offsets of the document and its fragment");
    assert_eq!(pasted(&block), "Alpha Ünïcødé");
    assert_eq!(pasted(&block[..197]), "Alpha Ünïcødé", "a block with no zero, as another program may leave it");
}
