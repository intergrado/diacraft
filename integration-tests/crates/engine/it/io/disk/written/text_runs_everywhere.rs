//! **Every kind of drawing that DiaCraft writes as a VSDX file numbers the rows of its texts** (of `docs/commands/file.md`): the files of other formats, the
//! built-in templates, every built-in stencil copied into a stencil file, and what a person formats in the window. The shapes that a drop of each master puts on a page are looked at where their rows are
//! (`io/across/text_rows.rs`), one test for each stencil, in both ways of writing.

use std::collections::BTreeSet;

use diacraft_engine::Session;
use diacraft_engine::stencil::{StencilSpec, stencils};
use diacraft_testkit::door::seeds;
use diacraft_testkit::fixtures::{every_shape, misnumbered_texts};
use serde_json::json;

use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

macro_rules! sweep_parts {
    ($($part:ident => $k:literal),* $(,)?) => {
        $(
            mod $part {
                #[test]
                fn the_texts_of_every_master_of_a_stencil_file_are_numbered() {
                    super::sweep($k);
                }
            }
        )*

        /// The parts there is a test for.
        const TESTED_PARTS: &[usize] = &[$($k),*];
    };
}

/// The built-in stencils whose shapes hold a text that names the first row of letters twice, or a row past the first that says less than every cell.
const OF_MORE_THAN_ONE_FORMAT: [&str; 6] = ["dimensioning-engineering", "dimensioning-architectural", "title-blocks", "c4", "computers", "network"];

/// Files of the formats that are one text, each with words in more than one format where the format can say so: the name, the ending and what the file says.
const SOURCES: [(&str, &str, &str); 4] = [
    (
        "an SVG picture",
        "svg",
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200" viewBox="0 0 400 200"><text x="20" y="40" font-size="16">One <tspan font-weight="bold">two</tspan> three <tspan font-weight="bold">four</tspan></text></svg>"#,
    ),
    ("a Mermaid flowchart", "mmd", "flowchart LR\n  a[One] -->|yes| b[\"Two <b>three</b> four\"]\n"),
    ("a DOT graph", "dot", "digraph g { a [label=\"One\"]; b [label=<Two <b>three</b> four>]; a -> b [label=\"yes\"]; }"),
    (
        "a GraphML graph",
        "graphml",
        r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><key id="l" for="node" attr.name="label" attr.type="string"/><graph id="g" edgedefault="directed"><node id="a"><data key="l">One</data></node><node id="b"><data key="l">Two</data></node><edge source="a" target="b"/></graph></graphml>"#,
    ),
];

sweep_parts! {
    part_1 => 0,
    part_2 => 1,
    part_3 => 2,
    part_4 => 3,
    part_5 => 4,
    part_6 => 5,
    part_7 => 6,
    part_8 => 7,
}

/// The parts the sweep of the stencils is cut into, each a test of its own that nextest runs side by side: a part holds every stencil whose place in the catalogue leaves its number when divided by this
/// count, so that the parts together hold each stencil once.
const SWEEP_PARTS: usize = 8;

/// The stencils of the part `part` of the sweep.
fn stencils_of(part: usize) -> impl Iterator<Item = &'static StencilSpec> {
    stencils().iter().enumerate().filter(move |(at, _)| at % SWEEP_PARTS == part).map(|(_, stencil)| stencil)
}

/// Copies each stencil of the part `part` into a stencil file, and looks at the texts of its masters.
#[track_caller]
fn sweep(part: usize) {
    let (mut found, mut masters) = (Vec::new(), 0);
    for stencil in stencils_of(part) {
        let dir = Dir::new();
        let mut s = pinned();
        run(&mut s, "file.new", json!({}));
        run(&mut s, "stencil.save_as", json!({ "stencil": stencil.id, "path": dir.path("out.vssx") }));
        let doc = diacraft_vsdx::read(&dir.read("out.vssx"), &diacraft_vsdx::Limits::default()).unwrap().0;
        masters += doc.masters.iter().count();
        found.extend(misnumbered_texts(&doc).into_iter().map(|fault| format!("{}: {fault}", stencil.id)));
    }
    assert!(found.is_empty(), "{} faults: {:#?}", found.len(), &found[..found.len().min(20)]);
    assert!(masters > 100, "the stencil files hold masters: {masters}");
}

