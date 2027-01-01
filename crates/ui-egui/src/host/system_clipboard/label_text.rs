//! The item a copy of selected label text puts on the system clipboard: the engine's offers
//! ([`TextOffers`]) in the formats the window's system has, the rich ones first and the plain text beside them.
//!
//! * A desktop gets Rich Text Format, under `Rich Text Format` on Windows, `public.rtf` on macOS and `text/rtf` on X11 and Wayland, and the HTML of the
//!   same runs under `HTML Format`, `public.html` and `text/html`, for a program that reads no Rich Text Format: in Windows' header (CF_HTML) there, and as a
//!   document that says it is UTF-8 elsewhere. **On Windows the Rich Text Format ends with a NUL**, as the string formats there do: the platform's own
//!   writer ends it so, its readers stop at the first NUL, and a block of clipboard memory may be longer than what was put in it.
//! * A browser has no type for Rich Text Format: it gets the HTML of the same runs alone, which the browser frames itself.

use diacraft_clipboard::{CustomFormat, Format, Item};
use diacraft_engine::formatting::TextOffers;
use diacraft_i18n::tl;

use super::Platform;
use super::picture::framed_html;

const RTF_NAMES: Names = ("Rich Text Format", "public.rtf", "text/rtf");
const HTML_NAMES: Names = ("HTML Format", "public.html", "text/html");

/// The names of one rich format: on Windows, on macOS and as a MIME type.
type Names = (&'static str, &'static str, &'static str);

/// The rich formats of `offers` for a window of `platform`, in a browser's page when `browser`, each with its bytes, the preferred first.
fn rich_formats(offers: &TextOffers, platform: Platform, browser: bool) -> Vec<(Names, Vec<u8>)> {
    let mut formats = Vec::new();
    if browser {
        formats.extend(offers.html.as_ref().map(|html| (HTML_NAMES, html.as_bytes().to_vec())));
        return formats;
    }
    if let Some(rtf) = &offers.rtf {
        let mut bytes = rtf.as_bytes().to_vec();
        if platform == Platform::Windows {
            bytes.push(0);
        }
        formats.push((RTF_NAMES, bytes));
    }
    formats.extend(offers.html.as_ref().map(|html| (HTML_NAMES, framed_html(html, platform == Platform::Windows))));
    formats
}

/// The item of a copy of `offers` for a window of `platform`, in a browser's page when `browser`, and what could not go in it, in words. Offers with no text
/// make an item with nothing in it.
pub fn text_item(offers: &TextOffers, platform: Platform, browser: bool) -> (Item, Vec<String>) {
    let mut item = Item::new();
    let mut notes = Vec::new();
    if offers.text.is_empty() {
        return (item, notes);
    }
    let mut refused = None;
    for ((windows, mac, mime), bytes) in rich_formats(offers, platform, browser) {
        let added = CustomFormat::new(windows, mac, mime)
            .map_err(|why| why.to_string())
            .and_then(|format| item.add(Format::Custom(format), bytes).map_err(|why| why.to_string()));
        if let Err(why) = added {
            refused.get_or_insert(why);
        }
    }
    if let Some(why) = refused {
        notes.push(tl!("Only plain text is copied: {why}").replace("{why}", &why));
    }
    if let Err(why) = item.add(Format::Text, offers.text.as_bytes().to_vec()) {
        notes.push(tl!("The text was not copied: {why}").replace("{why}", &why.to_string()));
    }
    (item, notes)
}
