//! Of the pictures one frame holds, the one the shape shows: an SVG before a raster picture, else the first that DiaCraft draws whole, else the first it draws at all. A metafile keeps the place it had in that order.
//!
//! A raster that the renderer decodes (a TIFF too) and a WebP are whole. An SVG is whole when DiaCraft's SVG reader draws it, or when a PNG stands right after it, which the page shows for it; else it
//! draws nothing. A metafile (an EMF, a WMF or a StarView metafile) is whole when its own reader leaves nothing out and it has no text in a
//! symbol font, whose letters no drawing carries. A GIF and a metafile whose header cannot be read draw nothing.

use super::{FrameShows, base64, base64_into, resolve_href};

use super::super::shared::metafiles::Drawable;
use super::super::shared::picture_kinds::{KIND_HEAD, judged};

use crate::package::picturetype::KindTold;

use crate::read::Reader;

use crate::read::elements::shapes::Cx;

use crate::read::values::names::{Names, Ns};

use diacraft_container::xml::{El, Node};

/// Where a `draw:image` holds its picture: a part of the package, or its own inline data.
enum Source<'p, 't> {
    Part(String, &'p [u8]),
    Inline(&'t El),
}

/// `shows`, with the picture chosen among those the frame holds: `shows` names the first one DiaCraft holds. With it, the image that another program shows where it is not the one chosen: an SVG that
/// is not drawn. Its words come first (`words_image`).
pub(super) fn with_best_picture<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &Cx<'_>,
    frame: &'t El,
    shows: FrameShows<'t>,
) -> (FrameShows<'t>, Option<&'t El>) {
    match shows {
        FrameShows::Image(first) => {
            let (best, passed) = best_of(r, names, cx, frame, first);
            (FrameShows::Image(best), passed)
        }
        other => (other, None),
    }
}

/// Whether a `draw:image` holds a picture of a format DiaCraft holds, by the signature of its first bytes: the part's, or the first
/// characters of its inline data decoded (an SVG's root is looked for in its first 64 KiB). A part that is not there is not supported.
pub(super) fn image_supported<'t>(r: &mut Reader, names: &Names<'t>, cx: &Cx<'_>, image: &'t El) -> bool {
    picture_of(r, names, cx, image).is_some()
}

/// `first`, unless a later `draw:image` of the frame is drawn better: a whole SVG before a whole raster picture, else the first whole picture, else the first
/// that is drawn at all. A metafile keeps the place it had. The later ones are looked at only while the best so far is not drawn whole or is a raster picture,
/// so that a frame of one picture parses nothing. With it, the first SVG that was passed over because it is not drawn.
fn best_of<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &Cx<'_>, frame: &'t El, first: &'t El) -> (&'t El, Option<&'t El>) {
    let (mut best, mut drawn, mut best_media) = (first, None, None);
    let mut passed = None;
    // (The nodes after the image at hand, which tell whether a PNG stands behind an SVG.)
    let mut later = frame.children.iter();
    later.by_ref().find(|node| matches!(node, Node::El(child) if std::ptr::eq(child, first)));
    let behind_first = later.clone();
    while let Some(node) = later.next() {
        let Node::El(child) = node else { continue };
        let mark = names.enter(child);
        let found = names.is(child, Ns::Draw, "image").then(|| picture_of(r, names, cx, child)).flatten();
        names.leave(mark);
        let Some((source, told)) = found else { continue };
        let candidate_media = told.held.map(|kind| kind.media);
        let (so_far, so_media) = match drawn {
            Some(so_far) => (so_far, best_media),
            None => {
                let Some(found) = how_drawn(r, names, cx, best, elements(behind_first.clone())) else { break };
                if is_svg(found.1) && found.0 != Drawable::Whole {
                    passed = Some(best);
                }
                found
            }
        };
        drawn = Some(so_far);
        best_media = so_media;
        if so_far == Drawable::Whole && !is_raster(so_media) {
            break;
        }
        let svg = is_svg(candidate_media);
        if so_far == Drawable::Whole && !svg {
            continue;
        }
        let next = if svg && png_stands_behind(r, names, cx, elements(later.clone())) {
            Some(Drawable::Whole)
        } else {
            drawable_of(r, cx, source, candidate_media)
        };
        let Some(next) = next else {
            passed = passed.or(svg.then_some(child));
            break;
        };
        // (A whole SVG goes before a whole raster picture too.)
        if next > so_far || (svg && next == Drawable::Whole) {
            (best, drawn, best_media) = (child, Some(next), candidate_media);
        } else if svg {
            passed = passed.or(Some(child));
        }
    }
    (best, passed.filter(|&passed| !std::ptr::eq(passed, best)))
}

/// Whether the first `draw:image` of `behind`, the children after an SVG, is a PNG: the page shows it for the SVG (the stand-in that the frame's read holds).
fn png_stands_behind<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &Cx<'_>, mut behind: impl Iterator<Item = &'t El>) -> bool {
    behind
        .find_map(|child| {
            let mark = names.enter(child);
            let image = names.is(child, Ns::Draw, "image").then(|| picture_of(r, names, cx, child).and_then(|(_, told)| told.held));
            names.leave(mark);
            image
        })
        .flatten()
        .is_some_and(|kind| kind.media == "image/png")
}

