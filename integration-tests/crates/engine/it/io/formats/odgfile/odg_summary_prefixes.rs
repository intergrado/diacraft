//! An `.odg` saves whatever prefixes its file gives the namespaces DiaCraft writes names in: a prefix the file binds to something else stays the file's,
//! and DiaCraft's names take another.

use diacraft_container::zip::{ArchiveWriter, Method};
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir, Drawing, package, part_of};

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const META: &str = "urn:oasis:names:tc:opendocument:xmlns:meta:1.0";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
const DIACRAFT: &str = "urn:app.diacraft:extension";
const CONFIG: &str = "urn:oasis:names:tc:opendocument:xmlns:config:1.0";

/// The root declarations of a `meta.xml` that binds the usual prefixes to the usual namespaces, and `more`.
fn usual(more: &str) -> String {
    format!(r#"xmlns:office="{OFFICE}" xmlns:meta="{META}" xmlns:dc="{DC}" {more}"#)
}

/// `meta.xml` whose root declares `declarations` and whose holder has `fields` after the generator.
fn meta_xml(declarations: &str, fields: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-meta {declarations} office:version=\"1.3\"><office:meta><meta:generator>TestWriter/1</meta:generator>{fields}</office:meta></office:document-meta>"
    )
}

/// A package of one empty page whose `meta.xml` is `meta`.
fn with_meta(meta: &str) -> Vec<u8> {
    let page = Drawing::new().page("");
    let files = vec![
        ("content.xml".to_owned(), page.content_xml().into_bytes()),
        ("styles.xml".to_owned(), page.styles_xml().into_bytes()),
        ("meta.xml".to_owned(), meta.as_bytes().to_vec()),
    ];
    package(DRAWING, files)
}

/// The properties of the drawing at `path`, as a session of its own reads them.
fn read_back(path: &str) -> Value {
    run(&mut opened(path), "document.properties", json!({}))
}

/// The drawing `name` of `dir` saved as a `.diacraft` drawing, opened, given `properties` and saved as an `.odg`, which writes the whole package from
/// the model. Gives the `.odg`'s name.
fn through_native(dir: &Dir, name: &str, properties: Value) -> &'static str {
    run(&mut opened(&dir.path(name)), "file.save_as", json!({ "path": dir.path("held.diacraft") }));
    let mut held = opened(&dir.path("held.diacraft"));
    run(&mut held, "document.set_properties", properties);
    run(&mut held, "file.save_as", json!({ "path": dir.path("out.odg") }));
    "out.odg"
}

