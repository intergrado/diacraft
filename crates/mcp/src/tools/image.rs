//! A picture that a tool's result holds beside its text.

/// A picture as an image block of a `tools/call` reply carries it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// The picture's bytes in base64.
    pub data: String,
    /// The media type of the bytes, such as `image/png`.
    pub mime: &'static str,
}
