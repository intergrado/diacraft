//! Words or a picture: the program that copied says by the order in which it lists its formats. Where HTML or rich text is listed before the
//! first picture, those that hold words are asked for first. Else the formats keep their own order, so a picture comes before the words beside it. Plain
//! text decides nothing. A browser lists the files it holds after the texts, so there a picture that is there stands before the words.

use std::collections::VecDeque;

use diacraft_engine::external::Kind;

use super::super::external::{Candidate, candidates};
use super::Platform;

/// The names of pictures that Windows lists, among them the system's own of which nothing is read: the bitmap handle, the old metafile handle and TIFF.
const WINDOWS_PICTURES: [&str; 12] =
    ["CF_BITMAP", "format 2", "CF_DIB", "CF_DIBV5", "CF_ENHMETAFILE", "CF_METAFILEPICT", "format 3", "CF_TIFF", "format 6", "PNG", "JFIF", "GIF"];
/// The names of pictures that macOS lists.
const MAC_PICTURES: [&str; 7] = [
    "public.svg-image",
    "public.png",
    "public.jpeg",
    "public.tiff",
    "com.microsoft.bmp", // brand-ok: the type name macOS defines for a bitmap file
    "com.compuserve.gif",
    "com.adobe.pdf", // brand-ok: the type name macOS defines for a PDF
];
/// The X11 targets of a picture that are no MIME type.
const X11_PICTURES: [&str; 2] = ["PIXMAP", "BITMAP"];

/// Whether `name`, as the system lists it, is that of a picture, also of a form that is not read.
fn is_picture(name: &str, platform: Platform) -> bool {
    // An image's MIME type: Linux and the browser list them, and programs of Windows register them.
    let image = name.get(..6).is_some_and(|head| head.eq_ignore_ascii_case("image/"));
    match platform {
        Platform::Windows => image || WINDOWS_PICTURES.iter().any(|picture| name.eq_ignore_ascii_case(picture)),
        Platform::Mac => MAC_PICTURES.contains(&name),
        Platform::Unix => image || X11_PICTURES.contains(&name),
    }
}

/// Whether a candidate of `kind` can give words with their formats.
fn is_words(kind: Kind) -> bool {
    matches!(kind, Kind::Html | Kind::CfHtml | Kind::Rtf)
}

/// Puts a copy of the HTML and rich text candidates, HTML first, before every other, marked as asked for their words, where one of them is listed before the
/// first picture. The candidates stay at their places too, for what of them holds no words.
pub(super) fn words_first(formats: &mut VecDeque<Candidate>, listed: &[String], platform: Platform, browser: bool) {
    let picture = listed.iter().position(|name| is_picture(name, platform));
    if browser && picture.is_some() {
        return;
    }
    let before = picture.and_then(|at| listed.get(..at)).unwrap_or(listed);
    let leading: Vec<Kind> = candidates(before, platform).iter().map(|candidate| candidate.kind).filter(|kind| is_words(*kind)).collect();
    let html = formats.iter().find(|candidate| matches!(candidate.kind, Kind::Html | Kind::CfHtml)).cloned();
    let rich = formats.iter().find(|candidate| candidate.kind == Kind::Rtf).cloned();
    // With no picture there and only one of the two, its own place in the order is enough.
    if leading.is_empty() || (picture.is_none() && (html.is_none() || rich.is_none())) {
        return;
    }
    for (n, mut probe) in html.into_iter().chain(rich).enumerate() {
        probe.words_first = true;
        probe.before_picture = leading.contains(&probe.kind);
        formats.insert(n, probe);
    }
}
