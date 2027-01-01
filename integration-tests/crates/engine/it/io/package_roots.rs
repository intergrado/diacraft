//! **Every XML part of every package DiaCraft writes has its root in the namespace that its content type asks for**, and uses no prefix it does not declare: the program that opens a `.vsdx` refuses the whole file
//! for one part that does not. Held here over a package written from every format DiaCraft reads, from every built-in template, and over round trips.
//!
//! Every input is built in code.

use diacraft_engine::Session;
use diacraft_opc::xml::{self, El, Node};
use diacraft_opc::{Limits, Package};
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

const NS_2012: &str = "http://schemas.microsoft.com/office/visio/2012/main"; // brand-ok: a namespace the format defines
const NS_2011: &str = "http://schemas.microsoft.com/office/visio/2011/1/core"; // brand-ok: a namespace the format defines
const NS_CORE: &str = "http://schemas.openxmlformats.org/package/2006/metadata/core-properties";
const NS_APP: &str = "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties";
const NS_CUSTOM: &str = "http://schemas.openxmlformats.org/officeDocument/2006/custom-properties";
const NS_THEME: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const NS_TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";

/// The content types of the format's own parts that start with this.
const FORMAT_TYPE: &str = "application/vnd.ms-visio."; // brand-ok: a content type the format defines

/// A drawing of the XML format that came before VSDX that has the parts the reader hands over as kept markup: window settings, two windows and a stencil window, header and footer, an event list with a macro,
/// document settings, solution data, comments and custom properties, two pages and a master.
pub(crate) const RICH_LEGACY: &str = r##"<?xml version="1.0"?><VisioDocument xmlns="http://schemas.microsoft.com/visio/2003/core">
<DocumentProperties><Title>Rich</Title><Creator>A person</Creator><CustomProps><CustomProp Name="Code" PropType="String">A-1</CustomProp></CustomProps></DocumentProperties>
<DocumentSettings TopPage="0" DefaultTextStyle="0" DefaultLineStyle="0" DefaultFillStyle="0" DefaultGuideStyle="0"><GlueSettings>9</GlueSettings><SnapSettings>65847</SnapSettings><SnapExtensions>34</SnapExtensions><SnapAngles><SnapAngle>45</SnapAngle></SnapAngles><DynamicGridEnabled>1</DynamicGridEnabled><ProtectStyles>0</ProtectStyles></DocumentSettings>
<Masters><Master ID="2" NameU="Box" Name="Box" Prompt="p" IconSize="1" AlignName="2"><Shapes><Shape ID="5" Type="Shape"/></Shapes></Master></Masters>
<Pages><Page ID="0" NameU="One" Name="One" ViewScale="1" ViewCenterX="4" ViewCenterY="5"><PageSheet><PageProps><PageWidth>8.5</PageWidth><PageHeight>11</PageHeight></PageProps></PageSheet><Shapes><Shape ID="1" Type="Shape"><XForm><PinX>2</PinX><PinY>2</PinY><Width>1</Width><Height>1</Height></XForm></Shape></Shapes></Page><Page ID="1" NameU="Two" Name="Two"><Shapes/></Page></Pages>
<Windows ClientWidth="800" ClientHeight="600"><Window ID="0" WindowType="Drawing" WindowState="1073741824" WindowLeft="-4" WindowTop="-23" WindowWidth="808" WindowHeight="627" ContainerType="Page" Page="1" ViewScale="1" ViewCenterX="4" ViewCenterY="5"><ShowRulers>1</ShowRulers><ShowGrid>0</ShowGrid><ShowGuides>1</ShowGuides><ShowConnectionPoints>1</ShowConnectionPoints><GlueSettings>9</GlueSettings><SnapSettings>295</SnapSettings><SnapExtensions>34</SnapExtensions><DynamicGridEnabled>1</DynamicGridEnabled><TabSplitterPos>0.3</TabSplitterPos></Window><Window ID="1" WindowType="Drawing" ContainerType="Page" Page="0"/><Window ID="2" WindowType="Stencil" Document="C:\Secret\parts.vss"/></Windows>
<EventList><EventItem ID="0" Action="4" EventCode="1" Enabled="1" Target="Macro.Run" TargetArgs="/a"/></EventList>
<HeaderFooter HeaderFooterColor="#000000"><HeaderMargin Unit="IN">0.25</HeaderMargin><FooterMargin Unit="IN">0.25</FooterMargin><HeaderCenter>&amp;f</HeaderCenter><HeaderFooterFont Height="-11" FaceName="Arial"/></HeaderFooter>
<SolutionXML Name="Mine"><Mine xmlns="urn:example:mine" a="1"/></SolutionXML>
</VisioDocument>"##;

