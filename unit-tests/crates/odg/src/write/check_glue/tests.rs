use super::*;
use crate::write::tests::{out_of, package_of};
use crate::write::{GluedBack, WriteOptions};

/// The elements of the page, by their ordinals after a save: the two shapes and the connector.
const A: u32 = 1;
const B: u32 = 2;
const LINE: u32 = 3;

/// A shape, by its ordinal, and the part of it that an end is glued to.
type On = Option<(u32, u32)>;

/// A drawing whose connector is glued at its end to the left side of the shape B, which is the row 1 of its points, and at its begin to nothing.
fn package() -> Vec<u8> {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
        r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#
    );
    let rect = |id: &str, x: u32| format!(r#"<draw:rect xml:id="{id}" svg:x="{x}cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/>"#);
    let line = r#"<draw:connector draw:type="line" draw:end-shape="b" draw:end-glue-point="3" svg:x1="6cm" svg:y1="4cm" svg:x2="12cm" svg:y2="4cm" svg:d="M6000 4000L12000 4000" svg:viewBox="0 0 6001 1"/>"#;
    let content = format!(
        r#"<office:document-content {root}><office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="M0">{}{}{line}</draw:page></office:drawing></office:body></office:document-content>"#,
        rect("a", 1),
        rect("b", 12)
    );
    let styles = format!(
        r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="20cm" fo:page-height="20cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
    );
    package_of(&content, &styles)
}

/// What the check says of the file when the save has the connector's end glued to `to`, or let go with formulas that name `by_formula`: whether it refuses the file at once, and else whether the save may
/// end with it.
fn checked(bytes: &[u8], (to, by_formula): (On, On), mut work: WriteWork) -> (bool, bool) {
    let mut out = out_of(Vec::new(), Vec::new());
    out.glued = vec![GluedBack { page_at: 0, connector: LINE, start: false, to, by_formula }];
    let limits = Limits::default();
    match check_glue(&mut MadeFile::of(bytes), &[(PartKind::Content, out)], &limits, &mut work) {
        Err(refused) => {
            assert!(matches!(&refused, WriteError::SelfCheck(words) if words.contains("is not read back glued as the model has it")), "{refused:?}");
            (true, false)
        }
        Ok(()) => {
            let made = crate::write_with(&Document::new_blank(), None, &WriteOptions::default());
            (false, settled(Box::new(made.unwrap()), &work).is_ok())
        }
    }
}

/// The work of a save that moves the places of the page's shapes, or not.
fn work(moves: bool, model_path: bool) -> WriteWork {
    WriteWork { model_path, moved_pages: if moves { [0].into() } else { [].into() }, ..WriteWork::default() }
}

/// **A glue that reads back as another is refused**: at once where the numbers of the shapes are the last ones, and at the end of the save where the file may be written again with others.
#[test]
fn a_file_with_another_glue_is_never_what_a_save_ends_with() {
    let bytes = package();
    let on = |shape: u32, row: u32| Some((shape, 100 + row));
    let wrong = [
        ("another shape", on(A, 1), None),
        ("another point", on(B, 3), None),
        ("the whole of the shape", Some((B, 3)), None),
        ("let go", None, None),
        ("let go, with formulas that name another shape", None, on(A, 1)),
        ("let go, with formulas that name another point", None, on(B, 3)),
        ("glued to another shape, whatever its formulas name", on(A, 1), on(B, 1)),
    ];
    for (what, to, by_formula) in wrong {
        assert_eq!(checked(&bytes, (to, by_formula), work(false, false)), (true, false), "{what}: every shape has its place");
        assert_eq!(checked(&bytes, (to, by_formula), work(true, false)), (false, false), "{what}: the places move");
        assert_eq!(checked(&bytes, (to, by_formula), work(true, true)), (true, false), "{what}: the model writer numbers each shape itself");
    }
}

/// The glue as the save has it, by the connector's element or by the formulas of an end that no element glues.
#[test]
fn a_file_with_the_glue_of_the_model_is_what_a_save_ends_with() {
    let bytes = package();
    for (to, by_formula) in [(Some((B, 101)), None), (None, Some((B, 101)))] {
        for moves in [false, true] {
            assert_eq!(checked(&bytes, (to, by_formula), work(moves, false)), (false, true), "{to:?} {by_formula:?}, places move: {moves}");
        }
    }
}
