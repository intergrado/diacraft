//! Pasted HTML (ours): Windows' `HTML Format` ([`cf_html`]) and an HTML document or fragment ([`document`]). **A diagram's
//! model**, when the item is one or its text is one ([`drawio`]); else **its text, else its picture**: the text as it reads, or,
//! where there is none, the first `img` whose address is a `data:` address in base64, inserted as that picture. DiaCraft's own copy of shapes
//! ([`LABELLED_PICTURE_MARK`]) gives its picture. The text is read by the bounded reader of draw.io's labels (`diacraft_mxfile::html`: nothing runs, nothing
//! is fetched, a `script` and a `style` go with what they hold). An address elsewhere (http, https, file, any other scheme) is never read; HTML that holds
//! only such a picture is nothing to paste, and said so. A picture that is an SVG with no editable form, alone, passes the HTML over as it passes the SVG
//! over. **The text keeps its formats** ([`rich`]).
//!
//! **The HTML's text is taken up to 4 MiB of HTML**, the address of a picture inside apart, and refused past that, **but for a diagram's model**: HTML whose
//! text, as its first 64 KiB read, claims a model or a scene is read up to the diagram's own 16 MiB, as
//! draw.io's desktop app leaves a large copy on the clipboard: its `HTML Format` on Windows holds the encoded model as the text of a `<span>`. A text that
//! claims a model and is none is refused in the reader's words, as plain text that claims one is. A scene in the HTML's text is taken as a diagram's model is.

mod rich;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use diacraft_mxfile::html::Scan;

use super::{Kind, MAX_MARKUP_BYTES, Read, bitmap, drawio, mermaid, scene, svg, text, words_read};

/// The attribute on the HTML of DiaCraft's copy of shapes, which holds a picture of them and their labels: a paste takes the picture.
pub const LABELLED_PICTURE_MARK: &str = "data-diacraft-picture=\"shapes\"";

/// The most bytes of a header of `HTML Format` that are read: the lines are short, and a header longer than this is none.
const MAX_HEADER_BYTES: usize = 4_096;
/// The most bytes of HTML whose text is taken: far past what a label holds, and a bound on what reading it costs.
const MAX_TEXT_HTML_BYTES: usize = 4 * 1024 * 1024;
/// How much of the start of HTML too long for its text to be taken is read to see whether its text is a diagram's model: room for the
/// markup a browser writes before the text selected.
const DIAGRAM_HEAD_BYTES: usize = 64 * 1024;

fn broken(why: &str) -> String {
    format!("the HTML on the clipboard is broken: {why}")
}

/// The four offsets of a header of Windows' `HTML Format` and where it ends: lines of `Name:value`, each ended by CR, LF or both, up to the first `<`.
fn cf_header(bytes: &[u8]) -> Result<([i64; 4], usize), String> {
    const NAMES: [&[u8]; 4] = [b"StartHTML", b"EndHTML", b"StartFragment", b"EndFragment"];
    let mut offsets = [None::<i64>; 4];
    let (mut at, mut version) = (0usize, false);
    while at < MAX_HEADER_BYTES && bytes.get(at).is_some_and(|b| *b != b'<') {
        let rest = bytes.get(at..).unwrap_or_default();
        let Some(end) = rest.iter().take(MAX_HEADER_BYTES).position(|b| matches!(b, b'\r' | b'\n')) else { break };
        let line = rest.get(..end).unwrap_or_default();
        let Some(colon) = line.iter().position(|b| *b == b':') else { break };
        let (name, value) = (line.get(..colon).unwrap_or_default(), line.get(colon.saturating_add(1)..).unwrap_or_default());
        version |= name == b"Version";
        if let Some(slot) = NAMES.iter().position(|n| *n == name).and_then(|slot| offsets.get_mut(slot)) {
            let number =
                std::str::from_utf8(value).ok().and_then(|v| v.trim().parse::<i64>().ok()).ok_or_else(|| broken("an offset is no number"))?;
            if slot.replace(number).is_some() {
                return Err(broken("an offset is given twice"));
            }
        }
        at = at.saturating_add(end).saturating_add(1);
        if bytes.get(at.saturating_sub(1)) == Some(&b'\r') && bytes.get(at) == Some(&b'\n') {
            at = at.saturating_add(1);
        }
    }
    match (version, offsets) {
        (true, [Some(a), Some(b), Some(c), Some(d)]) => Ok(([a, b, c, d], at)),
        _ => Err(broken("its header lacks the version or an offset")),
    }
}

