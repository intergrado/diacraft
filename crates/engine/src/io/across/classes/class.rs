//! The classes of what a save carries across the formats.

use crate::said;

/// A class of data a file of another format carries, in the order of the vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    LineEnds,
    Gradients,
    Hatches,
    GlueDirections,
    LayerSettings,
    StyleNames,
    DocumentProperties,
    Settings,
    MacroProject,
    EmbeddedObjects,
    WindowSettings,
    UnknownParts,
    DashPatterns,
    FillImages,
    PageLayouts,
    PackageDetails,
    DigitalSignatures,
    ShapeData,
    PageData,
    StyleData,
    DocumentData,
}

impl Class {
    /// Every class, in the order of the vocabulary.
    pub(crate) const ALL: [Class; 21] = [
        Class::LineEnds,
        Class::Gradients,
        Class::Hatches,
        Class::GlueDirections,
        Class::LayerSettings,
        Class::StyleNames,
        Class::DocumentProperties,
        Class::Settings,
        Class::MacroProject,
        Class::EmbeddedObjects,
        Class::WindowSettings,
        Class::UnknownParts,
        Class::DashPatterns,
        Class::FillImages,
        Class::PageLayouts,
        Class::PackageDetails,
        Class::DigitalSignatures,
        Class::ShapeData,
        Class::PageData,
        Class::StyleData,
        Class::DocumentData,
    ];

    /// The plain words of the class.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Class::LineEnds => said!("line ends"),
            Class::Gradients => said!("gradients"),
            Class::Hatches => said!("hatches"),
            Class::GlueDirections => said!("glue directions"),
            Class::LayerSettings => said!("layer settings"),
            Class::StyleNames => said!("style names"),
            Class::DocumentProperties => said!("document properties"),
            Class::Settings => said!("settings"),
            Class::MacroProject => said!("macro project"),
            Class::EmbeddedObjects => said!("embedded objects"),
            Class::WindowSettings => said!("window settings"),
            Class::UnknownParts => said!("unknown parts"),
            Class::DashPatterns => said!("dash patterns"),
            Class::FillImages => said!("fill images"),
            Class::PageLayouts => said!("page layouts"),
            Class::PackageDetails => said!("package details"),
            Class::DigitalSignatures => said!("digital signatures"),
            Class::ShapeData => said!("shape data"),
            Class::PageData => said!("page data"),
            Class::StyleData => said!("style data"),
            Class::DocumentData => said!("document data"),
        }
    }
}

impl From<Class> for usize {
    fn from(class: Class) -> usize {
        class as usize
    }
}
