//! **Words that another program hid** (`TextPart::Hidden`): what a save into a file that has no hidden text says of them (`docs/commands/file.md`).

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeList, Text, TextPart};

use crate::draw::hidden_letters::empty_rows;

/// The file a save writes, as far as hidden words go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// DiaCraft's data in a `.vsdx` file carries them.
    Vsdx,
    /// A `.drawio` file has no hidden text; it holds only the letters of a draw.io label that draw nothing.
    Drawio,
}

/// How many hidden words the shapes of the pages and the masters of `doc` hold that a file of `target` does not hold, and how many shapes hold any. A word is a run of characters that are not white
/// space. A `.drawio` file holds those of a draw.io label: the letters of a row that draws nothing ([`empty_rows`]), at no size or in a clear colour.
fn counted(doc: &Document, target: Target) -> (usize, usize) {
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    let held = lists.flat_map(ShapeList::walk).map(|(shape, _)| {
        let written = if target == Target::Drawio { empty_rows(shape) } else { HashSet::new() };
        words_of(shape.text.as_deref(), &written)
    });
    held.filter(|words| *words > 0).fold((0, 0), |(all, shapes), words| (all + words, shapes + 1))
}

/// The hidden words of one text, those on a row of `written` left out.
fn words_of(text: Option<&Text>, written: &HashSet<u32>) -> usize {
    let parts = text.into_iter().flat_map(|text| text.parts.iter());
    let mut row = 0;
    parts
        .map(|part| match part {
            TextPart::Cp(ix) => {
                row = *ix;
                0
            }
            TextPart::Hidden(words) if !written.contains(&row) => words.split_whitespace().count(),
            _ => 0,
        })
        .sum()
}

/// The warning of a save of `doc` into a file of `target`; `None` when no shape holds hidden words.
pub(crate) fn warning(doc: &Document, target: Target) -> Option<String> {
    let (words, shapes) = counted(doc, target);
    if words == 0 {
        return None;
    }
    let one = words == 1;
    let what = format!(
        "{words} {} that another program hid, in {shapes} {}",
        if one { "word" } else { "words" },
        if shapes == 1 { "shape" } else { "shapes" }
    );
    let (them, are) = if one { ("it", "is") } else { ("them", "are") };
    Some(match target {
        Target::Vsdx => format!(
            "{what}: a .vsdx file has no hidden text, so other programs do not see {them}. DiaCraft's data in the file keeps {them}, and the drawing keeps {them}"
        ),
        Target::Drawio => format!(
            "{what}, {are} left out of the .drawio file, which has no hidden text. The drawing keeps {them}, and a save as .diacraft or .odg writes {them}"
        ),
    })
}