/// The fragment of a block of Windows' `HTML Format`: the byte offsets of its header checked against the bytes there are.
fn cf_fragment(bytes: &[u8]) -> Result<&str, String> {
    let ([start_html, end_html, start, end], header) = cf_header(bytes)?;
    let len = i64::try_from(bytes.len()).unwrap_or(i64::MAX);
    let header = i64::try_from(header).unwrap_or(i64::MAX);
    // `StartHTML` and `EndHTML` may be -1, for no context; every other offset lies in the block after the header, in order.
    let context = match (start_html, end_html) {
        (-1, -1) => (header, len),
        (a, b) if a >= 0 && b >= a && b <= len => (a, b),
        _ => return Err(broken("the offsets of its context lie outside the data")),
    };
    let outside = || broken("the offsets of its fragment lie outside the data");
    if !(start >= header && start >= context.0 && end >= start && end <= context.1) {
        return Err(outside());
    }
    let range = usize::try_from(start).ok().zip(usize::try_from(end).ok()).ok_or_else(outside)?;
    let fragment = bytes.get(range.0..range.1).ok_or_else(outside)?;
    std::str::from_utf8(fragment).map_err(|_| broken("its fragment is not UTF-8"))
}

pub(super) fn cf_html(bytes: &[u8]) -> Result<Read, String> {
    body(cf_fragment(bytes)?)
}

pub(super) fn document(bytes: &[u8]) -> Result<Read, String> {
    body(&text::decode(bytes, "HTML")?)
}

/// What a fragment of HTML makes: a diagram's model when it is one or its text is one, else its words, else its first picture. DiaCraft's own
/// copy of shapes gives its picture, since its words are the labels of the shapes in it.
fn body(html: &str) -> Result<Read, String> {
    // An item that holds the model or the scene itself, and not HTML.
    if let Some(read) = claimed(html)? {
        return Ok(read);
    }
    let scan = diacraft_mxfile::html::scan_document(html);
    let Some(address) = scan.picture else { return words_or_nothing(&scan, None) };
    // Words beside a picture inside are pasted in its place. HTML whose words cannot be taken still gives the picture.
    if !html.contains(LABELLED_PICTURE_MARK)
        && let Ok(Some(read)) = taken_words(&scan)
    {
        return Ok(read);
    }
    // A picture inside that holds nothing to paste leaves the text; one that cannot be pasted passes the HTML over.
    match embedded(address)? {
        Read::Nothing(why) => words_or_nothing(&scan, why),
        read => Ok(read),
    }
}

/// What the words of the HTML make, or that there is nothing to paste, and why: `held` says why the picture inside held nothing.
fn words_or_nothing(scan: &Scan<'_>, held: Option<String>) -> Result<Read, String> {
    match taken_words(scan)? {
        Some(read) => Ok(read),
        None if scan.elsewhere => Ok(Read::Nothing(Some("the HTML holds only a link to a picture elsewhere, which is not fetched".to_owned()))),
        None => Ok(Read::Nothing(held)),
    }
}

