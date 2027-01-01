//! Each path of a VSDX file counts its rows 1, 2, 3 and on, wherever the drawing came from: every format that DiaCraft opens as a drawing, every built-in template, and every shape of every built-in stencil.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::stencil::{StencilSpec, Units, ensure_master_in, files, stencils};
use diacraft_engine::template;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_testkit::scenejson;
use diacraft_vsdx::{Kind, Variant, WriteOptions, write_with};
use serde_json::json;

use super::{old_drawing, save, uncounted};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::Dir;
use crate::support::odg_build::Drawing;

macro_rules! parts {
    ($sweep:ident: $($name:ident => $part:literal),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                $sweep($part);
            }
        )*
    };
}

parts! { every_template:
    the_drawings_of_the_built_in_templates_count_their_rows_part_1 => 0,
    the_drawings_of_the_built_in_templates_count_their_rows_part_2 => 1,
    the_drawings_of_the_built_in_templates_count_their_rows_part_3 => 2,
    the_drawings_of_the_built_in_templates_count_their_rows_part_4 => 3,
}

parts! { every_stencil:
    the_shapes_of_the_built_in_stencils_count_their_rows_part_1 => 0,
    the_shapes_of_the_built_in_stencils_count_their_rows_part_2 => 1,
    the_shapes_of_the_built_in_stencils_count_their_rows_part_3 => 2,
    the_shapes_of_the_built_in_stencils_count_their_rows_part_4 => 3,
    the_shapes_of_the_built_in_stencils_count_their_rows_part_5 => 4,
    the_shapes_of_the_built_in_stencils_count_their_rows_part_6 => 5,
    the_shapes_of_the_built_in_stencils_count_their_rows_part_7 => 6,
    the_shapes_of_the_built_in_stencils_count_their_rows_part_8 => 7,
}

/// The parts the sweep of the templates is cut into, and the one of the stencils: each a test of its own, which nextest runs side by side.
const TEMPLATE_PARTS: usize = 4;
const STENCIL_PARTS: usize = 8;

/// What a sweep looked at, and the paths that do not count from 1.
#[derive(Default)]
struct Swept {
    drawings: usize,
    paths: usize,
    wrong: Vec<String>,
}

impl Swept {
    /// Looks at the file `bytes` that `what` was saved as.
    fn look(&mut self, what: &str, bytes: &[u8]) {
        let file = diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).unwrap().0;
        let mut wrong = Vec::new();
        self.drawings += 1;
        self.paths += uncounted(&file, &mut wrong);
        self.wrong.extend(wrong.into_iter().map(|path| format!("{what}: {path}")));
    }

    fn assert_counted(&self, drawings: usize, paths: usize) {
        println!("{} drawings with {} paths", self.drawings, self.paths);
        assert!(self.wrong.is_empty(), "{} of {} paths: {:#?}", self.wrong.len(), self.paths, self.wrong);
        assert!(self.drawings >= drawings && self.paths >= paths, "the sweep looked at {} drawings with {} paths", self.drawings, self.paths);
    }
}

/// A diagram of the kinds of shapes and connectors that draw their paths in different ways.
fn drawio() -> Vec<u8> {
    let styles = [
        "",
        "shape=ellipse;",
        "rounded=1;",
        "shape=hexagon;",
        "shape=cylinder;",
        "shape=cloud;",
        "swimlane;",
        "shape=actor;",
        "triangle;",
        "rhombus;",
    ];
    let boxes = (0..).zip(styles).map(|(at, style)| {
        format!(
            "<mxCell id=\"b{at}\" value=\"{at}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"100\" width=\"100\" height=\"60\" as=\"geometry\"/></mxCell>",
            150 * at
        )
    });
    let lines = (0..).zip(["", "edgeStyle=orthogonalEdgeStyle;", "edgeStyle=orthogonalEdgeStyle;curved=1;", "edgeStyle=entityRelationEdgeStyle;"]).map(|(at, style)| {
        format!(
            "<mxCell id=\"l{at}\" style=\"{style}\" edge=\"1\" parent=\"1\" source=\"b{at}\" target=\"b{}\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>",
            at + 2
        )
    });
    mxfile(&[plain_page("Page-1", &boxes.chain(lines).collect::<String>())]).into_bytes()
}

fn bpmn() -> String {
    r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p"><startEvent id="s" name="Start"/><userTask id="t" name="Inspect"/><exclusiveGateway id="g"/><endEvent id="e"/>
    <sequenceFlow id="f1" sourceRef="s" targetRef="t"/><sequenceFlow id="f2" sourceRef="t" targetRef="g"/><sequenceFlow id="f3" sourceRef="g" targetRef="e"/></process></definitions>"#
        .to_owned()
}

