//! The checks of the bytes a save made, each by itself on a file that is scanned for it, and all of them on one scan.

use super::*;

/// The file scanned for the checks of what `outs` wrote and of the page edits of `pages`, as a save scans it once for all of them.
fn scanned<'b>(
    bytes: &'b [u8],
    outs: &[(PartKind, PartOut)],
    pages: &splice::styles::pages::PagesPlan,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<ScannedMade<'b>, WriteError> {
    ScannedMade::of(bytes, false, outs, pages, limits, work)
}

/// The check of a file against its index and of the tags that a save wrote on.
pub(super) fn checked_itself(bytes: &[u8], index: &ShapeIndex, tags: &[EditedTag], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    self_check(&mut scanned(bytes, &[], &Default::default(), limits, work)?, index, tags, limits, work)
}

/// The check of the styles that a save made in `content.xml`.
pub(super) fn styles_checked(
    part: &str,
    made: &[styles::Written],
    faces: &[(String, String)],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let ask = Ask { styles: true, ..Ask::default() };
    let scan = scan_part_asking(part.as_bytes(), PartKind::Content, &ask, limits, work)?;
    check_styles(&mut ScannedPart { bytes: part.as_bytes().into(), scan }, made, faces, PartKind::Content, limits, work)
}

/// The check of the paragraphs that a save wrote.
pub(super) fn texts_checked(bytes: &[u8], outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    check_made_texts(&mut scanned(bytes, outs, &Default::default(), limits, work)?, outs, work)
}

/// The check of the attributes that a save wrote on geometry elements.
pub(super) fn kids_checked(bytes: &[u8], outs: &[(PartKind, PartOut)], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    check_made_kids(&mut scanned(bytes, outs, &Default::default(), limits, work)?, outs, limits, work)
}

/// The check of the pages that a save edited.
pub(super) fn pages_checked(bytes: &[u8], pages: &splice::styles::pages::PagesPlan, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    check_pages(&mut scanned(bytes, &[], pages, limits, work)?, pages, limits, work)
}

/// The two parts of a drawing of one custom shape with a style of its own, a paragraph and an outline.
fn content_and_styles() -> (String, String) {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
        r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0""#
    );
    let style = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid"/></style:style>"#;
    let outline = r#"<draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:enhanced-path="M 0 0 L 10 0 10 10 Z N"/>"#;
    let shape =
        format!(r#"<draw:custom-shape draw:style-name="gr1" svg:width="1cm" svg:height="1cm"><text:p>hello</text:p>{outline}</draw:custom-shape>"#);
    let content = format!(
        concat!(
            r#"<office:document-content {root}><office:automatic-styles>{style}</office:automatic-styles><office:body><office:drawing>"#,
            r#"<draw:page draw:name="p" draw:master-page-name="M0">{shape}</draw:page></office:drawing></office:body></office:document-content>"#
        ),
        root = root,
        style = style,
        shape = shape
    );
    let styles = format!(
        concat!(
            r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="10cm" "#,
            r#"fo:page-height="10cm"/></style:page-layout></office:automatic-styles><office:master-styles>"#,
            r#"<style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
        ),
        root = root
    );
    (content, styles)
}

/// The checks of the tags, the styles, the texts, the outlines and the pages of a save look at the one scan of each part, so that a page of thousands of shapes is not looked through for each of them.
#[test]
fn the_checks_of_the_file_made_scan_each_part_once() {
    let parts = content_and_styles();
    let bytes = package_of(&parts.0, &parts.1);
    let outs = || {
        let mut out = out_of(vec![(0, 1, vec![(0, "hello".to_owned())])], vec![(0, 1, vec![(Ns::Draw, "enhanced-path")])]);
        out.styles = vec![styles::Written { name: "gr1".to_owned(), family: Fam::Graphic, attrs: vec![(Ns::Draw, "fill")], prop: 0 }];
        [(PartKind::Content, out)]
    };
    let pages = splice::styles::pages::PagesPlan { new_masters: HashMap::from([(0, (0, "M0".to_owned()))]), ..Default::default() };
    let (limits, mut work, outs) = (Limits::default(), WriteWork::default(), outs());
    let mut made = ScannedMade::of(&bytes, false, &outs, &pages, &limits, &mut work).unwrap_or_else(|e| panic!("{e}"));
    let once = work.scan_bytes;
    assert_eq!(once, (parts.0.len() + parts.1.len()) as u64);
    let tag = EditedTag { kind: PartKind::Content, page: 0, ordinal: 1, ns: Ns::Svg, local: "width" };
    let index = read(&bytes, &limits).unwrap_or_else(|e| panic!("{e}")).1.index;
    check_pages(&mut made, &pages, &limits, &mut work).unwrap_or_else(|e| panic!("{e}"));
    self_check(&mut made, &index, &[tag], &limits, &mut work).unwrap_or_else(|e| panic!("{e}"));
    check_made_styles(&mut made, &outs, &limits, &mut work).unwrap_or_else(|e| panic!("{e}"));
    check_made_texts(&mut made, &outs, &mut work).unwrap_or_else(|e| panic!("{e}"));
    check_made_kids(&mut made, &outs, &limits, &mut work).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((work.scan_bytes, work.checked_paragraphs, work.checked_outlines), (once, 1, 1));
}
