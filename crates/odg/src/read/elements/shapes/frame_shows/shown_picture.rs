//! Of the pictures one frame holds, the one the shape shows: the first that DiaCraft draws whole, else the first it draws at all.
//!
//! A raster that the renderer decodes (a TIFF too), an SVG and a WebP are whole. A metafile (an EMF, a WMF or a StarView metafile) is whole when its own reader leaves nothing out and it has no text in a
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

/// `shows`, with the picture chosen among those the frame holds: `shows` names the first one DiaCraft holds.
pub(super) fn with_best_picture<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &Cx<'_>, frame: &'t El, shows: FrameShows<'t>) -> FrameShows<'t> {
    match shows {
        FrameShows::Image(first) => FrameShows::Image(best_of(r, names, cx, frame, first)),
        other => other,
    }
}

/// Whether a `draw:image` holds a picture of a format DiaCraft holds, by the signature of its first bytes: the part's, or the first
/// characters of its inline data decoded (an SVG's root is looked for in its first 64 KiB). A part that is not there is not supported.
pub(super) fn image_supported<'t>(r: &mut Reader, names: &Names<'t>, cx: &Cx<'_>, image: &'t El) -> bool {
    picture_of(r, names, cx, image).is_some()
}

/// `first`, unless a later `draw:image` of the frame is drawn better. The later ones are looked at only while the best so far is not drawn whole, so that
/// a frame of one picture parses nothing.
fn best_of<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &Cx<'_>, frame: &'t El, first: &'t El) -> &'t El {
    let (mut best, mut drawn) = (first, None);
    for child in frame.elements().skip_while(|child| !std::ptr::eq(*child, first)).skip(1) {
        let mark = names.enter(child);
        let candidate = names.is(child, Ns::Draw, "image") && image_supported(r, names, cx, child);
        names.leave(mark);
        if !candidate {
            continue;
        }
        let Some(so_far) = drawn.or_else(|| how_drawn(r, names, cx, best)) else { break };
        drawn = Some(so_far);
        if so_far == Drawable::Whole {
            break;
        }
        let Some(next) = how_drawn(r, names, cx, child) else { break };
        if next > so_far {
            (best, drawn) = (child, Some(next));
        }
    }
    best
}

/// How much of the picture of `image` is drawn; `None` once the read has parsed its share of metafiles.
fn how_drawn<'t>(r: &mut Reader, names: &mut Names<'t>, cx: &Cx<'_>, image: &'t El) -> Option<Drawable> {
    let mark = names.enter(image);
    let found = picture_of(r, names, cx, image);
    names.leave(mark);
    let Some((source, told)) = found else { return Some(Drawable::Nothing) };
    match told.held.map(|kind| kind.media) {
        Some("image/emf" | "image/wmf" | "image/x-svm") => match source {
            Source::Part(name, bytes) => cx.shared.metafiles.drawable(r, Some(&name), bytes),
            Source::Inline(data) => match inline_to_parse(r, data) {
                Some(bytes) => cx.shared.metafiles.drawable(r, None, &bytes),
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
