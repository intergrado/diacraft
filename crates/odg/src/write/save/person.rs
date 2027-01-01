//! What a person is told of a refused save: the words for each kind of cause, and the kind of each technical sentence.
//!
//! All words a person can get stand here, each marked with [`said!`] so that it has a row of the words to translate (the sentences after them are in `write_error`). The technical sentence stays in the error, for the log. `refusal_words.tsv` names the kind of each
//! technical sentence; a sentence it lacks is [`Say::FileForm`].

use std::sync::LazyLock;

use diacraft_container::Work;
use diacraft_container::inflate::{self, Limits};
use diacraft_doc::said;

use crate::write::bookkeeping::meta::WORDS_FLAT_META;

/// Declares [`Say`], the list of all its kinds and the name of each in the table, so that no kind is left out of any of the three.
macro_rules! every_kind {
    ($($kind:ident $name:literal,)*) => {
        /// The kind of a refusal's cause, as a person meets it.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Say {
            $($kind,)*
        }

        impl Say {
            /// Every kind.
            pub const ALL: &'static [Say] = &[$(Say::$kind,)*];

            /// The kind's name in the table of technical sentences.
            const fn name(self) -> &'static str {
                match self {
                    $(Say::$kind => $name,)*
                }
            }
        }
    };
}

/// `refusal_words.tsv`, deflated by `build.rs`.
static PACK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/refusal-words.bin"));

/// The name of the kind of each technical sentence of a refusal, a row each: read from its pack when the first save is refused.
static TABLE: LazyLock<String> = LazyLock::new(|| {
    let limits = Limits { max_out: MAX_TABLE_BYTES, ratio: None };
    let text = inflate::raw(PACK, &limits, &mut Work::default()).unwrap_or_default();
    String::from_utf8(text).unwrap_or_default()
});

/// The most bytes the table is read to: it is about 28 KB.
const MAX_TABLE_BYTES: u64 = 1024 * 1024;

/// How the technical sentence of a change of the document's own fields starts, before the name of what was changed and a bracket.
const OWN_FIELDS: &str = "a change of the document's own fields (";

every_kind! {
    TextMark "TEXT-MARK",
    TextField "TEXT-FIELD",
    TextList "TEXT-LIST",
    TextBullet "TEXT-BULLET",
    TextFont "TEXT-FONT",
    TextCell "TEXT-CELL",
    TextSize "TEXT-SIZE",
    TextPlace "TEXT-PLACE",
    Character "CHARACTER",
    OutlineRows "OUTLINE-ROWS",
    OutlineHidden "OUTLINE-HIDDEN",
    OutlineKind "OUTLINE-KIND",
    Frame "FRAME",
    Mirror "MIRROR",
    Look "LOOK",
    GlueTurn "GLUE-TURN",
    GlueLine "GLUE-LINE",
    GlueEnd "GLUE-END",
    GluePoint "GLUE-POINT",
    Group "GROUP",
    GroupMade "GROUP-MADE",
    Order "ORDER",
    Page "PAGE",
    PageName "PAGE-NAME",
    Background "BACKGROUND",
    Style "STYLE",
    Picture "PICTURE",
    PictureWords "PICTURE-WORDS",
    PictureBroken "PICTURE-BROKEN",
    Kept "KEPT",
    Flat "FLAT",
    FileForm "FILE-FORM",
    Kind "KIND",
    Room "ROOM",
    Nested "NESTED",
    Own "OWN",
}

