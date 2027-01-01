//! The kinds of picture a scene's files are taken as, by the type their `data:` address states.

use diacraft_doc::raster_kind::RasterKind;

const ALL: [PictureKind; 6] = [PictureKind::Png, PictureKind::Jpeg, PictureKind::Gif, PictureKind::Bmp, PictureKind::Webp, PictureKind::Svg];

/// A kind of picture that is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PictureKind {
    Png,
    Jpeg,
    Gif,
    Bmp,
    Webp,
    Svg,
}

impl PictureKind {
    /// The kind a `data:` address states and the Base64 text after it, for a kind that is taken.
    pub fn of_address(address: &str) -> Option<(PictureKind, &str)> {
        let typed = address.strip_prefix("data:")?;
        ALL.into_iter().find_map(|kind| Some((kind, typed.strip_prefix(kind.content_type())?.strip_prefix(";base64,")?)))
    }

    pub fn content_type(self) -> &'static str {
        match self {
            PictureKind::Png => "image/png",
            PictureKind::Jpeg => "image/jpeg",
            PictureKind::Gif => "image/gif",
            PictureKind::Bmp => "image/bmp",
            PictureKind::Webp => "image/webp",
            PictureKind::Svg => "image/svg+xml",
        }
    }

    pub fn of_content_type(content_type: &str) -> Option<PictureKind> {
        ALL.into_iter().find(|kind| kind.content_type() == content_type)
    }

    pub fn extension(self) -> &'static str {
        match self {
            PictureKind::Png => "png",
            PictureKind::Jpeg => "jpg",
            PictureKind::Gif => "gif",
            PictureKind::Bmp => "bmp",
            PictureKind::Webp => "webp",
            PictureKind::Svg => "svg",
        }
    }

    /// What `CompressionType` says of such a picture in a drawing, for the kinds it names.
    pub fn compression(self) -> Option<&'static str> {
        match self {
            PictureKind::Png => Some("PNG"),
            PictureKind::Jpeg => Some("JPEG"),
            PictureKind::Gif => Some("GIF"),
            PictureKind::Bmp | PictureKind::Webp | PictureKind::Svg => None,
        }
    }

    /// The reader of a kind of which only the header is looked at.
    pub fn raster(self) -> Option<RasterKind> {
        match self {
            PictureKind::Gif => Some(RasterKind::Gif),
            PictureKind::Bmp => Some(RasterKind::Bmp),
            PictureKind::Webp => Some(RasterKind::Webp),
            PictureKind::Png | PictureKind::Jpeg | PictureKind::Svg => None,
        }
    }
}
