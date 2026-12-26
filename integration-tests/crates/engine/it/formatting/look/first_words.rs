//! `shape.formatting` answers with the format of the first words, which is row 0 where no marker stands before them (`docs/commands/format.md`), and not that of the first marker behind them.

use diacraft_doc::{Document, RowKey, TextPart};
use diacraft_engine::formatting::{Align, look_of};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

/// A box with the text `parts`: row 0 is 12 pt and at the left, and row 1 is 24 pt, bold, raised and at the right.
fn doc_with(parts: Vec<TextPart>) -> Document {
    let shape = ShapeBuilder::new(1).cell("Width", "4").cell("Height", "1").text_parts(parts);
    let row = |shape: ShapeBuilder, section: &str, ix: u32, name: &str, value: &str| shape.row_cell(section, None, RowKey::Ix(ix), name, value);
    let shape = row(shape, "Character", 0, "Size", &(12.0 / 72.0).to_string());
    let shape = row(shape, "Character", 1, "Size", &(24.0 / 72.0).to_string());
    let shape = row(row(shape, "Character", 1, "Style", "1"), "Character", 1, "Pos", "1");
    let shape = row(row(shape, "Paragraph", 0, "HorzAlign", "0"), "Paragraph", 1, "HorzAlign", "2");
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(text.into())
}

#[test]
fn the_look_of_a_text_is_that_of_its_first_words() {
    let texts = [
        (vec![chars("12m/run=4"), TextPart::Cp(1), chars("b\n"), TextPart::Pp(1), chars("c")], (12.0, false, Align::Left)),
        (vec![TextPart::Cp(0), TextPart::Pp(0), chars("12m"), TextPart::Cp(1), TextPart::Pp(1), chars("b")], (12.0, false, Align::Left)),
        (vec![TextPart::Cp(1), TextPart::Pp(1), chars("12m\n"), TextPart::Cp(0), TextPart::Pp(0), chars("b")], (24.0, true, Align::Right)),
        (vec![TextPart::Cp(1), TextPart::Pp(1)], (24.0, true, Align::Right)),
    ];
    for (parts, (size, bold, align)) in texts {
        let look = look_of(&doc_with(parts.clone()), 1, &[1]).unwrap().remove(0);
        assert!((look.size - size).abs() < 1e-6, "{parts:?}: {} pt", look.size);
        assert_eq!((look.bold, look.align), (bold, align), "{parts:?}");
    }
}