impl Say {
    /// The words a person gets. They follow "the drawing could not be saved: " and end with no full stop.
    pub const fn words(self) -> &'static str {
        match self {
            Say::TextMark => said!("a changed line of text holds something DiaCraft cannot keep there, such as a change mark or an index entry"),
            Say::TextField => said!("a text format starts or ends inside a field. Format the whole field"),
            Say::TextList => said!(
                "a line was added to a list or taken out of it in a way this file cannot follow, for example beside an item that holds several paragraphs or another list"
            ),
            Say::TextBullet => said!("a bullet has more than one character"),
            Say::TextFont => said!("a text or a bullet has a font with no usable name. Choose the font again by its name"),
            Say::TextCell => said!("a text has a format that an OpenDocument drawing has no place for, such as a tab stop for a part of the text"),
            Say::TextSize => said!("one shape holds more text than a file can take"),
            Say::TextPlace => {
                said!(
                    "words were typed on a shape that holds none in this file, such as a 3-D shape, a form control or a picture with words of its own. Put them in a text box beside it"
                )
            }
            Say::Character => said!("a text or a name holds a control character. Type it again without it"),
            Say::OutlineRows => said!("an outline holds a line or a curve that an OpenDocument drawing has no form for"),
            Say::OutlineHidden => said!("a part of an outline is hidden, or has no line or no fill of its own"),
            Say::OutlineKind => {
                said!("the outline of a rectangle, an ellipse, a polygon or a drawn line was changed in a way its form in this file cannot follow")
            }
            Say::Frame => said!("a shape has a size, a place or a turn that is no number"),
            Say::Mirror => said!("a shape was flipped or turned that cannot be flipped or turned in this file"),
            Say::Look => said!("a fill, a line or a shadow has a setting that an OpenDocument drawing has no place for"),
            Say::GlueTurn => {
                said!(
                    "a shape was turned while a connector is glued to one of its connection points. Unglue the connector, turn the shape, and glue it again"
                )
            }
            Say::GlueLine => {
                said!(
                    "a dimension line was glued to a shape. In an OpenDocument drawing only a line or a connector holds on to a shape: take the dimension line off it"
                )
            }
            Say::GlueEnd => said!("the end of a connector is glued in a way this file has no place for"),
            Say::GluePoint => {
                said!(
                    "a connector is glued to a connection point that its shape does not have. Pull the end of the connector off the shape, and glue it again"
                )
            }
            Say::Group => said!("a group was changed in a way this file cannot follow: its master, its pin, or its text while it has no size"),
            Say::GroupMade => said!("a shape of the file was made into a group"),
            Say::Order => said!("the drawing order was changed on a page where two shapes have the same place in the order"),
            Say::Page => said!("a page was added, moved, renamed or taken out in a way this file cannot follow"),
            Say::PageName => said!("two pages have the same name. Rename one of them"),
            Say::Background => said!("a background page was changed in a way this file cannot follow"),
            Say::Style => said!("a style of the drawing was changed in a way this file cannot follow"),
            Say::Picture => said!("a picture is in a format an OpenDocument drawing does not take, or is too large. Insert it as a PNG or a JPEG"),
            Say::PictureWords => {
                said!("a picture was changed that has words of another program in it, and they would be lost. Put the new picture beside it")
            }
            Say::PictureBroken => {
                said!(
                    "the file names a picture that is not in it, and a new picture cannot be added beside it. Delete the empty picture, save, and then insert the new one"
                )
            }
            Say::Kept => said!("the drawing holds data from the file it came from that cannot be written again"),
            Say::Flat => {
                said!(
                    "a flat file (.fodg) has no place for something this drawing holds, such as an embedded object, a font or a change of its pages. Save it as an .odg"
                )
            }
            Say::FileForm => said!("this file is written in a way that DiaCraft cannot add the change to"),
            Say::Kind => said!("this file cannot say that it is another kind of document"),
            Say::Room => said!("the drawing is larger than a save can take"),
            Say::Nested => said!("groups lie inside each other too many times for an ODG file. Ungroup some of them"),
            Say::Own => said!("DiaCraft could not match the drawing with its file. This is a fault in DiaCraft, please report it"),
        }
    }

    /// The kind of the technical sentence `what`, as the table has it.
    pub(crate) fn of(what: &str) -> Say {
        let name = TABLE.lines().filter_map(|row| row.split_once('\t')).find_map(|(name, sentence)| (sentence == what).then_some(name));
        name.and_then(|name| Say::ALL.iter().copied().find(|say| say.name() == name)).unwrap_or(Say::FileForm)
    }

    /// What was changed, where the technical sentence `what` is of something of the whole drawing that a flat file has no place for: a master, a theme, the color
    /// table, the drawing's own cells, Snap & Glue, a style sheet, or the title and the properties of a file that holds them in a form of its own. `None` for every other sentence.
    pub(crate) fn changed_in_a_flat_file(what: &str) -> Option<&str> {
        if Say::of(what) != Say::Flat {
            return None;
        }
        if what == WORDS_FLAT_META {
            return Some("the title or the properties");
        }
        what.strip_prefix(OWN_FIELDS).and_then(|rest| rest.strip_suffix(')'))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/person/tests.rs"]
mod tests;
