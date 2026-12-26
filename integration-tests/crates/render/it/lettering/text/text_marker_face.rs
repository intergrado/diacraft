//! A `Font` that is the theme marker where no theme answers is the root style's face: `TEXTWIDTH` measures in
//! the face the text is drawn in.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{CellAddr, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::Renderer;

use crate::lettering::text::text_font_zero::Runs;
use crate::support::*;

/// The default face at 500 units, and the root style's at 400.
fn faces() -> FontDb {
    let mut db = FontDb::empty();
    for (family, advance) in [("Carlito", 500), ("Other Face", 400)] {
        assert_eq!(db.add_font_data(SynthFont::new(family).ascii(advance).build()).added, 1, "{family}");
    }
    db
}

/// The five scheme cells name a theme and the document holds no theme part; the run's three faces are the marker, and the root style's `Font` is `Other Face`.
/// Four letters of half an inch of type are 0.8 inch in that face, the space its end measures as 0.2 more.
#[test]
fn a_marker_no_theme_answers_is_measured_in_the_root_styles_face_and_drawn_in_it() {
    let face =
        |shape: diacraft_testkit::build::ShapeBuilder, name: &str| shape.row_formula("Character", None, RowKey::Ix(0), name, "THEMEVAL()", "Themed");
    let schemes = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];
    let shape = schemes.iter().fold(rect(1, 0.5, 0.5, 3.0, 1.0), |s, n| s.cell(n, "40"));
    let shape = face(face(face(shape, "Font"), "AsianFont"), "ComplexScriptFont")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.5")
        .row_formula("User", None, RowKey::name("Wide"), "Value", "TEXTWIDTH(TheText)", "0")
        .text("AAAA");
    let doc = base()
        .root(|r| {
            ["Font", "AsianFont", "ComplexScriptFont"].iter().fold(r, |r, name| r.row_cell("Character", None, RowKey::Ix(0), name, "Other Face"))
        })
        .page(1, page(4.0, 4.0).shape(shape))
        .build();
    let wide = CellAddr::in_row("User", None, RowKey::name("Wide"), "Value");
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), wide);
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(Fonts::new(faces())), ..EvalOptions::default() }, Budget::default());
    let Value::Number(width) = Evaluator::new(&doc, &mut ctx).evaluate(&at) else { panic!("the measure gives no number") };
    assert!((width.stored - 1.00005).abs() < 1e-6, "0.8 inch and the end's space in `Other Face`, not {}", width.stored);
    let mut drawn = Runs::default();
    Renderer::with_fonts(faces()).draw_onto(&doc, 1, &mut drawn);
    assert!(!drawn.0.is_empty() && drawn.0.iter().all(|(family, _)| family == "Other Face"), "{:?}", drawn.0);
    let (first, last) = (drawn.1.first().copied().unwrap_or_default(), drawn.1.last().copied().unwrap_or_default());
    assert!((last - first - 3.0 * 0.4 * 0.5).abs() < 1e-6, "the letters stand by the advance of `Other Face`: {:?}", drawn.1);
}
