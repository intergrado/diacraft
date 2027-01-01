//! The colors, the label places and the label sizes of a BPMN file on the shapes of the drawing (items 4 and 5).

use diacraft_doc::{CellAddr, FormulaSlot, Lookup, RowKey};

use super::*;

const COLOR: &str = "http://www.omg.org/spec/BPMN/non-normative/color/1.0";

/// The colors the files of these tests give, and how a cell holds them.
const FILL: &str = "#ffcc00";
const LINE: &str = "#003366";
const WORDS: &str = "#aa0000";

/// The page of the files of these tests, as DiaCraft's own plane says it: 816 by 1056 units, 96 to an inch.
const PAGE: &str = r#"diacraft:pageX="0" diacraft:pageY="0" diacraft:pageWidth="816" diacraft:pageHeight="1056""#;

/// Shapes of several kinds, each with its element and its box.
const KINDS: [(&str, &str, [f64; 4]); 5] = [
    ("t", r#"<bpmn:task id="t" name="Check"/>"#, [100.0, 0.0, 100.0, 80.0]),
    ("s", r#"<bpmn:startEvent id="s" name="Go"/>"#, [300.0, 0.0, 30.0, 30.0]),
    ("g", r#"<bpmn:exclusiveGateway id="g" name="Which"/>"#, [400.0, 0.0, 40.0, 40.0]),
    ("d", r#"<bpmn:dataObjectReference id="d" name="Form"/>"#, [500.0, 0.0, 36.0, 50.0]),
    ("k", r#"<bpmn:dataStoreReference id="k" name="Files"/>"#, [600.0, 0.0, 50.0, 50.0]),
];

/// `of` at `bounds` with all three colors.
fn painted(of: &str, bounds: [f64; 4]) -> String {
    let [x, y, w, h] = bounds;
    format!(
        r##"<bpmndi:BPMNShape id="S_{of}" bpmnElement="{of}" color:background-color="#FFCC00" color:border-color="{LINE}"><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/><bpmndi:BPMNLabel color:color="{WORDS}"/></bpmndi:BPMNShape>"##
    )
}

/// The file `model` with `diagrams` after what it holds.
fn drawn(model: &str, diagrams: &str) -> String {
    model.replace("</bpmn:definitions>", &format!("{diagrams}</bpmn:definitions>"))
}

/// A diagram whose plane names `of`, with the namespace of the colors declared.
fn colored(of: &str, body: &str) -> String {
    diagram_of(of, &format!(r#"xmlns:color="{COLOR}""#), body)
}

fn cell(o: &Opened, id: u32, name: &str) -> String {
    o.cell(id, &CellAddr::direct(name))
}

/// The members of the shape of `of`, in order.
fn members(o: &Opened, of: &str) -> Vec<u32> {
    o.shape(o.of(of)).children.iter().map(|member| member.id).collect()
}

/// The shape that draws the outline of `of` and the one that holds its name: the first member and the last, or the shape itself.
fn body_and_name(o: &Opened, of: &str) -> (u32, u32) {
    let id = o.of(of);
    let members = members(o, of);
    (members.first().copied().unwrap_or(id), members.last().copied().unwrap_or(id))
}

fn words_color(o: &Opened, id: u32) -> String {
    o.cell(id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"))
}

#[test]
fn a_task_an_event_a_gateway_and_a_data_object_take_the_three_colors_of_the_file() {
    let model = process(
        r#"<bpmn:task id="t" name="Check"/><bpmn:startEvent id="s" name="Go"/><bpmn:exclusiveGateway id="g" name="Which"/><bpmn:dataObjectReference id="d" name="Form"/>"#,
    );
    let shapes =
        [("t", [100.0, 0.0, 100.0, 80.0]), ("s", [300.0, 0.0, 30.0, 30.0]), ("g", [400.0, 0.0, 40.0, 40.0]), ("d", [500.0, 0.0, 36.0, 50.0])];
    let body: String = shapes.iter().map(|(of, bounds)| painted(of, *bounds)).collect();
    let o = open(&drawn(&model, &colored("p", &body)));
    for (of, _) in shapes {
        let (body, name) = body_and_name(&o, of);
        assert_eq!(cell(&o, body, "FillForegnd"), FILL, "{of} fill");
        assert_eq!(cell(&o, body, "LineColor"), LINE, "{of} line");
        assert_eq!(words_color(&o, name), WORDS, "{of} words");
        for member in members(&o, of).iter().filter(|member| **member != name) {
            assert_eq!(cell(&o, *member, "LineColor"), LINE, "{of}: every outline of the figure");
        }
    }
    o.assert_noted("bpmn_extension_ignored", 0, &[]);
}

#[test]
fn a_pool_its_lanes_a_note_a_group_a_store_and_the_flows_take_their_colors() {
    let model = defs(
        r#"<bpmn:collaboration id="c"><bpmn:participant id="pw" name="Shop" processRef="p"/></bpmn:collaboration>
        <bpmn:process id="p"><bpmn:laneSet><bpmn:lane id="one" name="One"/><bpmn:lane id="two" name="Two"/></bpmn:laneSet>
        <bpmn:task id="a" name="A"/><bpmn:task id="b" name="B"/><bpmn:dataStoreReference id="k" name="Files"/><bpmn:textAnnotation id="n"><bpmn:text>Note</bpmn:text></bpmn:textAnnotation>
        <bpmn:group id="gr"/><bpmn:sequenceFlow id="f" name="Then" sourceRef="a" targetRef="b"/></bpmn:process>"#,
    );
    let lane = |of: &str, y: f64, more: &str| {
        format!(r#"<bpmndi:BPMNShape id="S_{of}" bpmnElement="{of}" {more}><dc:Bounds x="30" y="{y}" width="770" height="200"/></bpmndi:BPMNShape>"#)
    };
    let line = format!(
        r#"<bpmndi:BPMNEdge id="E_f" bpmnElement="f" color:border-color="{LINE}"><di:waypoint x="200" y="100"/><di:waypoint x="400" y="100"/><bpmndi:BPMNLabel color:color="{WORDS}"/></bpmndi:BPMNEdge>"#
    );
    let body = [
        painted("pw", [0.0, 0.0, 800.0, 400.0]),
        lane("one", 0.0, r##"color:background-color="#00ff00""##),
        lane("two", 200.0, ""),
        painted("a", [100.0, 60.0, 100.0, 80.0]),
        painted("b", [400.0, 60.0, 100.0, 80.0]),
        painted("k", [600.0, 60.0, 50.0, 50.0]),
        painted("n", [100.0, 250.0, 100.0, 40.0]),
        painted("gr", [300.0, 250.0, 100.0, 80.0]),
        line,
    ]
    .concat();
    let o = open(&drawn(&model, &colored("c", &body)));
    let (frame, two) = (o.of("pw"), o.of("two"));
    assert_eq!((cell(&o, frame, "FillForegnd"), cell(&o, frame, "LineColor")), (FILL.to_owned(), LINE.to_owned()));
    assert_eq!(words_color(&o, frame), WORDS);
    assert_eq!(cell(&o, o.of("one"), "FillForegnd"), "#00ff00");
    assert_eq!(cell(&o, two, "FillPattern"), "0", "a lane with no color of its own lets the pool's show");
    for of in ["k", "gr"] {
        let (body, name) = body_and_name(&o, of);
        assert_eq!((cell(&o, body, "FillForegnd"), cell(&o, body, "FillPattern")), (FILL.to_owned(), "1".to_owned()), "{of}");
        assert_eq!(cell(&o, body, "LineColor"), LINE, "{of}");
        assert_eq!(words_color(&o, name), WORDS, "{of}");
    }
    // A note holds its words itself.
    let (bracket, _) = body_and_name(&o, "n");
    assert_eq!((cell(&o, bracket, "FillForegnd"), cell(&o, bracket, "LineColor")), (FILL.to_owned(), LINE.to_owned()));
    assert_eq!(words_color(&o, o.of("n")), WORDS);
    let flow = o.of("f");
    assert_eq!((cell(&o, flow, "LineColor"), words_color(&o, flow)), (LINE.to_owned(), WORDS.to_owned()));
}

#[test]
fn a_color_of_another_form_is_counted_once_and_changes_nothing() {
    let model = process(r#"<bpmn:task id="t" name="Check"/><bpmn:task id="u" name="Send"/>"#);
    let shape = |of: &str, x: f64, more: &str| shape_with(of, [x, 0.0, 100.0, 80.0], more);
    let body = [
        shape("t", 0.0, r##"color:background-color="#FFF" color:border-color="red""##),
        shape("u", 200.0, r##"color:background-color="#12345g" color:border-color="""##),
    ]
    .concat();
    let o = open(&drawn(&model, &colored("p", &body)));
    o.assert_noted("bpmn_settings_kept", 1, &[COLOR]);
    let plain = open(&drawn(&model, &diagram(&[shape("t", 0.0, ""), shape("u", 200.0, "")].concat())));
    for of in ["t", "u"] {
        let (body, _) = body_and_name(&o, of);
        let (usual, _) = body_and_name(&plain, of);
        for name in ["FillForegnd", "LineColor"] {
            assert_eq!(cell(&o, body, name), cell(&plain, usual, name), "{of} {name}");
        }
    }
}

#[test]
fn the_colors_of_a_tool_in_a_namespace_of_its_own_are_counted() {
    let model = process(r#"<bpmn:task id="t"/>"#);
    let body = shape_with("t", [0.0, 0.0, 100.0, 80.0], r##"xmlns:bioc="http://example.com/bioc" bioc:fill="#ff0000""##);
    let o = open(&drawn(&model, &diagram(&body)));
    o.assert_noted("bpmn_settings_kept", 1, &["http://example.com/bioc"]);
}

/// The box of a label, as the file says it.
fn label_at([x, y, w, h]: [f64; 4]) -> String {
    format!(r#"<bpmndi:BPMNLabel><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/></bpmndi:BPMNLabel>"#)
}

/// `of` at `bounds` with its label at `label`.
fn labelled(of: &str, bounds: [f64; 4], label: [f64; 4]) -> String {
    let [x, y, w, h] = bounds;
    format!(
        r#"<bpmndi:BPMNShape id="S_{of}" bpmnElement="{of}"><dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/>{}</bpmndi:BPMNShape>"#,
        label_at(label)
    )
}

fn on_page(model: &str, body: &str, resolution: &str) -> String {
    let plane = format!(
        r#"<bpmndi:BPMNDiagram resolution="{resolution}"><bpmndi:BPMNPlane bpmnElement="p" {PAGE}>{body}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#
    );
    drawn(model, &plane)
}

/// The cells of the block of the name of `of`, as numbers, and where the block is on the page: its middle and its size, in inches.
fn block(o: &Opened, of: &str) -> [f64; 4] {
    let id = o.of(of);
    let name = members(o, of).last().copied().unwrap_or(id);
    let found = |shape: u32, cell_name: &str| cell(o, shape, cell_name).parse::<f64>().ok();
    let read = |shape: u32, cell_name: &str| found(shape, cell_name).unwrap();
    let corner = |shape: u32| (read(shape, "PinX") - read(shape, "LocPinX"), read(shape, "PinY") - read(shape, "LocPinY"));
    let (mut left, mut bottom) = corner(id);
    if name != id {
        let (x, y) = corner(name);
        (left, bottom) = (left + x, bottom + y);
    }
    // A block that no cell says is the box of the shape.
    let width = found(name, "TxtWidth").unwrap_or_else(|| read(name, "Width"));
    let height = found(name, "TxtHeight").unwrap_or_else(|| read(name, "Height"));
    let pin = |cell_name: &str, whole: &str| found(name, cell_name).unwrap_or_else(|| read(name, whole) / 2.0);
    let (x, y) = (pin("TxtPinX", "Width"), pin("TxtPinY", "Height"));
    let loc = |cell_name: &str, size: f64| found(name, cell_name).unwrap_or(size / 2.0);
    [left + x - loc("TxtLocPinX", width) + width / 2.0, bottom + y - loc("TxtLocPinY", height) + height / 2.0, width, height]
}

/// Whether the name of `of` has a block of its own, and not what its master's formula comes to at the size of the shape.
fn has_own_block(o: &Opened, of: &str) -> bool {
    let id = o.of(of);
    let name = members(o, of).last().copied().unwrap_or(id);
    let shape = if name == id { o.shape(id) } else { o.shape(id).children.iter().next_back().unwrap() };
    shape.sheet.cell("TxtPinX").is_some_and(|cell| !matches!(cell.formula, FormulaSlot::Inherit))
}

/// The box of a label at `units` to the inch that stands where the block is on the page of 1056 units.
fn box_of([x, y, w, h]: [f64; 4]) -> [f64; 4] {
    [(x - w / 2.0) * 96.0, 1056.0 - (y + h / 2.0) * 96.0, w * 96.0, h * 96.0]
}

/// The way in: the label of the start event, a box 1 by 0.25 inch with its middle 0.4 inch under the event's. The box is that of the words: the block is it and the name's margins of 2 pt
/// round the same middle.
#[test]
fn v25_the_label_of_an_event_stands_where_the_file_has_it() {
    let model = process(r#"<bpmn:startEvent id="s" name="Go"/>"#);
    let o = open(&on_page(&model, &labelled("s", [81.0, 81.0, 30.0, 30.0], [48.0, 122.4, 96.0, 24.0]), "96"));
    assert_all_near("block", &block(&o, "s"), &[1.0, 9.6, 1.0 + 4.0 / 72.0, 0.25 + 4.0 / 72.0]);
}

#[test]
fn a_label_in_a_file_with_72_units_to_the_inch_is_measured_in_inches() {
    let model = process(r#"<bpmn:task id="t" name="Check"/>"#);
    let body = labelled("t", [0.0, 0.0, 72.0, 72.0], [144.0, 0.0, 72.0, 36.0]);
    let o = open(&drawn(&model, &diagram_of("p", r#"resolution="72""#, &body)));
    let [_, _, width, height] = block(&o, "t");
    assert_all_near("size", &[width, height], &[1.0 + 4.0 / 72.0, 0.5 + 4.0 / 72.0]);
}

#[test]
fn a_box_that_says_what_the_master_has_sets_nothing_and_one_far_outside_the_figure_is_taken() {
    let model = process(r#"<bpmn:startEvent id="s" name="Go"/><bpmn:task id="t" name="Check"/>"#);
    let at = |id: &str| if id == "s" { [81.0, 81.0, 30.0, 30.0] } else { [200.0, 60.0, 100.0, 80.0] };
    let plain = open(&on_page(&model, &[shape("s", at("s")), shape("t", at("t"))].concat(), "96"));
    // The bounds in a file are the box of the words: the master's block less its margins, 2 pt a side on an event and on a task.
    let words = |[x, y, w, h]: [f64; 4], margin: f64| [x, y, w - 2.0 * margin, h - 2.0 * margin];
    let (event_box, task_box) = (box_of(words(block(&plain, "s"), 2.0 / 72.0)), box_of(words(block(&plain, "t"), 2.0 / 72.0)));
    let same = open(&on_page(&model, &[labelled("s", at("s"), event_box), labelled("t", at("t"), task_box)].concat(), "96"));
    assert!(!has_own_block(&same, "s") && !has_own_block(&same, "t"), "nothing is set for the master's own block");
    // Far bounds are taken for an event, unless they are those counted from the figure's own corner. Those of an activity that do not touch it and lie far from it are left.
    let box_far_off = [600.0, 600.0, 96.0, 24.0];
    let far = open(&on_page(&model, &[labelled("s", at("s"), box_far_off), labelled("t", at("t"), box_far_off)].concat(), "96"));
    assert_all_near("block", &block(&far, "s"), &[6.75, 1056.0 / 96.0 - 612.0 / 96.0, 1.0 + 4.0 / 72.0, 0.25 + 4.0 / 72.0]);
    assert!(!has_own_block(&far, "t"), "nothing is set for a task whose bounds are left");
}

#[test]
fn a_label_whose_box_has_no_height_is_passed_over() {
    let model = process(r#"<bpmn:startEvent id="s" name="Go"/>"#);
    let o = open(&on_page(&model, &labelled("s", [81.0, 81.0, 30.0, 30.0], [48.0, 122.4, 96.0, 0.0]), "96"));
    assert!(!has_own_block(&o, "s"));
}

#[test]
fn the_label_of_a_flow_far_from_its_line_stands_where_the_file_has_it() {
    let model = process(r#"<bpmn:task id="a"/><bpmn:task id="b"/><bpmn:sequenceFlow id="f" name="Then" sourceRef="a" targetRef="b"/>"#);
    let path = r#"<di:waypoint x="100" y="100"/><di:waypoint x="300" y="100"/>"#;
    let flow = format!(r#"<bpmndi:BPMNEdge id="E_f" bpmnElement="f">{path}{}</bpmndi:BPMNEdge>"#, label_at([150.0, 400.0, 96.0, 24.0]));
    let body = [shape("a", [0.0, 60.0, 100.0, 80.0]), shape("b", [300.0, 60.0, 100.0, 80.0]), flow].concat();
    let o = open(&on_page(&model, &body, "96"));
    let id = o.of("f");
    let read = |name: &str| cell(&o, id, name).parse::<f64>().unwrap();
    let from = (read("BeginX"), read("BeginY"));
    let angle = (read("EndY") - from.1).atan2(read("EndX") - from.0);
    let (x, y) = (read("TxtPinX"), read("TxtPinY"));
    let at = (from.0 + x * angle.cos() - y * angle.sin(), from.1 + x * angle.sin() + y * angle.cos());
    assert_all_near("middle", &[at.0, at.1], &[198.0 / 96.0, (1056.0 - 412.0) / 96.0]);
    // The block of a flow's name is the box of its words and the margins of 4 pt round it.
    assert_all_near("size", &[read("TxtWidth"), read("TxtHeight")], &[1.0 + 8.0 / 72.0, 0.25 + 8.0 / 72.0]);
}

/// `model` with a diagram of `resolution` units to the inch whose plane names `of` and holds `body`, and the label style `L` with the font size `size`.
fn styled(model: &str, (of, resolution): (&str, &str), body: &str, size: &str) -> String {
    let font = format!(r#"<dc:Font name="Arial" size="{size}" isBold="true"/>"#);
    let style = format!(r#"<bpmndi:BPMNLabelStyle id="L">{font}</bpmndi:BPMNLabelStyle>"#);
    let plane = format!(r#"<bpmndi:BPMNPlane bpmnElement="{of}">{body}</bpmndi:BPMNPlane>"#);
    drawn(model, &format!(r#"<bpmndi:BPMNDiagram resolution="{resolution}">{plane}{style}</bpmndi:BPMNDiagram>"#))
}

/// `of` at `bounds` with a label of the style `L`.
fn sized(of: &str, [x, y, w, h]: [f64; 4]) -> String {
    let bounds = format!(r#"<dc:Bounds x="{x}" y="{y}" width="{w}" height="{h}"/>"#);
    format!(r#"<bpmndi:BPMNShape bpmnElement="{of}">{bounds}<bpmndi:BPMNLabel labelStyle="L"/></bpmndi:BPMNShape>"#)
}

fn character(name: &str) -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), name)
}

/// The size of the words that the shape `id` holds, in points.
fn points(o: &Opened, id: u32) -> f64 {
    o.cell(id, &character("Size")).parse::<f64>().unwrap() * 72.0
}

/// Whether the shape `id`, or the member of one, says the size of its words itself.
fn has_own_size(o: &Opened, id: u32) -> bool {
    let shapes = o.page_shapes(0).into_iter().flat_map(|shape| std::iter::once(shape).chain(shape.children.iter().map(AsRef::as_ref)));
    shapes.filter(|shape| shape.id == id).any(|shape| matches!(shape.sheet.lookup(&character("Size")), Lookup::Found(_)))
}

/// A size is in units of the diagram, so 12 of them are 9 points where 96 make an inch, and 12 where 72 do. The rest of the font is not read.
#[test]
fn the_words_of_a_shape_have_the_size_of_the_style_of_its_label() {
    let model = process(&KINDS.map(|(_, element, _)| element).concat());
    let body = KINDS.map(|(of, _, bounds)| sized(of, bounds)).concat();
    let plain = open(&drawn(&model, &diagram(&KINDS.map(|(of, _, bounds)| shape(of, bounds)).concat())));
    for (resolution, size, wanted) in [("96", "12", 9.0), ("72", "12", 12.0), ("72", "9", 9.0), ("96", "20", 15.0)] {
        let o = open(&styled(&model, ("p", resolution), &body, size));
        for (of, _, _) in KINDS {
            let (_, name) = body_and_name(&o, of);
            assert_all_near(of, &[points(&o, name)], &[wanted]);
            let (_, usual) = body_and_name(&plain, of);
            for other in ["Font", "Style"] {
                assert_eq!(o.cell(name, &character(other)), plain.cell(usual, &character(other)), "{of} {other}");
            }
        }
    }
}

#[test]
fn a_size_that_no_label_has_and_the_masters_own_set_nothing() {
    let model = process(&KINDS.map(|(_, element, _)| element).concat());
    let plain = open(&drawn(&model, &diagram(&KINDS.map(|(of, _, bounds)| shape(of, bounds)).concat())));
    for (of, _, bounds) in KINDS {
        let usual = points(&plain, body_and_name(&plain, of).1);
        let own = format!("{}", usual * 96.0 / 72.0);
        for size in ["", "0", "-3", "NaN", "1e9", own.as_str()] {
            let o = open(&styled(&model, ("p", "96"), &sized(of, bounds), size));
            let (_, name) = body_and_name(&o, of);
            assert!(!has_own_size(&o, name), "{of} {size}");
            assert_all_near(of, &[points(&o, name)], &[usual]);
        }
        let larger = format!("{}", usual * 2.0);
        let o = open(&styled(&model, ("p", "96"), &sized(of, bounds), &larger));
        assert!(has_own_size(&o, body_and_name(&o, of).1), "{of} {larger}");
    }
}

/// The name of a flow is one line as long as its letters make it, whether the file has the path or DiaCraft routes it.
#[test]
fn the_names_of_a_pool_a_lane_and_a_flow_have_the_size_of_their_labels() {
    let model = defs(
        r#"<bpmn:collaboration id="c"><bpmn:participant id="pw" name="Shop" processRef="p"/></bpmn:collaboration>
        <bpmn:process id="p"><bpmn:laneSet><bpmn:lane id="one" name="One"/></bpmn:laneSet><bpmn:task id="a" name="A"/><bpmn:task id="b" name="B"/>
        <bpmn:sequenceFlow id="f" name="The goods are on their way to the customer" sourceRef="a" targetRef="b"/></bpmn:process>"#,
    );
    let shapes = |shape: fn(&str, [f64; 4]) -> String| {
        let places = [("pw", [0.0, 0.0, 800.0, 200.0]), ("one", [30.0, 0.0, 770.0, 200.0])];
        let tasks = [("a", [100.0, 60.0, 100.0, 80.0]), ("b", [400.0, 60.0, 100.0, 80.0])];
        places.into_iter().chain(tasks).map(|(of, bounds)| shape(of, bounds)).collect::<String>()
    };
    let edge = |path: &str, label: &str| format!(r#"<bpmndi:BPMNEdge bpmnElement="f">{path}{label}</bpmndi:BPMNEdge>"#);
    for path in [r#"<di:waypoint x="200" y="100"/><di:waypoint x="400" y="100"/>"#, ""] {
        let plain = open(&drawn(&model, &diagram_of("c", "", &format!("{}{}", shapes(shape), edge(path, "")))));
        let body = format!("{}{}", shapes(sized), edge(path, r#"<bpmndi:BPMNLabel labelStyle="L"/>"#));
        let o = open(&styled(&model, ("c", "96"), &body, "24"));
        assert_all_near("points", &["pw", "one", "f"].map(|of| points(&o, o.of(of))), &[18.0; 3]);
        let [large, usual] = [&o, &plain].map(|o| o.num(o.of("f"), "TxtWidth"));
        assert!(large > usual * 1.5, "{large} beside {usual}");
        assert_eq!(o.ends("f"), plain.ends("f"));
    }
}

/// The least and the largest size, where an inch is one unit and where it is ten thousand, are drawn as any other.
#[test]
fn a_size_at_its_limits_opens() {
    let model = process(KINDS[0].1);
    for resolution in ["1", "10000"] {
        for size in ["1", "400"] {
            let o = open(&styled(&model, ("p", resolution), &sized("t", KINDS[0].2), size));
            let wanted = size.parse::<f64>().unwrap() * 72.0 / resolution.parse::<f64>().unwrap();
            assert_all_near("points", &[points(&o, body_and_name(&o, "t").1)], &[wanted]);
            o.doc().validate().unwrap();
        }
    }
}

#[test]
fn a_file_with_no_colors_and_no_label_places_is_drawn_as_before() {
    let o = open(&defs(V1));
    assert!(o.shape(o.of("t")).sheet.cell("LineColor").is_none() && !has_own_block(&o, "t") && !has_own_block(&o, "s"));
    assert!(!o.classes().contains(&"bpmn_extension_ignored".to_owned()), "{:?}", o.classes());
}
