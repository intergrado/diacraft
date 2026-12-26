//! The page names a save writes into `docProps/app.xml` take the prefix of the vector they stand in: a part that binds its
//! variant types to a prefix other than `vt`, or to the default namespace, still parses.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

const NS_APP: &str = "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties";
const NS_VT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes";

/// The names in `part` whose prefix no element around them declares.
fn undeclared(part: &str) -> Vec<String> {
    let root = diacraft_container::xml::parse(part.as_bytes()).unwrap();
    let mut out = Vec::new();
    let mut stack: Vec<(&El, Vec<String>)> = vec![(&root, vec!["xml".to_owned()])];
    while let Some((el, outer)) = stack.pop() {
        let mut scope = outer;
        scope.extend(el.attrs.iter().filter_map(|(name, _)| name.strip_prefix("xmlns:").map(str::to_owned)));
        let attributes = el.attrs.iter().map(|(name, _)| name).filter(|name| !name.starts_with("xmlns"));
        for name in std::iter::once(&el.name).chain(attributes) {
            if name.split_once(':').is_some_and(|(prefix, _)| !scope.iter().any(|declared| declared == prefix)) {
                out.push(name.clone());
            }
        }
        stack.extend(el.elements().map(|child| (child, scope.clone())));
    }
    out
}

/// A drawing of the pages `A` and `B` whose `app.xml` is `app`, its first page renamed `Renamed` and saved; the `app.xml` of the file saved.
fn renamed(app: &str) -> String {
    let original = VsdxBuilder::new().page(PageSpec::new(1, "A")).page(PageSpec::new(2, "B")).app(app).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    Arc::make_mut(edited.pages.get_mut(0).unwrap()).name = Arc::from("Renamed");
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    String::from_utf8(package.part("/docProps/app.xml").unwrap().to_vec()).unwrap()
}

/// An `app.xml` with the two lists, the pages `A` and `B`: the vectors and what they hold under `prefix`, each vector with `vector_declarations`.
fn app_xml(declarations: &str, prefix: &str, vector_declarations: &str) -> String {
    let p = prefix;
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Properties xmlns=\"{NS_APP}\" {declarations}><Application>Other</Application><HeadingPairs><{p}vector {vector_declarations} size=\"2\" baseType=\"variant\"><{p}variant><{p}lpstr>Pages</{p}lpstr></{p}variant><{p}variant><{p}i4>2</{p}i4></{p}variant></{p}vector></HeadingPairs><TitlesOfParts><{p}vector {vector_declarations} size=\"2\" baseType=\"lpstr\"><{p}lpstr>A</{p}lpstr><{p}lpstr>B</{p}lpstr></{p}vector></TitlesOfParts></Properties>"
    )
}

fn assert_renamed(part: &str, title: &str) {
    assert_eq!(undeclared(part), Vec::<String>::new(), "{part}");
    assert_eq!(part.matches(">Renamed<").count(), 1, "{part}");
    assert!(part.contains(title), "{part}");
}

#[test]
fn a_renamed_page_is_written_under_the_prefix_the_part_binds_its_variant_types_to() {
    let part = renamed(&app_xml(&format!("xmlns:v=\"{NS_VT}\""), "v:", ""));
    assert_renamed(&part, "<v:lpstr>Renamed</v:lpstr>");
}

#[test]
fn a_renamed_page_is_written_with_no_prefix_in_a_vector_of_the_default_namespace() {
    let part = renamed(&app_xml("", "", &format!("xmlns=\"{NS_VT}\"")));
    assert_renamed(&part, "<lpstr>Renamed</lpstr>");
}
