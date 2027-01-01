//! The classes of difference the check after a save names.
//!
//! A class has a **stable id** (what a program reads in the save result's `checked` field), **words** for a person, and a count of the **items** that differ, in the unit the class names
//! (a shape, a paragraph, a picture, a formula). The ids and the words are the vocabulary of the check, and this table is the one place they are written.

use crate::import::of_count;
use crate::{counted, said};

/// Every class, in the order the check lists them.
pub const ALL: [Class; 26] = [
    Class::Pages,
    Class::Shapes,
    Class::ShapeNumbers,
    Class::Geometry,
    Class::Text,
    Class::TextFormatting,
    Class::Pictures,
    Class::Objects,
    Class::Macros,
    Class::Fonts,
    Class::LineEnds,
    Class::Gradients,
    Class::StyleContent,
    Class::StyleSheets,
    Class::Masters,
    Class::Layers,
    Class::Connections,
    Class::Formulas,
    Class::Hyperlinks,
    Class::Fields,
    Class::UserCells,
    Class::ShapeAttributes,
    Class::Properties,
    Class::Comments,
    Class::DataSets,
    Class::KeptData,
];

/// A class of difference between the drawing a model writer was given and the drawing the file it wrote reads back as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    /// Pages missing, added, renamed, resized or turned into background pages.
    Pages,
    /// Shapes missing, added or of another kind.
    Shapes,
    /// Shapes that have another number (`ID`) in the file, so that a reference by number may name another shape.
    ShapeNumbers,
    /// The position, size and outline of shapes.
    Geometry,
    /// The characters of a text, paragraph by paragraph.
    Text,
    /// The formatting of a text: characters, paragraphs, tabs, the text block.
    TextFormatting,
    /// Pictures (a frame's image, a bitmap fill's bytes).
    Pictures,
    /// Embedded objects.
    Objects,
    /// The macro project.
    Macros,
    /// Font faces.
    Fonts,
    /// Line ends (markers, arrows).
    LineEnds,
    /// Gradients.
    Gradients,
    /// The rest of the look: fills, lines, shadows, hatches, dashes, themes.
    StyleContent,
    /// Style sheets: missing, renamed or based on another.
    StyleSheets,
    /// Masters, master pages and layouts, and the shapes that are instances of a master.
    Masters,
    /// The layer set and what is on each layer.
    Layers,
    /// Connections: the ends a connector is glued to, and glue points.
    Connections,
    /// Formulas that do not come back as formulas: the value may be the same.
    Formulas,
    /// Hyperlinks.
    Hyperlinks,
    /// Fields in a text.
    Fields,
    /// User cells and shape data.
    UserCells,
    /// Any other cell of a shape, page, master or style sheet whose value is not the same.
    ShapeAttributes,
    /// The document's properties: title, author, keywords, custom properties.
    Properties,
    /// Comments: their authors, text, dates, replies, Done marks and the shapes and pages they are on.
    Comments,
    /// The data sets: their names, columns, rows and the links of rows to shapes.
    DataSets,
    /// Data kept beside the cells (attributes, elements and parts a format has no cell for) that does not come back as it was.
    KeptData,
}

impl Class {
    /// The bit of the class in a set of classes.
    pub(crate) const fn bit(self) -> u32 {
        1 << (self as u8)
    }

