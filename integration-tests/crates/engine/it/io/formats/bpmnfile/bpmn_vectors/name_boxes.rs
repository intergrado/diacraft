//! The bounds of a name in a BPMN file are the box of its words: the text block of the name is that box and its own margins, round the same middle.

use diacraft_calc::{Budget, EvalOptions, Fonts, OperandMode, text_to_lay};
use diacraft_doc::ShapeRef;
use diacraft_text::lay_out;

use super::*;

/// The units of a diagram to an inch in the files of these tests.
const UNITS: f64 = 96.0;

/// How near a place or a size of a block is to its own, in units.
const NEAR: f64 = 0.01;

/// Names of each kind of shape and of a flow, in boxes drawn tight round their words, as a program that writes BPMN draws them.
const TIGHT: &str = r#"<bpmn:process id="p"><bpmn:startEvent id="n0" name="New request"/>
<bpmn:userTask id="n1" name="Validate provided information"/>
<bpmn:exclusiveGateway id="n2" name="Complete?"/>
<bpmn:task id="n3" name="Update payroll system"/>
<bpmn:endEvent id="n4" name="Payroll ready"/>
<bpmn:dataStoreReference id="n5" name="Payroll system"/>
<bpmn:sequenceFlow id="f2" name="yes" sourceRef="n2" targetRef="n3"/></bpmn:process>"#;

/// Where the file of [`TIGHT`] puts its shapes: each one's box and the bounds of its name.
const TIGHT_PLACES: [(&str, [f64; 4], [f64; 4]); 6] = [
    ("n0", [20.0, 45.0, 30.0, 30.0], [4.0, 78.0, 62.0, 12.0]),
    ("n1", [110.0, 20.0, 100.0, 80.0], [129.1, 42.0, 61.7, 36.0]),
    ("n2", [270.0, 40.0, 40.0, 40.0], [262.0, 22.0, 56.0, 12.0]),
    ("n3", [400.0, 20.0, 100.0, 80.0], [414.0, 48.0, 72.0, 24.0]),
    ("n4", [570.0, 46.0, 28.0, 28.0], [552.6, 78.0, 62.9, 12.0]),
    ("n5", [420.0, 140.0, 62.0, 60.0], [431.4, 204.0, 39.3, 24.0]),
];

/// The bounds of the name of the flow of [`TIGHT`].
const FLOW_LABEL: [f64; 4] = [330.0, 44.0, 18.5, 12.0];

/// The label style of the file: a letter of 12 units.
const STYLE: &str = r#"<bpmndi:BPMNLabelStyle id="st"><dc:Font name="Arial" size="12.0"/></bpmndi:BPMNLabelStyle>"#;

/// The class of the note of names whose bounds cannot be meant.
const LEFT: &str = "bpmn_label_place_left";

const UNMEANT: [(&str, [f64; 4], [f64; 4]); 5] = [
    ("t", [400.0, 300.0, 100.0, 80.0], [0.0, 0.0, 50.0, 20.0]),
    ("s", [100.0, 300.0, 36.0, 36.0], [0.0, 0.0, 36.0, 36.0]),
    ("g", [250.0, 300.0, 50.0, 50.0], [250.0, 420.0, 50.0, 12.0]),
    ("f", [600.0, 300.0, 36.0, 36.0], [600.0, 600.0, 60.0, 20.0]),
    ("u", [700.0, 300.0, 100.0, 80.0], [810.0, 300.0, 40.0, 20.0]),
];

/// Names with no bounds: one longer than 90 units, one short, one word wider than that and one of a data store.
const PLACELESS: &str = r#"<bpmn:process id="p"><bpmn:startEvent id="s" name="The order has arrived at the warehouse and waits"/>
<bpmn:exclusiveGateway id="g" name="Which way?"/>
<bpmn:endEvent id="e" name="Antidisestablishmentarianismusforschung"/>
<bpmn:dataStoreReference id="d" name="Payroll system"/></bpmn:process>"#;

