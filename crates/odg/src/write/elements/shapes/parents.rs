//! The common styles the two automatic styles of a new shape name as their parents: the graphic style's parent is the style sheet of the shape's line
//! and fill links, and the paragraph style's is that of its text link. A reader takes no link from the paragraph style: what that sheet gives the words, the paragraphs say themselves
//! (`changes/file_form`).

use diacraft_doc::Sheet;

use super::{Editor, WriteError, refuse};

/// Links a file cannot say: the line and the fill are one style sheet, and the text is the same one or a style sheet the file holds as a paragraph style.
const WORDS_LINKS: &str =
    "a new shape whose links name different style sheets (the file says one parent for its line and fill, and for its text only a paragraph style's)";

/// The links of a group a file cannot say: a group names one graphic style and no paragraph style.
const WORDS_GROUP_LINKS: &str =
    "a new group on a style sheet for a part of its look alone (the file says one parent for the line, the fill and the text of a group)";

/// The `style:name` of each parent: `graphic` for the shape's graphic style and `text` for its paragraph style. `text` is none where the text is on the style sheet of the
/// line and fill, so that the reader finds it through the graphic style.
#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Parents {
    pub graphic: Option<String>,
    pub text: Option<String>,
}

impl Editor<'_, '_> {
    /// The parents of a new shape's styles, by the names the file holds the style sheets under (`Editor::style_names`), and none for the root. Links the two styles cannot say are
    /// refused in words, as is a style sheet the file cannot name (and a flat drawing has none to name: its styles are compared whole).
    pub(in crate::write) fn parents_of(&self, sheet: &Sheet) -> Result<Parents, WriteError> {
        let [line, fill, text] = [sheet.links.line, sheet.links.fill, sheet.links.text].map(|l| l.unwrap_or(0));
        if (line, fill, text) == (0, 0, 0) {
            return Ok(Parents::default());
        }
        if fill != line || (text != line && !self.paragraph_sheets.contains(&text)) {
            return refuse(WORDS_LINKS);
        }
        let name = |id: u32| match id {
            0 => Ok(None),
            id => self
                .style_names
                .get(&id)
                .cloned()
                .map(Some)
                .ok_or(WriteError::Unsupported("a new shape on a style sheet whose name the file cannot say")),
        };
        Ok(Parents { graphic: name(line)?, text: if text == line { None } else { name(text)? } })
    }

    /// The parent of the style of a new group whose three links name one style sheet, as a shape's three do: a group that follows the theme follows it when the file is opened
    /// again. None for a group on the root, which needs no style. **The style sets nothing itself**, so that no program gives the members a look by it.
    pub(in crate::write) fn parent_of_a_group(&self, sheet: &Sheet) -> Result<Option<String>, WriteError> {
        let [line, fill, text] = [sheet.links.line, sheet.links.fill, sheet.links.text].map(|l| l.unwrap_or(0));
        if line != fill || fill != text {
            return refuse(WORDS_GROUP_LINKS);
        }
        self.parents_of(sheet).map(|parents| parents.graphic)
    }
}