/// What the words of the HTML make: the shapes of a diagram's model or a scene that they are, else the words with their formats. `None` when there are
/// none.
fn taken_words(scan: &Scan<'_>) -> Result<Option<Read>, String> {
    // The address of a picture inside is no text: it does not count to the cap of HTML whose text is taken. HTML whose text is a diagram's model is read up
    // to the diagram's own cap, as draw.io's desktop app leaves a large copy.
    let room = MAX_TEXT_HTML_BYTES.saturating_add(scan.picture.map_or(0, str::len));
    let cap = if scan.body.len() <= room {
        room
    } else if starts_with_a_drawing(scan.body) {
        drawio::MAX_DRAWIO_BYTES
    } else {
        return Err(format!("the HTML is larger than the {} MiB whose text is taken", MAX_TEXT_HTML_BYTES / (1024 * 1024)));
    };
    let words = words_of(scan.body, cap).ok_or_else(|| "the HTML is too complex to read".to_owned())?;
    let words = words.trim_matches(|c: char| c.is_whitespace());
    // HTML whose text is a diagram's model or a scene, as an editor's copy of it can be.
    if let Some(read) = claimed(words)? {
        return Ok(Some(read));
    }
    // An editor's copy writes the spaces of a program's text as no-break spaces.
    if let Some(read) = mermaid::read(&words.replace('\u{a0}', " "))? {
        return Ok(Some(read));
    }
    let Some(made) = rich::rich_words(scan.body, cap, scan.elsewhere)? else { return Err("the HTML is too complex to read".to_owned()) };
    Ok(made.map(words_read))
}

/// The text `html` reads as, by the bounded reader of draw.io's labels, held to `cap` bytes of HTML: `None` when it is too complex to read. A paragraph ends
/// with a line feed in a label's text; a break inside one is U+2028, a line of its own here.
fn words_of(html: &str, cap: usize) -> Option<String> {
    let limits = diacraft_mxfile::Limits { max_label_bytes: cap, ..diacraft_mxfile::Limits::default() };
    let mut reading = diacraft_mxfile::Reading::new(&limits);
    let options = diacraft_mxfile::html::Options { font_px: 12.0, math: false, cell: "", line_feeds_break: false };
    let label = diacraft_mxfile::html::read_html(html, &options, &mut reading).ok()?;
    Some(label.text().replace(diacraft_mxfile::html::LINE_BREAK, "\n"))
}

/// The shapes of a diagram's model or of a scene that `text` is, if it is one.
fn claimed(text: &str) -> Result<Option<Read>, String> {
    if let Some(form) = drawio::claim(text)
        && let Some(read) = drawio::read(text, form)?
    {
        return Ok(Some(read));
    }
    scene::read(text)
}

/// Whether the text of `html` claims a diagram's model or a scene as its start reads: only the first
/// [`DIAGRAM_HEAD_BYTES`] of the HTML are read, so that HTML too long for its text to be taken costs no more than that to refuse.
fn starts_with_a_drawing(html: &str) -> bool {
    let mut end = html.len().min(DIAGRAM_HEAD_BYTES);
    // A character is never more than four bytes: the loop ends within three steps.
    while end > 0 && !html.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    let head = html.get(..end).unwrap_or_default();
    words_of(head, DIAGRAM_HEAD_BYTES).is_some_and(|words| drawio::claim(&words).is_some() || scene::is_scene(words.trim().as_bytes()))
}

/// The picture of a `data:` address, `data:<type>;base64,<bytes>`: an SVG by the SVG reader.
fn embedded(address: &str) -> Result<Read, String> {
    let bad = || "a picture inside the HTML is broken".to_owned();
    let (head, data) = address.split_once(',').ok_or_else(bad)?;
    if data.len() > MAX_MARKUP_BYTES {
        return Err(bad());
    }
    let compact: Vec<u8> = data.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let bytes = STANDARD.decode(&compact).or_else(|_| STANDARD_NO_PAD.decode(&compact)).map_err(|_| bad())?;
    if head.to_ascii_lowercase().starts_with("data:image/svg") {
        return svg::read(&bytes);
    }
    bitmap::as_is(Kind::Png, &bytes)
}