/// Where [`PLACELESS`] has each of its shapes.
const PLACELESS_PLACES: [(&str, [f64; 4]); 4] =
    [("s", [100.0, 100.0, 36.0, 36.0]), ("g", [300.0, 100.0, 50.0, 50.0]), ("e", [500.0, 100.0, 36.0, 36.0]), ("d", [700.0, 100.0, 50.0, 50.0])];

fn label(bounds: [f64; 4]) -> String {
    let [x, y, w, h] = bounds;
    format!(r#"<bpmndi:BPMNLabel labelStyle="st"><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/></bpmndi:BPMNLabel>"#)
}

/// The shape of `of` at `bounds` with its name at `words`.
fn named(of: &str, bounds: [f64; 4], words: [f64; 4]) -> String {
    let [x, y, w, h] = bounds;
    format!(
        r#"<bpmndi:BPMNShape id="S_{of}" bpmnElement="{of}"><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/>{}</bpmndi:BPMNShape>"#,
        label(words)
    )
}

/// A diagram of `body`, with the label style of these files.
fn styled(of: &str, body: &str) -> String {
    diagram_of(of, "", body).replace("</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>", &format!("</bpmndi:BPMNPlane>{STYLE}</bpmndi:BPMNDiagram>"))
}

fn tight() -> String {
    let mut body: String = TIGHT_PLACES.iter().map(|(of, bounds, words)| named(of, *bounds, *words)).collect();
    body += &edge_with("f2", &[(310.0, 60.0), (400.0, 60.0)], "").replace("</bpmndi:BPMNEdge>", &format!("{}</bpmndi:BPMNEdge>", label(FLOW_LABEL)));
    drawn_as(TIGHT, &styled("p", &body))
}

fn drawn_as(process: &str, diagrams: &str) -> String {
    defs(&format!("{process}{diagrams}"))
}

/// One event of `name`, its box 36 units each way, with its name at `words`.
fn one_event(name: &str, words: [f64; 4]) -> String {
    let model = format!(r#"<bpmn:process id="p"><bpmn:startEvent id="s" name="{name}"/></bpmn:process>"#);
    drawn_as(&model, &styled("p", &named("s", [100.0, 20.0, 36.0, 36.0], words)))
}

/// The shape that holds the name of `of`: its last member, or itself.
fn holder(o: &Opened, of: &str) -> u32 {
    let shape = o.shape(o.of(of));
    let id = o.of(of);
    shape.children.iter().next_back().filter(|_| shape.text.is_none()).map_or(id, |member| member.id)
}

/// What the name of `of` is laid out from, as the picture draws it.
fn to_lay(o: &Opened, of: &str) -> diacraft_calc::TextToLay {
    let fonts = diacraft_engine::measure::use_bundled_fonts();
    let at: ShapeRef = o.doc().find_shape(Owner::Page(1), holder(o, of)).unwrap();
    let options = EvalOptions { operands: OperandMode::Cached, fonts: Some(Fonts::shared(fonts)), ..EvalOptions::default() };
    text_to_lay(o.doc(), &at, &options, &Budget::default()).unwrap()
}

/// The words of each line that the name of `of` takes in its block, with no blank at either end.
fn lines(o: &Opened, of: &str) -> Vec<String> {
    let laid = to_lay(o, of);
    let words: String = laid.runs.iter().map(|run| run.text.as_str()).collect();
    let width = o.num(holder(o, of), "TxtWidth") * laid.scale;
    let lines = lay_out(&laid.runs, &laid.block, Some(width), &laid.fonts).lines;
    lines.iter().map(|line| words.chars().skip(line.chars.start).take(line.chars.len()).collect::<String>().trim().to_owned()).collect()
}

fn assert_whole_words(o: &Opened, of: &str, name: &str) {
    let lines = lines(o, of);
    assert_eq!(lines.join(" "), name, "{of}: {lines:?}");
}

/// The block of the name of `of`, in units of the diagram from the upper left corner of the shape's box: x, y, width and height.
fn block(o: &Opened, of: &str) -> [f64; 4] {
    let (shape, name) = (o.of(of), holder(o, of));
    let low = |id: u32| {
        let [pin_x, pin_y, loc_x, loc_y] = ["PinX", "PinY", "LocPinX", "LocPinY"].map(|cell| o.num(id, cell));
        (pin_x - loc_x, pin_y - loc_y)
    };
    let (_, bottom) = low(shape);
    let (member_left, member_bottom) = if name == shape { (0.0, 0.0) } else { low(name) };
    let [pin_x, pin_y, loc_x, loc_y, width, height] =
        ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight"].map(|cell| o.num(name, cell));
    let top = bottom + o.num(shape, "Height");
    let (x, low_y) = (member_left + pin_x - loc_x, member_bottom + pin_y - loc_y);
    [x * UNITS, (top - (bottom + low_y + height)) * UNITS, width * UNITS, height * UNITS]
}

/// The margins of the block of the name of `of`, left, right, top and bottom, in units of the diagram.
fn margins(o: &Opened, of: &str) -> [f64; 4] {
    let laid = to_lay(o, of);
    let block = &laid.block;
    [block.left_margin, block.right_margin, block.top_margin, block.bottom_margin].map(|paper| paper / laid.scale * UNITS)
}

fn assert_near(found: [f64; 4], wanted: [f64; 4], what: &str) {
    assert!(found.iter().zip(wanted).all(|(found, wanted)| (found - wanted).abs() < NEAR), "{what}: {found:?}, wanted {wanted:?}");
}

/// The block that the bounds `words` of a name in the box `shape` ask for, when the words fit them: the bounds and the margins, round the same middle.
fn asked(shape: [f64; 4], words: [f64; 4], [left, right, top, bottom]: [f64; 4]) -> [f64; 4] {
    let [x, y, w, h] = words;
    [x - shape[0] - (left + right) / 2.0, y - shape[1] - (top + bottom) / 2.0, w + left + right, h + top + bottom]
}

#[test]
fn every_word_of_a_name_with_tight_bounds_is_whole() {
    diacraft_engine::measure::use_bundled_fonts();
    let o = open(&tight());
    for (of, name) in [
        ("n0", "New request"),
        ("n1", "Validate provided information"),
        ("n2", "Complete?"),
        ("n3", "Update payroll system"),
        ("n4", "Payroll ready"),
        ("n5", "Payroll system"),
        ("f2", "yes"),
    ] {
        assert_whole_words(&o, of, name);
    }
}

#[test]
fn a_name_s_block_is_its_bounds_and_its_margins_round_the_same_middle() {
    diacraft_engine::measure::use_bundled_fonts();
    let model = r#"<bpmn:process id="p"><bpmn:task id="t" name="Go"/><bpmn:exclusiveGateway id="g" name="Which"/></bpmn:process>"#;
    let shapes = [("t", [100.0, 0.0, 100.0, 80.0], [120.0, 30.0, 60.0, 20.0]), ("g", [300.0, 40.0, 40.0, 40.0], [290.0, 10.0, 60.0, 20.0])];
    let body: String = shapes.iter().map(|(of, shape, words)| named(of, *shape, *words)).collect();
    let o = open(&drawn_as(model, &styled("p", &body)));
    for (of, shape, words) in shapes {
        assert_near(block(&o, of), asked(shape, words, margins(&o, of)), of);
    }
}

#[test]
fn a_name_wider_than_its_bounds_widens_the_block_to_its_widest_word_about_the_middle() {
    diacraft_engine::measure::use_bundled_fonts();
    let o = open(&one_event("Unbreakableword", [108.0, 60.0, 20.0, 12.0]));
    assert_eq!(lines(&o, "s"), ["Unbreakableword"]);
    let [left, right, ..] = margins(&o, "s");
    let [x, _, width, _] = block(&o, "s");
    assert!(width > 20.0 + left + right + 1.0, "{width}");
    assert!((x + width / 2.0 - (108.0 + 10.0 - 100.0)).abs() < NEAR, "the middle stays: {x} {width}");
}

#[test]
fn a_name_under_its_figure_grows_downward_from_the_top_of_its_bounds() {
    diacraft_engine::measure::use_bundled_fonts();
    let o = open(&one_event("The order has arrived at the warehouse", [88.0, 60.0, 60.0, 12.0]));
    assert!(lines(&o, "s").len() > 1);
    let [_, _, top, bottom] = margins(&o, "s");
    let [_, y, _, height] = block(&o, "s");
    assert!((y - (60.0 - 20.0 - top)).abs() < NEAR, "the first line stays at the top of the bounds: {y}");
    assert!(height > 12.0 + top + bottom + 10.0, "{height}");
    assert_whole_words(&o, "s", "The order has arrived at the warehouse");
}

/// The bounds of the label of the element `of` in the BPMN file `xml`.
fn written_label(xml: &str, of: &str) -> [f64; 4] {
    let at = xml.find(&format!("bpmnElement=\"{of}\"")).unwrap_or_else(|| panic!("no shape of {of}"));
    let rest = &xml[at..];
    let end = rest.find("</bpmndi:BPMNShape>").or_else(|| rest.find("</bpmndi:BPMNEdge>")).unwrap();
    let block = &rest[..end];
    let label = &block[block.find("<bpmndi:BPMNLabel").unwrap_or_else(|| panic!("no label of {of}:\n{block}"))..];
    numbers(label)
}

/// The four numbers of the first `dc:Bounds` in `text`.
fn numbers(text: &str) -> [f64; 4] {
    let bounds = &text[text.find("<dc:Bounds ").unwrap_or_else(|| panic!("no bounds:\n{text}"))..];
    ["x", "y", "width", "height"].map(|name| {
        let from = bounds.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
        bounds[from..].split('"').next().unwrap().parse().unwrap()
    })
}

/// How far the figure of `of`, whose bounds were `bounds`, stands from there in the saved file `xml`: a page has room round what is drawn, so a drawing near the corner of its diagram is moved in.
fn moved_by(xml: &str, of: &str, bounds: [f64; 4]) -> [f64; 2] {
    let [x, y, ..] = numbers(&xml[xml.find(&format!("bpmnElement=\"{of}\"")).unwrap()..]);
    [x - bounds[0], y - bounds[1]]
}

/// The bounds `saved` without the move `by`.
fn moved_back([x, y, width, height]: [f64; 4], [dx, dy]: [f64; 2]) -> [f64; 4] {
    [x - dx, y - dy, width, height]
}

/// The model `text` opened and saved as a BPMN file, then that file opened and saved: both files.
fn saved_twice(text: &str) -> (String, String) {
    let mut o = open(text);
    let dir = Dir::new();
    let first = dir.path("t.bpmn");
    run(&mut o.s, "file.save_as", json!({"path": first, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": first}));
    let again_dir = Dir::new();
    let second = again_dir.path("t.bpmn");
    run(&mut again, "file.save_as", json!({"path": second, "force": true}));
    (std::fs::read_to_string(&first).unwrap(), std::fs::read_to_string(&second).unwrap())
}

#[test]
fn a_file_saved_again_has_the_bounds_of_every_name_that_it_had() {
    diacraft_engine::measure::use_bundled_fonts();
    let (first, second) = saved_twice(&tight());
    let by = moved_by(&first, "n0", TIGHT_PLACES[0].1);
    for (of, _, words) in TIGHT_PLACES {
        assert_near(moved_back(written_label(&first, of), by), words, of);
        assert_near(written_label(&second, of), written_label(&first, of), of);
    }
    assert_near(moved_back(written_label(&first, "f2"), by), FLOW_LABEL, "f2");
    // The writer writes no letter size, so the saved file opens with letters of 8 pt and not of 9. The box of the flow's word is then the size of the word within a unit, which sets its place alone.
    let [was, is] = [&first, &second].map(|xml| written_label(xml, "f2"));
    assert!(was.iter().zip(is).all(|(was, is)| (was - is).abs() < 1.0), "{was:?} {is:?}");
    assert_eq!(saved_twice(&second).0, second, "from the second save on, the same bytes");
}

#[test]
fn a_name_that_grew_is_saved_with_the_bounds_of_the_file_and_one_a_person_moves_with_its_block() {
    diacraft_engine::measure::use_bundled_fonts();
    let words = [88.0, 60.0, 60.0, 12.0];
    let model = one_event("The order has arrived at the warehouse", words);
    let (first, second) = saved_twice(&model);
    let by = moved_by(&first, "s", [100.0, 20.0, 36.0, 36.0]);
    assert_near(moved_back(written_label(&first, "s"), by), words, "grown");
    assert_eq!(first, second);
    let mut o = open(&model);
    let name = holder(&o, "s");
    let moved = o.num(name, "TxtPinY") - 1.0;
    run(&mut o.s, "sheet.set_cell", json!({"id": name, "cell": "TxtPinY", "formula": format!("{moved} in")}));
    let dir = Dir::new();
    let path = dir.path("t.bpmn");
    run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
    let [_, y, _, height] = written_label(&std::fs::read_to_string(&path).unwrap(), "s");
    assert!(y > words[1] + 80.0, "the words stand where they were put: {y}");
    assert!(height > words[3] + 10.0, "and take the height of the block: {height}");
}

/// Names whose bounds cannot be meant and names whose bounds can: of an activity `t` far out of its box and of an event `s` at the corner of the diagram, which come near their figure read from its
/// corner; of a gateway `g` 70 units under its figure, of an event `f` far under its figure and of an activity `u` a little beside its box, which do not. With `labels` the first two have their
/// bounds, else a label with the file's style and no bounds, so that their letters are of one size either way.
fn unmeant(labels: bool) -> String {
    let model = r#"<bpmn:process id="p"><bpmn:task id="t" name="Check"/><bpmn:startEvent id="s" name="Go"/><bpmn:exclusiveGateway id="g" name="Which"/><bpmn:startEvent id="f" name="Far"/><bpmn:task id="u" name="Beside"/></bpmn:process>"#;
    let styled_only = |of: &str, shape: [f64; 4]| {
        shape_with(of, shape, "").replace("</bpmndi:BPMNShape>", r#"<bpmndi:BPMNLabel labelStyle="st"/></bpmndi:BPMNShape>"#)
    };
    let shapes = UNMEANT.map(|(of, shape, words)| if labels || !["t", "s"].contains(&of) { named(of, shape, words) } else { styled_only(of, shape) });
    drawn_as(model, &styled("p", &shapes.concat()))
}

#[test]
fn bounds_that_cannot_be_meant_are_not_followed_and_are_no_part_of_the_page() {
    diacraft_engine::measure::use_bundled_fonts();
    let (o, without) = (open(&unmeant(true)), open(&unmeant(false)));
    for of in ["t", "s"] {
        assert_near(block(&o, of), block(&without, of), of);
    }
    for (of, shape, words) in &UNMEANT[2..] {
        let [x, y, ..] = block(&o, of);
        let [_, _, top, _] = margins(&o, of);
        assert!((x + block(&o, of)[2] / 2.0 - (words[0] + words[2] / 2.0 - shape[0])).abs() < NEAR, "{of} is followed: {x}");
        assert!((y - (words[1] - shape[1] - top)).abs() < 1.0, "{of} is followed: {y}");
    }
    assert!((o.page("PageHeight") - without.page("PageHeight")).abs() < 1e-9, "{}", o.page("PageHeight"));
    assert!((o.page("PageWidth") - without.page("PageWidth")).abs() < 1e-9, "{}", o.page("PageWidth"));
    o.assert_noted(LEFT, 2, &["S_t", "S_s"]);
}

#[test]
fn a_name_that_a_person_moves_far_from_its_figure_is_followed_again() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut o = open(&unmeant(true));
    let name = holder(&o, "g");
    let moved = o.num(name, "TxtPinY") - 200.0 / UNITS;
    run(&mut o.s, "sheet.set_cell", json!({"id": name, "cell": "TxtPinY", "formula": format!("{moved} in")}));
    let before = block(&o, "g");
    let dir = Dir::new();
    let path = dir.path("t.bpmn");
    run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path": path}));
    let again = Opened { s, result, _dir: dir };
    let after = block(&again, "g");
    assert!(before.iter().zip(after).all(|(a, b)| (a - b).abs() < 1.0), "{before:?} {after:?}");
    // The two whose bounds were not followed are saved as they were and are told again. The moved name is not among them.
    again.assert_noted(LEFT, 2, &["t_di", "s_di"]);
}

#[test]
fn bounds_that_were_not_followed_are_saved_unchanged() {
    diacraft_engine::measure::use_bundled_fonts();
    let (first, second) = saved_twice(&unmeant(true));
    for (of, _, words) in UNMEANT {
        assert_near(written_label(&first, of), words, of);
    }
    assert_eq!(first, second, "the same bytes");
}

#[test]
fn a_name_that_a_person_moves_is_saved_where_it_stands_though_its_file_bounds_were_not_followed() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut o = open(&unmeant(true));
    let name = holder(&o, "s");
    let moved = o.num(name, "TxtPinY") - 0.5;
    run(&mut o.s, "sheet.set_cell", json!({"id": name, "cell": "TxtPinY", "formula": format!("{moved} in")}));
    let dir = Dir::new();
    let path = dir.path("t.bpmn");
    run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
    let [x, ..] = written_label(&std::fs::read_to_string(&path).unwrap(), "s");
    assert!(x < 300.0, "not the bounds of the file: {x}");
}

fn placeless() -> String {
    let shapes: String = PLACELESS_PLACES.iter().map(|(of, bounds)| shape_with(of, *bounds, "")).collect();
    drawn_as(PLACELESS, &styled("p", &shapes))
}

#[test]
fn a_name_with_no_bounds_stands_on_the_lower_edge_of_its_shape_and_wraps_at_90_units() {
    diacraft_engine::measure::use_bundled_fonts();
    let o = open(&placeless());
    for (of, shape) in PLACELESS_PLACES {
        let [_, y, ..] = block(&o, of);
        assert!((y - shape[3]).abs() < NEAR, "{of}: the top of the block is on the lower edge: {y}");
    }
    let [left, right, ..] = margins(&o, "s");
    let [_, _, width, _] = block(&o, "s");
    assert!((width - 90.0 - left - right).abs() < NEAR, "{width}");
    assert!(lines(&o, "s").len() > 1);
    assert_whole_words(&o, "s", "The order has arrived at the warehouse and waits");
    for of in ["g", "d"] {
        assert_eq!(lines(&o, of).len(), 1, "{of}: {:?}", lines(&o, of));
    }
    let [_, _, long, _] = block(&o, "e");
    assert!(long > 90.0 + left + right, "a word is not broken: {long}");
    assert_eq!(lines(&o, "e").len(), 1, "{:?}", lines(&o, "e"));
}

#[test]
fn a_file_with_no_bounds_saved_and_opened_again_has_its_names_where_they_were() {
    diacraft_engine::measure::use_bundled_fonts();
    let before = open(&placeless());
    let (first, second) = saved_twice(&placeless());
    assert_eq!(first, second, "the same bytes");
    let after = open(&first);
    for (of, _) in PLACELESS_PLACES {
        assert_near(block(&after, of), block(&before, of), of);
    }
}