fn xpdl() -> String {
    r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="k" Name="K"><PackageHeader><XPDLVersion>2.2</XPDLVersion></PackageHeader><WorkflowProcesses><WorkflowProcess Id="p" Name="P"><Activities>
    <Activity Id="s" Name="Order in"><Event><StartEvent Trigger="None"/></Event></Activity><Activity Id="t" Name="Check"><Implementation><Task/></Implementation></Activity></Activities>
    <Transitions><Transition Id="f1" From="s" To="t"/></Transitions></WorkflowProcess></WorkflowProcesses></Package>"#
        .to_owned()
}

fn odg() -> Drawing {
    let place = |x: u32| format!(r#"svg:x="{x}cm" svg:y="2cm" svg:width="3cm" svg:height="2cm""#);
    let shapes = [
        format!("<draw:rect {}/>", place(1)),
        format!("<draw:ellipse {}/>", place(5)),
        format!(r#"<draw:polygon {} svg:viewBox="0 0 300 200" draw:points="0,0 300,0 150,200"/>"#, place(9)),
        format!(r#"<draw:path {} svg:viewBox="0 0 300 200" svg:d="M0 0C100 0 200 200 300 200L0 200Z"/>"#, place(13)),
        r#"<draw:line svg:x1="1cm" svg:y1="8cm" svg:x2="6cm" svg:y2="9cm"/><draw:connector svg:x1="7cm" svg:y1="8cm" svg:x2="12cm" svg:y2="11cm"/>"#
            .to_owned(),
    ];
    Drawing::new().page(&shapes.concat())
}

#[test]
fn a_file_of_every_format_is_saved_with_its_rows_counted() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="48"><path d="M0 0H96V48Z" fill="#ff0000"/></svg>"##;
    let graph = r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph edgedefault="directed"><node id="a"/><node id="b"/><edge source="a" target="b"/></graph></graphml>"#;
    let dir = Dir::new();
    let mut swept = Swept::default();
    for (name, bytes) in [
        ("old.vdx", old_drawing().into_bytes()),
        ("old.vtx", old_drawing().into_bytes()),
        ("scene.excalidraw", scenejson::mixed()),
        ("diagram.drawio", drawio()),
        ("drawing.odg", odg().bytes()),
        ("drawing.fodg", odg().flat_bytes()),
        ("graph.graphml", graph.into()),
        ("graph.gv", "digraph { a [shape=box]; b [shape=diamond]; a -> b; b -> b }".into()),
        ("flow.mmd", "flowchart TD\nA[Start] --> B{Check}\nB --> C((End))".into()),
        ("sequence.mmd", "sequenceDiagram\nA->>B: Ask\nB-->>A: Answer".into()),
        ("process.bpmn", bpmn().into_bytes()),
        ("process.xpdl", xpdl().into_bytes()),
        ("picture.svg", svg.into()),
    ] {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": dir.write(name, &bytes) }));
        let saved = format!("{name}.vsdx");
        save(&mut s, "file.save_as", json!({ "path": dir.path(&saved) }));
        let before = swept.paths;
        swept.look(name, &dir.read(&saved));
        assert!(name.ends_with(".svg") || swept.paths > before, "{name} has a path to look at");
    }
    swept.assert_counted(13, 60);
}

fn every_template(part: usize) {
    let mut swept = Swept::default();
    for spec in template::templates().iter().skip(part).step_by(TEMPLATE_PARTS) {
        for start in spec.variants() {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({ "template": spec.id, "units": start.units.word() }));
            swept.look(spec.id, &diacraft_vsdx::write(doc(&s), None).unwrap());
        }
    }
    swept.assert_counted(10, 10);
}

/// The masters of a built-in stencil, hidden ones too and those they bring, as its shapes are dropped on a page of `units`; a stencil that is a finished file is read from it.
fn shapes_of(stencil: &StencilSpec, units: Units) -> Document {
    if stencil.masters().is_empty() {
        let file = files::build(stencil.id).unwrap();
        return diacraft_native::read(&file.bytes, &diacraft_native::Limits::default()).unwrap().0;
    }
    let mut drawing = Document::new_blank();
    for spec in stencil.masters() {
        ensure_master_in(&mut drawing, spec, units).unwrap_or_else(|why| panic!("{}: {why}", spec.id));
    }
    drawing
}

fn every_stencil(part: usize) {
    let options = WriteOptions { variant: Some(Variant { kind: Kind::Stencil, macro_enabled: false }), ..WriteOptions::default() };
    let (mut swept, mut masters, mut before) = (Swept::default(), 0_usize, Vec::new());
    for stencil in stencils().iter().skip(part).step_by(STENCIL_PARTS) {
        for units in [Units::Us, Units::Metric] {
            let drawing = shapes_of(stencil, units);
            masters += drawing.masters.len();
            uncounted(&drawing, &mut before);
            swept.look(stencil.id, &write_with(&drawing, None, &options).unwrap().bytes);
        }
    }
    println!("{masters} masters, {} paths of them counted by the save alone: {:?}", before.len(), before.iter().take(20).collect::<Vec<_>>());
    swept.assert_counted(20, 1000);
}