#[test]
fn the_parts_of_the_sweep_hold_every_stencil_once() {
    assert_eq!(TESTED_PARTS, (0..SWEEP_PARTS).collect::<Vec<_>>(), "a test for each part of the sweep");
    let held: Vec<&str> = (0..SWEEP_PARTS).flat_map(stencils_of).map(|stencil| stencil.id).collect();
    let shipped: BTreeSet<&str> = stencils().iter().map(|stencil| stencil.id).collect();
    assert_eq!(held.len(), shipped.len(), "no stencil is in two parts");
    assert_eq!(held.into_iter().collect::<BTreeSet<_>>(), shipped, "the parts hold the stencils there are");
}

/// Saves the drawing of `s` as a VSDX file, and then again into that file with a word in every text formatted. → what is wrong with the texts of either file, and how many texts it holds.
fn faults(s: &mut Session, dir: &Dir, what: &str) -> (Vec<String>, usize) {
    let path = dir.path("out.vsdx");
    if let Err(refused) = s.execute("file.save_as", &json!({ "path": path })) {
        return (vec![format!("{what}: {refused}")], 0);
    }
    let read = || diacraft_vsdx::read(&dir.read("out.vsdx"), &diacraft_vsdx::Limits::default()).unwrap().0;
    let whole = read();
    let mut out: Vec<String> = misnumbered_texts(&whole).into_iter().map(|fault| format!("{what}: {fault}")).collect();
    for page in
        s.document().unwrap().pages.iter().map(|page| (page.id, page.shapes.iter().map(|shape| shape.id).collect::<Vec<u32>>())).collect::<Vec<_>>()
    {
        for id in page.1 {
            // A shape with no words, or one that is locked, is not formatted.
            let _ = s.execute("text.format", &json!({ "ids": [id], "page": page.0, "start": 0, "end": 1, "italic": true }));
        }
    }
    run(s, "file.save", json!({}));
    out.extend(misnumbered_texts(&read()).into_iter().map(|fault| format!("{what}, formatted: {fault}")));
    (out, every_shape(&whole).iter().filter(|(_, shape)| shape.text.is_some()).count())
}

#[test]
fn the_texts_of_every_template_are_numbered() {
    let (mut found, mut texts) = (Vec::new(), 0);
    for template in diacraft_engine::template::templates() {
        let dir = Dir::new();
        let mut s = pinned();
        run(&mut s, "file.new", json!({ "template": template.id }));
        let (faults, held) = faults(&mut s, &dir, template.id);
        found.extend(faults);
        texts += held;
    }
    assert!(found.is_empty(), "{} faults: {:#?}", found.len(), &found[..found.len().min(20)]);
    assert!(texts > 100, "the templates hold texts: {texts}");
}

#[test]
fn the_texts_of_the_files_of_every_other_format_are_numbered() {
    let (mut found, mut texts) = (Vec::new(), 0);
    let packages = seeds::odg().into_iter().chain(seeds::fodg()).chain(seeds::drawio()).map(|seed| (seed.name, seed.extension, seed.bytes));
    for (name, extension, bytes) in packages.chain(SOURCES.map(|(name, extension, text)| (name, extension, text.as_bytes().to_vec()))) {
        let dir = Dir::new();
        let mut s = opened(&dir.write(&format!("in.{extension}"), &bytes));
        let (faults, held) = faults(&mut s, &dir, name);
        found.extend(faults);
        texts += held;
    }
    assert!(found.is_empty(), "{} faults: {:#?}", found.len(), &found[..found.len().min(20)]);
    assert!(texts > 5, "the files hold texts: {texts}");
}

#[test]
fn a_drawing_with_the_shapes_of_the_stencils_whose_texts_have_more_than_one_format_is_numbered() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for id in OF_MORE_THAN_ONE_FORMAT {
        let stencil = stencils().iter().find(|stencil| stencil.id == id).unwrap_or_else(|| panic!("no stencil {id}"));
        for (at, master) in stencil.listed().filter(|master| !master.is_hidden()).enumerate() {
            run(&mut s, "shape.drop", json!({ "master": master.id, "stencil": id, "page": page, "x": 4.0 + at as f64, "y": 4.0 }));
        }
    }
    let (found, texts) = faults(&mut s, &dir, "the six stencils");
    assert!(found.is_empty(), "{} faults: {:#?}", found.len(), &found[..found.len().min(20)]);
    assert!(texts > 100, "the shapes hold texts: {texts}");
}