/// The elements among `nodes`.
fn elements<'t>(nodes: std::slice::Iter<'t, Node>) -> impl Iterator<Item = &'t El> {
    nodes.filter_map(|node| if let Node::El(child) = node { Some(child) } else { None })
}

fn is_svg(media: Option<&str>) -> bool {
    media == Some("image/svg+xml")
}

/// Whether a picture of the media type `media` is a raster picture, which an SVG goes before.
fn is_raster(media: Option<&str>) -> bool {
    matches!(media, Some("image/png" | "image/jpeg" | "image/gif" | "image/bmp" | "image/tiff" | "image/webp"))
}

/// How much of the picture of `image` is drawn, and its media type; `None` once the read has parsed its share of metafiles and SVGs. `behind` are the children of its frame after it.
fn how_drawn<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &Cx<'_>,
    image: &'t El,
    behind: impl Iterator<Item = &'t El>,
) -> Option<(Drawable, Option<&'static str>)> {
    let mark = names.enter(image);
    let found = picture_of(r, names, cx, image);
    names.leave(mark);
    let Some((source, told)) = found else { return Some((Drawable::Nothing, None)) };
    let media = told.held.map(|kind| kind.media);
    if is_svg(media) && png_stands_behind(r, names, cx, behind) {
        return Some((Drawable::Whole, media));
    }
    drawable_of(r, cx, source, media).map(|drawn| (drawn, media))
}

/// How much of the picture `source` of the media type `media` is drawn by itself; `None` once the read has parsed its share of metafiles and SVGs.
fn drawable_of(r: &mut Reader, cx: &Cx<'_>, source: Source<'_, '_>, media: Option<&'static str>) -> Option<Drawable> {
    match media {
        Some("image/emf" | "image/wmf" | "image/x-svm" | "image/svg+xml") => match source {
            Source::Part(name, bytes) => cx.shared.metafiles.drawable(r, Some(&name), bytes, is_svg(media)),
            Source::Inline(data) => match inline_to_parse(r, data) {
                Some(bytes) => cx.shared.metafiles.drawable(r, None, &bytes, is_svg(media)),
                None => Some(Drawable::Nothing),
            },
        },
        Some("image/gif") => Some(Drawable::Nothing),
        _ => Some(Drawable::Whole),
    }
}

/// The picture of a `draw:image` whose bytes are of a kind DiaCraft holds, and what they are; `None` for another kind, a part that is not there and a linked picture.
fn picture_of<'p, 't>(r: &mut Reader, names: &Names<'t>, cx: &Cx<'p>, image: &'t El) -> Option<(Source<'p, 't>, KindTold)> {
    /// The bytes a signature needs: an EMF's is at 40 to 44.
    const HEAD: usize = 44;
    let data = image.elements().find(|c| names.is(c, Ns::Office, "binary-data"));
    // A flat drawing's picture is its inline data when it has some, and an `xlink:href` beside the data is ignored; one with none
    // is a linked picture, which is not read, so no picture is shown. A package's `draw:image` follows its href when it has one.
    let href = names.attrs(image).peek(Ns::Xlink, "href").filter(|_| cx.package.is_some() || data.is_none());
    match href {
        Some(href) => {
            let package = cx.package?;
            let name = resolve_href(package, href)?;
            let bytes = package.part(&name)?;
            let told = cx.shared.kinds.of_part(r, &name, bytes);
            told.held.map(|_| (Source::Part(name, bytes), told))
        }
        None => {
            let data = data?;
            // Four characters give three bytes: sixty characters are enough for the signatures at the start, and an SVG's root is looked
            // for further on only when none of them is there.
            let head = |bytes: usize| -> Option<Vec<u8>> {
                let text: String = data
                    .children
                    .iter()
                    .filter_map(|n| if let Node::Text(t) | Node::CData(t) = n { Some(t.as_str()) } else { None })
                    .flat_map(str::chars)
                    .filter(|c| !c.is_ascii_whitespace())
                    .take(bytes.div_ceil(3) * 4)
                    .collect();
                base64(&text)
            };
            let told = head(HEAD)
                .map(|b| judged(r, &b))
                .filter(|told| told.held.is_some())
                .or_else(|| head(KIND_HEAD).map(|b| judged(r, &b)).filter(|told| told.stands_in))?;
            Some((Source::Inline(data), told))
        }
    }
}

/// The bytes of inline data to parse, when they are within the pictures' budget. The picture that is shown is read again, and charged then.
fn inline_to_parse(r: &Reader, data: &El) -> Option<Vec<u8>> {
    let pieces: Vec<&str> =
        data.children.iter().filter_map(|n| if let Node::Text(t) | Node::CData(t) = n { Some(t.as_str()) } else { None }).collect();
    let characters: u64 = pieces.iter().map(|p| p.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=').count() as u64).sum();
    if characters.saturating_mul(3) / 4 > r.media_left {
        return None;
    }
    let mut bytes = vec![0; base64_into(&pieces, None)?];
    base64_into(&pieces, Some(&mut bytes));
    Some(bytes)
}
