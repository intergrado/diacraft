//! Why a read refused, and what it says beside a drawing it made.
//!
//! **No error holds file content** beyond the name of an SVG element or feature from this module's own list: pasted data is hostile, and a
//! message goes to a person and to a log.

use std::fmt;

/// Visible content of an SVG that has no editable mapping. The read refuses when it finds any, so that a paste never holds part of a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feature {
    /// An `image` element (a picture, or another SVG).
    Image,
    /// A `foreignObject` element: content of another language.
    ForeignContent,
    /// Text along a path (`textPath`).
    TextPath,
    /// A clip path that cuts what it clips.
    ClipPath,
    /// A mask.
    Mask,
    /// A filter (blur, shadow, colour change).
    Filter,
    /// A pattern paint.
    Pattern,
    /// A gradient this read cannot give a shape.
    Gradient,
    /// An arrow or other marker on a line.
    Marker,
    /// A link to something outside the SVG: a file or a web address in `use`, a paint or a style sheet.
    ExternalReference,
    /// A reference inside the SVG to an element that is not there or cannot be drawn.
    BrokenReference,
    /// A `transform` written as a style property.
    StyleTransform,
    /// A style sheet selector other than names, classes and ids and their descendant and child combinations.
    StyleSelector,
    /// Text laid out down the page.
    VerticalText,
    /// Letters turned one by one.
    TurnedLetters,
    /// A blend mode other than normal.
    BlendMode,
    /// An element the SVG language does not define.
    UnknownElement,
}

impl Feature {
    /// The feature in plain words.
    pub fn words(self) -> &'static str {
        match self {
            Feature::Image => "pictures",
            Feature::ForeignContent => "embedded web content",
            Feature::TextPath => "text along a path",
            Feature::ClipPath => "clipping",
            Feature::Mask => "masks",
            Feature::Filter => "filter effects",
            Feature::Pattern => "pattern fills",
            Feature::Gradient => "this kind of gradient",
            Feature::Marker => "line markers",
            Feature::ExternalReference => "links to outside files",
            Feature::BrokenReference => "references to missing parts",
            Feature::StyleTransform => "style sheet transforms",
            Feature::StyleSelector => "complex style rules",
            Feature::VerticalText => "vertical text",
            Feature::TurnedLetters => "turned letters",
            Feature::BlendMode => "blend modes",
            Feature::UnknownElement => "unknown drawing elements",
        }
    }
}

/// Why [`crate::read::read`] gives nothing. A refused read changes nothing: it returns no shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The bytes are not an SVG: not XML, or XML whose root is not `svg`.
    NotSvg,
    /// XML that cannot be read: broken, a document type with declarations, an unknown encoding or too much of it.
    Xml {
        /// The XML reader's class word (`xml_malformed`, `xml_entity_refused`, `xml_too_complex` for too much or too deep).
        class: &'static str,
    },
    /// A value that cannot be read, of an element and attribute named from the reader's own list.
    Malformed {
        /// The element.
        element: &'static str,
        /// What is wrong.
        what: &'static str,
    },
    /// A budget passed.
    TooLarge {
        /// What there was too much of.
        what: &'static str,
        /// The most there may be.
        limit: u64,
    },
    /// Visible content with no editable mapping.
    Unsupported {
        /// Each kind found, once, in a fixed order.
        features: Vec<Feature>,
    },
    /// The SVG draws nothing.
    Empty,
}

impl ReadError {
    /// A stable word for the kind of refusal.
    pub fn class(&self) -> &'static str {
        match self {
            ReadError::NotSvg => "svg_not_svg",
            ReadError::Xml { class } => class,
            ReadError::Malformed { .. } => "svg_malformed",
            ReadError::TooLarge { .. } => "svg_too_large",
            ReadError::Unsupported { .. } => "svg_unsupported",
            ReadError::Empty => "svg_empty",
        }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::NotSvg => f.write_str("The data is not an SVG drawing."),
            ReadError::Xml { .. } => f.write_str("The SVG drawing cannot be read: its XML is broken or not allowed."),
            ReadError::Malformed { element, what } => write!(f, "The SVG drawing cannot be read: a {element} element has {what}."),
            ReadError::TooLarge { what, limit } => write!(f, "The SVG drawing is too large: it holds more than {limit} {what}."),
            ReadError::Unsupported { features } => {
                f.write_str("The SVG drawing cannot be turned into shapes. It uses ")?;
                for (i, feature) in features.iter().enumerate() {
                    if i > 0 {
                        f.write_str(if i + 1 == features.len() { " and " } else { ", " })?;
                    }
                    f.write_str(feature.words())?;
                }
                f.write_str(".")
            }
            ReadError::Empty => f.write_str("The SVG drawing holds nothing to draw."),
        }
    }
}