/// The same window settings in a file that writes its format with a prefix.
const PREFIXED_LEGACY: &str = r#"<?xml version="1.0"?><v:VisioDocument xmlns:v="http://schemas.microsoft.com/visio/2003/core"><v:Pages><v:Page ID="0" NameU="One"><v:Shapes/></v:Page></v:Pages><v:Windows ClientWidth="800" ClientHeight="600"><v:Window ID="0" WindowType="Drawing" ContainerType="Page" Page="0"><v:ShowGrid>0</v:ShowGrid></v:Window></v:Windows></v:VisioDocument>"#;

/// The same in a file whose window elements declare the old format's namespace themselves.
const DECLARING_LEGACY: &str = r#"<?xml version="1.0"?><VisioDocument xmlns="http://schemas.microsoft.com/visio/2003/core"><Pages><Page ID="0" NameU="One"><Shapes/></Page></Pages><Windows xmlns="http://schemas.microsoft.com/visio/2003/core" ClientWidth="800" ClientHeight="600"><Window xmlns="http://schemas.microsoft.com/visio/2003/core" ID="0" WindowType="Drawing" ContainerType="Page" Page="0"><ShowGrid>0</ShowGrid></Window></Windows></VisioDocument>"#;

/// The namespaces a root may be in for a part of the content type `ct`, or `None` where the type asks for none (a solution's own XML, plain XML).
fn asked(ct: &str) -> Option<&'static [&'static str]> {
    match ct {
        "application/vnd.openxmlformats-package.core-properties+xml" => Some(&[NS_CORE]),
        "application/vnd.openxmlformats-officedocument.extended-properties+xml" => Some(&[NS_APP]),
        "application/vnd.openxmlformats-officedocument.custom-properties+xml" => Some(&[NS_CUSTOM]),
        "application/vnd.openxmlformats-officedocument.theme+xml" => Some(&[NS_THEME]),
        "application/vnd.openxmlformats-package.relationships+xml" => Some(&[NS_RELS]),
        // A solution part is the solution's own XML.
        "application/vnd.ms-visio.solution+xml" => None, // brand-ok: a content type the format defines
        // A part the file had in the older namespace stays in it.
        _ if ct.starts_with(FORMAT_TYPE) => Some(&[NS_2012, NS_2011]),
        "application/xml" | "text/xml" => None,
        other => panic!("a part of a content type this check does not know: {other}"),
    }
}

/// The namespace the root of the part `el` is in, and `None` when it names none.
fn root_namespace(el: &El) -> Option<&str> {
    let declaration = if el.prefix().is_empty() { "xmlns".to_owned() } else { format!("xmlns:{}", el.prefix()) };
    el.attr(&declaration).filter(|uri| !uri.is_empty())
}

/// Every prefix that an element or an attribute of `root` uses is declared on it or above it.
fn assert_prefixes_bound(root: &El, what: &str) {
    let mut stack: Vec<(&El, Vec<&str>)> = vec![(root, vec!["xml"])];
    while let Some((el, mut bound)) = stack.pop() {
        bound.extend(el.attrs.iter().filter_map(|(k, _)| k.strip_prefix("xmlns:")));
        let names = std::iter::once(el.name.as_str()).chain(el.attrs.iter().map(|(k, _)| k.as_str()).filter(|k| !k.starts_with("xmlns")));
        for name in names {
            if let Some((prefix, _)) = name.split_once(':') {
                assert!(bound.contains(&prefix), "{what}: the prefix of {name} is not declared");
            }
        }
        stack.extend(el.children.iter().filter_map(|node| match node {
            Node::El(child) => Some((child, bound.clone())),
            _ => None,
        }));
    }
}