    /// The stable id a program reads: lower case, words joined by hyphens.
    pub const fn id(self) -> &'static str {
        match self {
            Class::Pages => "pages",
            Class::Shapes => "shapes",
            Class::ShapeNumbers => "shape-numbers",
            Class::Geometry => "geometry",
            Class::Text => "text",
            Class::TextFormatting => "text-formatting",
            Class::Pictures => "pictures",
            Class::Objects => "objects",
            Class::Macros => "macro-project",
            Class::Fonts => "fonts",
            Class::LineEnds => "line-ends",
            Class::Gradients => "gradients",
            Class::StyleContent => "style-content",
            Class::StyleSheets => "style-sheets",
            Class::Masters => "masters",
            Class::Layers => "layers",
            Class::Connections => "connections",
            Class::Formulas => "formulas",
            Class::Hyperlinks => "hyperlinks",
            Class::Fields => "fields",
            Class::UserCells => "user-cells",
            Class::ShapeAttributes => "shape-attributes",
            Class::Properties => "properties",
            Class::Comments => "comments",
            Class::DataSets => "data-sets",
            Class::KeptData => "kept-data",
        }
    }

    /// The class an id names.
    pub fn of_id(id: &str) -> Option<Class> {
        ALL.into_iter().find(|class| class.id() == id)
    }

    /// The words that name the class, as the card lists it.
    pub const fn label(self) -> &'static str {
        match self {
            Class::Pages => said!("pages"),
            Class::Shapes => said!("shapes"),
            Class::ShapeNumbers => said!("shape numbers"),
            Class::Geometry => said!("geometry"),
            Class::Text => said!("text"),
            Class::TextFormatting => said!("text formatting"),
            Class::Pictures => said!("pictures"),
            Class::Objects => said!("embedded objects"),
            Class::Macros => said!("macro project"),
            Class::Fonts => said!("fonts"),
            Class::LineEnds => said!("line ends"),
            Class::Gradients => said!("gradients"),
            Class::StyleContent => said!("style content (fills, lines, shadows, hatches, dashes, themes)"),
            Class::StyleSheets => said!("style sheets"),
            Class::Masters => said!("masters, master pages and layouts"),
            Class::Layers => said!("layers"),
            Class::Connections => said!("connections and glue"),
            Class::Formulas => said!("formulas"),
            Class::Hyperlinks => said!("hyperlinks"),
            Class::Fields => said!("fields"),
            Class::UserCells => said!("user cells and shape data"),
            Class::ShapeAttributes => said!("other shape attributes"),
            Class::Properties => said!("document properties"),
            Class::Comments => said!("comments"),
            Class::DataSets => said!("data sets"),
            Class::KeptData => said!("data kept beside the cells"),
        }
    }

    /// The sentence of a count of the class, for one and for many, with `{n}` the count: what it counts and what is true of them.
    const fn items(self) -> (&'static str, &'static str) {
        match self {
            Class::Pages => counted!("{n} page differs", "{n} pages differ"),
            Class::Shapes => counted!(
                "{n} shape is missing, added, of another kind or in another order",
                "{n} shapes are missing, added, of another kind or in another order"
            ),
            Class::ShapeNumbers => counted!("{n} shape has another number", "{n} shapes have another number"),
            Class::Geometry => counted!("{n} shape differs in position, size or outline", "{n} shapes differ in position, size or outline"),
            Class::Text => counted!("{n} paragraph differs", "{n} paragraphs differ"),
            Class::TextFormatting => counted!("{n} shape differs in the formatting of its text", "{n} shapes differ in the formatting of their text"),
            Class::Pictures => counted!("{n} picture is missing or differs", "{n} pictures are missing or differ"),
            Class::Objects => counted!("{n} object is missing or differs", "{n} objects are missing or differ"),
            Class::Macros => counted!("{n} part is missing or differs", "{n} parts are missing or differ"),
            Class::Fonts => counted!("{n} font is missing", "{n} fonts are missing"),
            Class::LineEnds => counted!("{n} line end differs", "{n} line ends differ"),
            Class::Gradients => counted!("{n} gradient differs", "{n} gradients differ"),
            Class::StyleContent => counted!("{n} item differs", "{n} items differ"),
            Class::StyleSheets => counted!("{n} style sheet is missing or differs", "{n} style sheets are missing or differ"),
            Class::Masters => counted!("{n} item differs", "{n} items differ"),
            Class::Layers => counted!("{n} layer differs", "{n} layers differ"),
            Class::Connections => counted!("{n} connection differs", "{n} connections differ"),
            Class::Formulas => counted!("{n} formula is lost", "{n} formulas are lost"),
            Class::Hyperlinks => counted!("{n} hyperlink differs", "{n} hyperlinks differ"),
            Class::Fields => counted!("{n} field differs", "{n} fields differ"),
            Class::UserCells => counted!("{n} row differs", "{n} rows differ"),
            Class::ShapeAttributes => counted!("{n} shape differs", "{n} shapes differ"),
            Class::Properties => counted!("{n} property differs", "{n} properties differ"),
            Class::Comments => counted!("{n} comment is missing or differs", "{n} comments are missing or differ"),
            Class::DataSets => counted!("{n} data set is missing or differs", "{n} data sets are missing or differ"),
            Class::KeptData => counted!("{n} item differs", "{n} items differ"),
        }
    }

    /// The class in words with its count: `3 pictures are missing or differ`.
    pub fn words(self, count: u64) -> String {
        of_count(self.items(), count)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/check/class/tests.rs"]
mod tests;