impl std::error::Error for ReadError {}

/// Something drawn differently from the SVG, or ignored because it shows nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NoteKind {
    /// Scripts and event handlers are never run.
    ScriptIgnored,
    /// Animations are not kept: the drawing is as it stands first.
    AnimationIgnored,
    /// Links are not kept.
    LinkIgnored,
    /// A line join differs: a shape's cells hold the cap, and the join goes with it.
    LineJoin,
    /// A dash pattern is the nearest of the program's own.
    Dashes,
    /// Some colours of a diagonal gradient lie beyond the range the stops can hold.
    LinearGradient,
    /// A radial gradient is the nearest of the program's own.
    RadialGradient,
    /// A gradient had more stops than a shape holds.
    GradientStops,
    /// A line was stretched unevenly by a transform.
    UnevenLine,
    /// A shape filled by the nonzero rule is filled by the even-odd rule, and the two differ.
    FillRule,
    /// A group's own transparency applies to each of its members.
    GroupOpacity,
    /// Text keeps the font's own spacing: per-letter positions are dropped.
    LetterPositions,
    /// Text stretched or skewed by a transform is drawn upright at its size.
    TextTransform,
    /// A text baseline setting is approximated.
    Baseline,
    /// Letter or word spacing is not kept.
    TextSpacing,
    /// An outline around letters is not kept.
    TextOutline,
    /// A viewport inside the drawing no longer clips what goes past it.
    ViewportClip,
    /// A style sheet rule that applies only sometimes (`@media`, `@supports`) is not applied.
    ConditionalStyle,
    /// The order of fill and line differs.
    PaintOrder,
}

impl NoteKind {
    /// The note in plain words.
    pub fn words(self) -> &'static str {
        match self {
            NoteKind::ScriptIgnored => "scripts are not run",
            NoteKind::AnimationIgnored => "animations are not kept",
            NoteKind::LinkIgnored => "links are not kept",
            NoteKind::LineJoin => "some line corners are drawn differently",
            NoteKind::Dashes => "some dashed lines use the nearest dash pattern",
            NoteKind::LinearGradient => "some diagonal gradients have their colours closer together",
            NoteKind::RadialGradient => "round gradients are approximated",
            NoteKind::GradientStops => "some gradients keep fewer colours",
            NoteKind::UnevenLine => "some stretched lines have one width",
            NoteKind::FillRule => "some overlapping fills leave holes",
            NoteKind::GroupOpacity => "group transparency applies to each shape",
            NoteKind::LetterPositions => "letters keep the font's own spacing",
            NoteKind::TextTransform => "stretched text is drawn upright",
            NoteKind::Baseline => "some text baselines are approximated",
            NoteKind::TextSpacing => "letter spacing is not kept",
            NoteKind::TextOutline => "outlines around letters are not kept",
            NoteKind::ViewportClip => "an inner frame no longer clips",
            NoteKind::ConditionalStyle => "conditional style rules are not applied",
            NoteKind::PaintOrder => "the order of fill and line differs",
        }
    }
}

/// One kind of note, with how often it applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    /// What differs.
    pub kind: NoteKind,
    /// How many times.
    pub count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_lists_what_it_found_in_words() {
        let e = ReadError::Unsupported { features: vec![Feature::Image, Feature::Mask, Feature::Filter] };
        assert_eq!(e.to_string(), "The SVG drawing cannot be turned into shapes. It uses pictures, masks and filter effects.");
        assert_eq!(e.class(), "svg_unsupported");
        assert_eq!(ReadError::TooLarge { what: "shapes", limit: 3 }.to_string(), "The SVG drawing is too large: it holds more than 3 shapes.");
    }
}