/// Holds every XML part of the package `bytes` to the rule above. Gives the number of parts looked at.
pub(crate) fn assert_package_roots(bytes: &[u8], what: &str) -> usize {
    let package = Package::read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: {e}"));
    let types = xml::parse(package.content_types_bytes()).unwrap_or_else(|e| panic!("{what}: [Content_Types].xml: {e}"));
    assert_eq!((types.local(), root_namespace(&types)), ("Types", Some(NS_TYPES)), "{what}: [Content_Types].xml");
    let mut looked = 0;
    for name in package.parts() {
        let ct = package.content_type(name).unwrap_or_else(|| panic!("{what}: {name} has no content type"));
        if !(ct.ends_with("+xml") || ct == "application/xml" || ct == "text/xml") {
            continue;
        }
        let part = format!("{what}: {name} ({ct})");
        let root = xml::parse(package.part(name).expect("listed")).unwrap_or_else(|e| panic!("{part}: {e}"));
        assert_prefixes_bound(&root, &part);
        if let Some(allowed) = asked(ct) {
            let found = root_namespace(&root);
            assert!(found.is_some_and(|ns| allowed.contains(&ns)), "{part}: the root {} is in {found:?}", root.name);
        }
        looked += 1;
    }
    looked
}

/// The window settings of an old file are in the package `bytes`: the grid the file turned off stays off, and every element is in the namespace of the part's root.
fn assert_window_settings(bytes: &[u8], what: &str) {
    let package = Package::read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: {e}"));
    let windows = xml::parse(package.part("/visio/windows.xml").expect("a windows part")).unwrap(); // brand-ok: a part name the format defines
    assert_eq!(root_namespace(&windows), Some(NS_2012), "{what}");
    let window = windows.child("Window").expect("a window");
    assert_eq!(window.child("ShowGrid").map(El::text).as_deref(), Some("0"), "{what}");
    let mut stack: Vec<&El> = windows.elements().collect();
    while let Some(el) = stack.pop() {
        assert_eq!(el.prefix(), windows.prefix(), "{what}: {}", el.name);
        assert!(el.attrs.iter().all(|(name, _)| !name.starts_with("xmlns")), "{what}: {} declares a namespace of its own", el.name);
        stack.extend(el.elements());
    }
}

/// Opens `name` in a new session.
fn opened(dir: &Dir, name: &str, text: &[u8]) -> Session {
    let path = dir.write(name, text);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path, "edit_template": true}));
    s
}

/// Saves what `s` holds as `name` and holds the file to the rule.
fn saved_and_checked(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({"path": dir.path(name), "force": true}));
    let bytes = dir.read(name);
    assert!(assert_package_roots(&bytes, name) > 3, "{name}: parts were looked at");
    bytes
}

