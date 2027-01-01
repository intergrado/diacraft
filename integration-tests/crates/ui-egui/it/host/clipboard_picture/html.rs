//! The web page that a copy of shapes puts on the system clipboard: the picture alone, with the words of the shapes as its description.

use base64::Engine as _;
use diacraft_clipboard::{ClipboardError, Format};
use diacraft_ui_egui::system_clipboard::{Platform, cf_html, copy_item, html_document};

use super::{alt_of, beside_picture, bundled, copied, custom, fetch, html_format, item_for, read_png, soon};

/// The header's offsets of a CF_HTML block, as the block's own text says them.
fn offset(block: &str, name: &str) -> usize {
    let line = block.lines().find(|l| l.starts_with(name)).unwrap_or_else(|| panic!("no {name}"));
    line[name.len() + 1..].trim().parse().unwrap()
}

#[test]
fn the_windows_html_counts_its_offsets_in_bytes_v1() {
    // V1 of the clipboard spec: a fragment of 24 bytes, its four accented letters two bytes each.
    let block = cf_html("<b>Alpha</b> Ünïcødé");
    assert_eq!(block.len(), 198, "197 bytes of the header and the document, and the zero that ends them");
    let text = std::str::from_utf8(&block).unwrap();
    assert!(text.starts_with("Version:0.9\r\nStartHTML:0000000105\r\n"), "{text}");
    assert_eq!(
        (offset(text, "StartHTML"), offset(text, "StartFragment"), offset(text, "EndFragment"), offset(text, "EndHTML")),
        (105, 139, 163, 197)
    );
    assert_eq!(&block[139..163], "<b>Alpha</b> Ünïcødé".as_bytes());
    assert_eq!(&block[105..139], b"<html><body>\r\n<!--StartFragment-->");
    assert!(text.ends_with("<!--EndFragment-->\r\n</body></html>\0"));
}

#[test]
fn the_html_holds_the_picture_and_the_labels_with_each_system_s_offsets() {
    bundled();
    for platform in [Platform::Windows, Platform::Mac, Platform::Unix] {
        let (mut item, _) = item_for(platform);
        let png = fetch(&mut item, &Format::Png);
        let (w, h, ..) = read_png(&png);
        let html = fetch(&mut item, &html_format());
        let text = std::str::from_utf8(&html).unwrap();
        let fragment = if platform == Platform::Windows {
            let (start, end) = (offset(text, "StartFragment"), offset(text, "EndFragment"));
            assert_eq!((offset(text, "EndHTML") + 1, html.last()), (html.len(), Some(&0)), "the offsets are in bytes, and a zero follows");
            assert!(html[..offset(text, "StartHTML")].ends_with(b"\r\n") && html[offset(text, "StartHTML")..].starts_with(b"<html>"));
            std::str::from_utf8(&html[start..end]).unwrap().to_owned()
        } else {
            assert!(text.starts_with("<html>") && text.contains("charset=utf-8"), "{platform:?}: {text}");
            let (_, rest) = text.split_once("<!--StartFragment-->").unwrap();
            rest.split_once("<!--EndFragment-->").unwrap().0.to_owned()
        };
        assert_eq!(alt_of(&fragment), "Alpha&#10;&lt;Ünïcødé ✓ &amp; &quot;two&quot;&gt;", "{platform:?}: {fragment}");
        assert_eq!(beside_picture(&fragment), "", "{platform:?}: no text stands beside the picture: {fragment}");
        assert!(fragment.contains(&format!("width=\"{w}\" height=\"{h}\"")), "{platform:?}: {fragment}");
        assert!(!fragment.contains("SECRET"));
        let (_, data) = fragment.split_once("data:image/png;base64,").unwrap();
        let data = data.split_once('"').unwrap().0;
        assert_eq!(base64::engine::general_purpose::STANDARD.decode(data).unwrap(), png, "{platform:?}: the same PNG");
    }
}

#[test]
fn the_html_stays_within_its_bytes_before_it_is_built() {
    let png = vec![7u8; 3_000];
    // 4,000 bytes of base64 and the rest do not fit 4,000.
    let refused = html_document((&png, 10, 10), "", false, 4_000);
    assert!(refused.as_ref().is_err_and(|why| why.contains("4000")), "{refused:?}");
    assert!(html_document((&png, 10, 10), "", false, 8_000).is_ok());
    // The picture comes first: the labels fill the room beside it, and when they do not fit the picture stays with an empty alt.
    let labels = "Alpha\nBeta";
    let full = html_document((&png, 10, 10), labels, false, 100_000).unwrap();
    let text = String::from_utf8(full.clone()).unwrap();
    assert_eq!(alt_of(&text), "Alpha&#10;Beta", "{text}");
    assert_eq!(beside_picture(&text), "", "{text}");
    assert!(html_document((&png, 10, 10), labels, false, full.len()).is_ok());
    let tight = html_document((&png, 10, 10), labels, false, full.len() - 1).unwrap();
    let text = String::from_utf8(tight).unwrap();
    assert_eq!(alt_of(&text), "", "the words that do not fit leave the picture alone: {text}");
    assert!(text.contains("<img ") && beside_picture(&text).is_empty(), "{text}");
    let grown = html_document((&png, 10, 10), &"&".repeat(2_000), false, 8_000).unwrap();
    assert_eq!(alt_of(&String::from_utf8(grown).unwrap()), "", "escaping grows the labels");
}

/// A PNG that fits the room of a format while its base64 does not leaves the HTML out, with the message of its bound.
#[test]
fn html_that_cannot_hold_the_picture_is_refused() {
    bundled();
    let (_, _, labels, picture) = copied();
    let (mut probe, _) = copy_item(None, &labels, Some(&picture), Platform::Unix);
    let png = fetch(&mut probe, &Format::Png);
    let (mut item, _) = copy_item(None, &labels, Some(&picture), Platform::Unix);
    // The item is filled so that the room left takes the PNG, but not the PNG's base64 (four bytes for three).
    let room = png.len() + png.len() / 8;
    assert!(png.len().div_ceil(3) * 4 > room && room > png.len() && png.len() > 2_000, "{} bytes", png.len());
    for (n, size) in
        [diacraft_clipboard::MAX_OFFER_BYTES, diacraft_clipboard::MAX_ITEM_BYTES - diacraft_clipboard::MAX_OFFER_BYTES - room].into_iter().enumerate()
    {
        let filler = custom(&format!("Filler{n}"), &format!("app.diacraft.filler{n}"), &format!("application/x-filler{n}"));
        item.add(filler, vec![0; size]).unwrap();
    }
    let refused = item.fetch(&html_format(), soon());
    assert!(matches!(&refused, Err(ClipboardError::Render(why)) if why.contains("the HTML would be past the")), "{refused:?}");
}