#[test]
fn a_manager_saves_into_a_file_that_uses_the_prefix_dia_for_something_else() {
    let dir = Dir::new();
    let meta = meta_xml(&usual(r#"xmlns:dia="urn:other""#), r#"<dia:note dia:kind="mine">kept words</dia:note>"#);
    let path = dir.write("a.odg", &with_meta(&meta));
    let mut s = opened(&path);
    run(&mut s, "document.set_properties", json!({"manager": "M. Lead"}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(read_back(&path)["manager"], "M. Lead");
    let written = part_of(&dir.read("a.odg"), "meta.xml");
    assert!(written.contains(r#"xmlns:dia="urn:other""#), "{written}");
    assert!(written.contains(r#"<dia:note dia:kind="mine">kept words</dia:note>"#), "{written}");
    assert!(written.contains(&format!(r#"xmlns:dia1="{DIACRAFT}""#)), "{written}");
    assert!(written.contains(r#"dia1:summary-property="manager""#), "{written}");
}

/// The flat drawing's one root binds the prefix, so DiaCraft's own is declared there under another one.
#[test]
fn a_manager_saves_into_a_flat_file_that_uses_the_prefix_dia_for_something_else() {
    let dir = Dir::new();
    let flat = Drawing::new().page("").meta(r#"<dia:note dia:kind="mine">kept words</dia:note>"#).flat_xml(DRAWING);
    let flat = flat.replacen("<office:document ", r#"<office:document xmlns:dia="urn:other" "#, 1);
    let path = dir.write("a.fodg", flat.as_bytes());
    let mut s = opened(&path);
    run(&mut s, "document.set_properties", json!({"manager": "M. Lead"}));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!((&saved["warnings"], &saved["dirty"]), (&json!([]), &json!(false)), "{saved}");
    assert_eq!(read_back(&path)["manager"], "M. Lead");
    let written = String::from_utf8(dir.read("a.fodg")).unwrap();
    assert!(written.contains(r#"xmlns:dia="urn:other""#), "{written}");
    assert!(written.contains(r#"<dia:note dia:kind="mine">kept words</dia:note>"#), "{written}");
    assert!(written.contains(&format!(r#"xmlns:dia1="{DIACRAFT}""#)), "{written}");
    assert!(written.contains(r#"dia1:summary-property="manager""#), "{written}");
}

#[test]
fn a_save_from_the_model_takes_the_next_free_prefix_when_dia_and_dia1_are_both_taken() {
    let dir = Dir::new();
    let meta = meta_xml(&usual(r#"xmlns:dia="urn:other" xmlns:dia1="urn:third""#), "<dia:note>one</dia:note><dia1:note>two</dia1:note>");
    dir.write("a.odg", &with_meta(&meta));
    let out = through_native(&dir, "a.odg", json!({"company": "Local Works", "category": "Plans"}));
    let back = read_back(&dir.path(out));
    assert_eq!((&back["company"], &back["category"]), (&json!("Local Works"), &json!("Plans")));
    let written = part_of(&dir.read(out), "meta.xml");
    assert!(written.contains("<dia:note>one</dia:note>") && written.contains("<dia1:note>two</dia1:note>"), "{written}");
    assert!(written.contains(&format!(r#"xmlns:dia2="{DIACRAFT}""#)), "{written}");
    assert!(written.contains(r#"dia2:summary-property="company""#), "{written}");
}

#[test]
fn a_title_saves_into_a_file_that_uses_the_prefix_dc_for_something_else() {
    let dir = Dir::new();
    let meta = meta_xml(&format!(r#"xmlns:office="{OFFICE}" xmlns:meta="{META}" xmlns:dc="urn:other""#), "<dc:thing>kept</dc:thing>");
    let path = dir.write("a.odg", &with_meta(&meta));
    let properties = json!({"title": "Road plan", "author": "A. Planner"});
    let out = through_native(&dir, "a.odg", properties.clone());
    let mut s = opened(&path);
    run(&mut s, "document.set_properties", properties);
    run(&mut s, "file.save", json!({}));
    for name in ["a.odg", out] {
        let back = read_back(&dir.path(name));
        assert_eq!((&back["title"], &back["author"]), (&json!("Road plan"), &json!("A. Planner")), "{name}");
        let written = part_of(&dir.read(name), "meta.xml");
        assert!(written.contains(r#"xmlns:dc="urn:other""#) && written.contains("<dc:thing>kept</dc:thing>"), "{name}: {written}");
        assert!(written.contains(&format!(r#"xmlns:dc1="{DC}""#)) && written.contains("<dc1:title>Road plan</dc1:title>"), "{name}: {written}");
    }
}

/// The names of the root and the holder take the prefix the file binds to the namespace, as the generator, the fields and the properties do.
#[test]
fn a_file_that_binds_office_and_meta_to_prefixes_of_its_own_keeps_them() {
    let dir = Dir::new();
    let meta = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<o:document-meta xmlns:o=\"{OFFICE}\" xmlns:office=\"urn:other\" xmlns:m=\"{META}\" xmlns:meta=\"urn:another\" o:version=\"1.3\"><o:meta><m:generator>TestWriter/1</m:generator><office:thing>a</office:thing><meta:thing>b</meta:thing></o:meta></o:document-meta>"
    );
    let path = dir.write("a.odg", &with_meta(&meta));
    let properties = json!({"company": "Local Works", "custom": [{"name": "Checked", "type": "yes_no", "value": "true"}]});
    let out = through_native(&dir, "a.odg", properties.clone());
    let mut s = opened(&path);
    run(&mut s, "document.set_properties", properties);
    run(&mut s, "file.save", json!({}));
    for name in ["a.odg", out] {
        let back = read_back(&dir.path(name));
        assert_eq!(back["company"], "Local Works", "{name}");
        assert_eq!((&back["custom"][0]["name"], &back["custom"][0]["value"]), (&json!("Checked"), &json!("true")), "{name}");
        let written = part_of(&dir.read(name), "meta.xml");
        assert!(written.contains("<office:thing>a</office:thing>") && written.contains("<meta:thing>b</meta:thing>"), "{name}: {written}");
        assert!(written.contains("<o:document-meta ") && written.contains("<o:meta>"), "{name}: {written}");
        assert!(written.contains(r#"m:name="Checked""#) && !written.contains("meta:name="), "{name}: {written}");
    }
}

/// A package of one empty page with `settings.xml` and the manifest given, `mimetype` first and stored.
fn package_with(settings: &str, manifest: &str) -> Vec<u8> {
    let page = Drawing::new().page("");
    let mut w = ArchiveWriter::new();
    w.add("mimetype", DRAWING.as_bytes(), Method::Stored).unwrap();
    let parts = [
        ("content.xml", page.content_xml()),
        ("styles.xml", page.styles_xml()),
        ("meta.xml", page.meta_xml()),
        ("settings.xml", settings.to_owned()),
        ("META-INF/manifest.xml", manifest.to_owned()),
    ];
    for (name, text) in parts {
        w.add(name, text.as_bytes(), Method::Deflated).unwrap();
    }
    w.finish().unwrap()
}

/// The manifest under the prefix `prefix`, its root declaring `declarations`, listing the three XML parts `settings.xml` is not one of.
fn manifest_xml(prefix: &str, declarations: &str) -> String {
    let p = prefix;
    let mut rows = format!(" <{p}:file-entry {p}:full-path=\"/\" {p}:media-type=\"{DRAWING}\"/>\n");
    for part in ["content.xml", "styles.xml", "meta.xml"] {
        rows.push_str(&format!(" <{p}:file-entry {p}:full-path=\"{part}\" {p}:media-type=\"text/xml\"/>\n"));
    }
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{p}:manifest {declarations} {p}:version=\"1.3\">\n{rows}</{p}:manifest>\n")
}

/// `settings.xml` with one item, its root declaring `declarations` and its names under `prefix`.
fn settings_xml(prefix: &str, declarations: &str) -> String {
    let p = prefix;
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{p}:document-settings {declarations} xmlns:c=\"{CONFIG}\" {p}:version=\"1.3\"><{p}:settings><c:config-item-set c:name=\"ooo:view-settings\"><c:config-item c:name=\"x\" c:type=\"int\">1</c:config-item></c:config-item-set></{p}:settings></{p}:document-settings>"
    )
}

#[test]
fn a_save_from_the_model_writes_a_manifest_whose_root_binds_its_usual_prefix_elsewhere() {
    let dir = Dir::new();
    let manifest = manifest_xml("m", &format!(r#"xmlns:m="{MANIFEST}" xmlns:manifest="urn:other""#));
    dir.write("a.odg", &package_with(&settings_xml("office", &format!(r#"xmlns:office="{OFFICE}""#)), &manifest));
    let out = through_native(&dir, "a.odg", json!({"title": "Road plan"}));
    assert_eq!(read_back(&dir.path(out))["title"], "Road plan");
    let written = part_of(&dir.read(out), "META-INF/manifest.xml");
    assert!(written.contains(r#"xmlns:manifest="urn:other""#) && !written.contains("manifest:full-path"), "{written}");
    assert!(written.contains(r#"m:full-path="settings.xml" m:media-type="text/xml""#), "{written}");
}

#[test]
fn a_save_from_the_model_writes_settings_whose_root_binds_office_elsewhere() {
    let dir = Dir::new();
    let settings = settings_xml("o", &format!(r#"xmlns:o="{OFFICE}" xmlns:office="urn:other""#));
    let manifest = manifest_xml("manifest", &format!(r#"xmlns:manifest="{MANIFEST}""#));
    dir.write("a.odg", &package_with(&settings, &manifest));
    let out = through_native(&dir, "a.odg", json!({"title": "Road plan"}));
    assert_eq!(read_back(&dir.path(out))["title"], "Road plan");
    let written = part_of(&dir.read(out), "settings.xml");
    assert!(written.contains(r#"xmlns:office="urn:other""#) && written.contains(r#"o:version="1.4""#), "{written}");
}