/// The formats DiaCraft reads, each with a small file of it and the types a package of it may be.
fn sources() -> Vec<(&'static str, Vec<u8>, &'static [&'static str])> {
    const DRAWING: &[&str] = &["vsdx", "vsdm"];
    const STENCIL: &[&str] = &["vssx", "vssm"];
    const TEMPLATE: &[&str] = &["vstx", "vstm"];
    const PACKAGE: &[&str] = &["vsdx"];
    let graphml = r#"<?xml version="1.0"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph id="G" edgedefault="directed"><node id="a"/><node id="b"/><edge source="a" target="b"/></graph></graphml>"#;
    let xpdl = r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="k" Name="K"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P"><Activities><Activity Id="s"><Event><StartEvent Trigger="None"/></Event></Activity><Activity Id="e"><Event><EndEvent/></Event></Activity></Activities><Transitions><Transition Id="f" From="s" To="e"/></Transitions></WorkflowProcess></WorkflowProcesses></Package>"#;
    let bpmn = r#"<?xml version="1.0"?><definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" id="d" targetNamespace="urn:t"><process id="p"><startEvent id="s"/><endEvent id="e"/><sequenceFlow id="f" sourceRef="s" targetRef="e"/></process></definitions>"#;
    let drawio = r#"<mxfile><diagram id="a" name="P"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="Box" vertex="1" parent="1"><mxGeometry x="10" y="10" width="100" height="50" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#;
    let excalidraw = r#"{"type":"excalidraw","version":2,"source":"x","elements":[{"id":"a","type":"rectangle","x":10,"y":10,"width":100,"height":50}],"appState":{},"files":{}}"#;
    vec![
        ("legacy.vdx", RICH_LEGACY.as_bytes().to_vec(), DRAWING),
        ("legacy.vtx", RICH_LEGACY.as_bytes().to_vec(), TEMPLATE),
        ("legacy.vsx", RICH_LEGACY.as_bytes().to_vec(), STENCIL),
        ("prefixed.vdx", PREFIXED_LEGACY.as_bytes().to_vec(), PACKAGE),
        ("declaring.vdx", DECLARING_LEGACY.as_bytes().to_vec(), PACKAGE),
        ("a.graphml", graphml.as_bytes().to_vec(), PACKAGE),
        ("a.dot", b"digraph { a -> b }".to_vec(), PACKAGE),
        ("a.mmd", b"flowchart LR\n a --> b".to_vec(), PACKAGE),
        ("a.bpmn", bpmn.as_bytes().to_vec(), PACKAGE),
        ("a.xpdl", xpdl.as_bytes().to_vec(), PACKAGE),
        ("a.drawio", drawio.as_bytes().to_vec(), PACKAGE),
        ("a.excalidraw", excalidraw.as_bytes().to_vec(), PACKAGE),
    ]
}

#[test]
fn a_package_written_from_each_format_has_every_part_in_its_namespace() {
    for (name, text, kinds) in sources() {
        let dir = Dir::new();
        for kind in kinds {
            let mut s = opened(&dir, name, &text);
            let what = format!("from-{}.{kind}", name.replace('.', "-"));
            let bytes = saved_and_checked(&mut s, &dir, &what);
            if [".vdx", ".vtx", ".vsx"].iter().any(|old| name.ends_with(old)) {
                assert_window_settings(&bytes, &what);
            }
        }
    }
}

/// A save with no edit after a Save As writes the bytes that the file has, however much later it comes: from each format that [`sources`]
/// lists, as each type that it may be.
#[test]
fn a_save_with_no_edit_after_a_save_as_writes_the_same_bytes_from_each_format() {
    let mut changed = Vec::new();
    for (name, text, kinds) in sources() {
        let dir = Dir::new();
        for kind in kinds {
            let mut s = opened(&dir, name, &text);
            let what = format!("from-{}.{kind}", name.replace('.', "-"));
            s.pin_clock(Some(1_900_000_000));
            let first = saved_and_checked(&mut s, &dir, &what);
            s.pin_clock(Some(1_900_000_060));
            run(&mut s, "file.save", json!({}));
            if dir.read(&what) != first {
                changed.push(what);
            }
        }
    }
    assert!(changed.is_empty(), "a save with no edit wrote other bytes: {changed:?}");
}

/// The formats DiaCraft writes and reads again: a drawing made from the rich legacy file, saved in each and then as a package, and the other way round.
#[test]
fn a_package_written_after_a_round_trip_has_every_part_in_its_namespace() {
    let dir = Dir::new();
    for middle in ["diacraft", "odg", "vsdx", "drawio", "excalidraw"] {
        let mut s = opened(&dir, "legacy.vdx", RICH_LEGACY.as_bytes());
        let name = format!("middle.{middle}");
        run(&mut s, "file.save_as", json!({"path": dir.path(&name), "force": true}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(&name)}));
        saved_and_checked(&mut again, &dir, &format!("after-{middle}.vsdx"));
    }
}

/// A package saved into: an edit of each kind of part (a page added and one removed, a shape moved), then the same file read and saved as each type.
#[test]
fn a_package_saved_into_after_edits_has_every_part_in_its_namespace() {
    let dir = Dir::new();
    let mut s = opened(&dir, "legacy.vdx", RICH_LEGACY.as_bytes());
    saved_and_checked(&mut s, &dir, "work.vsdx");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 1, "dy": 0}));
    run(&mut s, "file.save", json!({}));
    assert_package_roots(&dir.read("work.vsdx"), "after a move");
    run(&mut s, "page.add", json!({}));
    run(&mut s, "file.save", json!({}));
    assert_package_roots(&dir.read("work.vsdx"), "after a page added");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("work.vsdx")}));
    for kind in ["vssx", "vstx"] {
        saved_and_checked(&mut again, &dir, &format!("work-as.{kind}"));
    }
}

#[test]
fn a_package_written_from_each_built_in_template_has_every_part_in_its_namespace() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    let list = run(&mut s, "template.list", json!({}));
    let ids: Vec<String> = list["templates"].as_array().expect("templates").iter().map(|t| t["id"].as_str().expect("an id").to_owned()).collect();
    assert!(ids.len() > 10, "{ids:?}");
    for id in ids {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": id}));
        saved_and_checked(&mut s, &dir, &format!("t-{id}.vsdx"));
    }
}

/// The window of an old drawing names a page: a save with no edit writes the same bytes, and the page taken out takes its window and leaves the part in the namespace.
#[test]
fn a_legacy_drawing_saved_as_a_package_keeps_the_windows_part_in_the_namespace() {
    let dir = Dir::new();
    let mut s = opened(&dir, "legacy.vdx", RICH_LEGACY.as_bytes());
    // The clock moves between the two saves: a save with no edit records no time.
    s.pin_clock(Some(1_900_000_000));
    saved_and_checked(&mut s, &dir, "a.vsdx");
    let first = dir.read("a.vsdx");
    s.pin_clock(Some(1_900_000_060));
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.vsdx"), first, "a save with no edit writes the same bytes");
    run(&mut s, "page.delete", json!({"id": 1}));
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("a.vsdx");
    assert_package_roots(&bytes, "with the page of a window taken out");
    let package = Package::read(&bytes, &Limits::default()).unwrap();
    let windows = xml::parse(package.part("/visio/windows.xml").expect("a windows part")).unwrap(); // brand-ok: a part name the format defines
    assert_eq!(root_namespace(&windows), Some(NS_2012));
    assert!(windows.elements().all(|window| window.attr("Page") != Some("1")), "no window names the page that went");
}

/// The check itself refuses what it is for: a root with no namespace, a root in another, a prefix that no element declares.
#[test]
fn the_check_refuses_a_root_with_no_namespace_and_an_unbound_prefix() {
    let types = |name: &str, ct: &str| format!(r#"<Types xmlns="{NS_TYPES}"><Override PartName="/{name}" ContentType="{ct}"/></Types>"#);
    let package = |part: &str| {
        let mut writer = diacraft_opc::PackageWriter::new(types("a.xml", "application/vnd.ms-visio.windows+xml").as_bytes()).unwrap(); // brand-ok: a content type the format defines
        writer.add("/a.xml", part.as_bytes()).unwrap();
        writer.finish().unwrap()
    };
    let refused = |part: &str| std::panic::catch_unwind(|| assert_package_roots(&package(part), "planted")).is_err();
    for part in
        ["<Windows/>", r#"<Windows xmlns=""/>"#, r#"<Windows xmlns="urn:other"/>"#, &format!(r#"<Windows xmlns="{NS_2012}"><v:W/></Windows>"#)]
    {
        assert!(refused(part), "{part}");
    }
    assert!(!refused(&format!(r#"<Windows xmlns="{NS_2012}" xmlns:r="urn:r"><W r:id="1"/></Windows>"#)));
}
