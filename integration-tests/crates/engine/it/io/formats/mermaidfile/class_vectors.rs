//! The drawing a Mermaid class diagram opens as: the test vectors that end in shapes, cells and glue. The reader's own tests (`crates/mermaid`)
//! hold the syntax and the limits, and the sizes, the table of relations and the order of the pairs have tests of their own.

use diacraft_doc::{Resolver, SheetRef, alt_text};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::drawiofile::drawio_paste::words_of;
use crate::run;
use crate::support::native_common::Dir;
use crate::support::opened::{Opened, assert_near, assert_white_space};

const CLASS: &str = "uml-class.class";
const INTERFACE: &str = "uml-class.interface";
const ENUMERATION: &str = "uml-class.enumeration";
const MEMBER: &str = "uml-class.member";
const SEPARATOR: &str = "uml-class.separator";
const GENERALIZATION: &str = "uml-class.generalization";
const REALIZATION: &str = "uml-class.realization";
const COMPOSITION: &str = "uml-class.composition";
const AGGREGATION: &str = "uml-class.aggregation";
const DIRECTED: &str = "uml-class.directed-association";
const DEPENDENCY: &str = "uml-class.dependency";
const ASSOCIATION: &str = "uml-class.association";

const MASTERS: [&str; 12] =
    [CLASS, INTERFACE, ENUMERATION, MEMBER, SEPARATOR, GENERALIZATION, REALIZATION, COMPOSITION, AGGREGATION, DIRECTED, DEPENDENCY, ASSOCIATION];

/// The space between two ranks, at the least, in inches.
const SPACE: f64 = 50.0 / 96.0;

/// What a saved drawing must keep of a shape, with other shapes told by their places in the page's order, which a file keeps where it may not keep their `ID`s.
#[derive(Debug, PartialEq)]
struct Kept {
    /// The ends of a connector, or the pin and size of any other shape, to a thousandth.
    numbers: Vec<f64>,
    words: String,
    glue: Vec<(String, usize, u32)>,
    /// The items of a class, in their order.
    items: Vec<usize>,
}

fn open(text: &str) -> Opened {
    Opened::file("t.mmd", text.as_bytes())
}

fn diagram(body: &str) -> Opened {
    open(&format!("classDiagram\n{body}"))
}

/// The id of the master of the catalogue that `shape` is an instance of, `""` for a shape with none.
fn master(o: &Opened, shape: u32) -> &'static str {
    let name = o.shape(shape).master.and_then(|master| o.doc().master(master)).and_then(|master| master.name_u.clone());
    MASTERS.into_iter().find(|id| name.as_deref() == Some(diacraft_engine::stencil::find_master(id).unwrap().name)).unwrap_or_default()
}

fn ids(o: &Opened) -> Vec<u32> {
    o.shapes().map(|shape| shape.id).collect()
}

fn of(o: &Opened, masters: &[&str]) -> Vec<u32> {
    ids(o).into_iter().filter(|id| masters.contains(&master(o, *id))).collect()
}

fn classes(o: &Opened) -> Vec<u32> {
    of(o, &[CLASS, INTERFACE, ENUMERATION])
}

/// The texts of the multiplicities: the shapes of no master that are no connector.
fn counts(o: &Opened) -> Vec<u32> {
    o.shapes().filter(|shape| shape.master.is_none() && shape.sheet.cell("BeginX").is_none()).map(|shape| shape.id).collect()
}

fn text(o: &Opened, id: u32) -> String {
    o.paragraphs(id).into_iter().map(|paragraph| paragraph.1).collect::<Vec<_>>().join("\n")
}

fn texts(o: &Opened, ids: &[u32]) -> Vec<String> {
    ids.iter().map(|id| text(o, *id)).collect()
}

/// The box of a shape on the page, by its local pin: left, bottom, right, top.
fn box_of(o: &Opened, id: u32) -> [f64; 4] {
    let [x, y, w, h, lx, ly] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|cell| o.num(id, cell));
    [x - lx, y - ly, x - lx + w, y - ly + h]
}

fn info(s: &mut Session, list: u32) -> Value {
    run(s, "list.info", json!({"id": list}))
}

fn items(info: &Value) -> Vec<u32> {
    info["items"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

fn members(o: &mut Opened, class: u32) -> Vec<String> {
    let held = items(&info(&mut o.s, class));
    held.iter().map(|id| text(o, *id)).collect()
}

/// The connector's shapes at its begin and at its end.
fn ends(o: &Opened, connector: u32) -> (u32, u32) {
    let glue = o.glue();
    let at = |end: &str| glue.iter().find(|g| g.0 == connector && g.1 == end).map(|g| g.2).unwrap();
    (at("BeginX"), at("EndX"))
}

fn connector_masters(o: &Opened) -> Vec<&'static str> {
    o.connectors().into_iter().map(|id| master(o, id)).collect()
}

/// Every place of every shape of the page, for comparing one drawing with another.
fn placed(o: &Opened) -> Vec<(u32, [f64; 4])> {
    ids(o).into_iter().filter(|id| o.shape(*id).sheet.cell("BeginX").is_none()).map(|id| (id, box_of(o, id))).collect()
}

fn assert_same_places(before: &[(u32, [f64; 4])], after: &[(u32, [f64; 4])]) {
    assert_eq!(before.len(), after.len());
    for ((id, was), (_, is)) in before.iter().zip(after) {
        for (was, is) in was.iter().zip(is) {
            assert_near(&format!("shape {id}"), *is, *was);
        }
    }
}

#[test]
fn v1_a_class_is_a_list_of_its_attributes_a_separator_and_its_methods() {
    let mut o = diagram("class Duck{\n+String beakColor\n+swim()\n+quack() bool\n}");
    let file = &o.result["file"];
    assert_eq!((file["variant"].as_str(), file["diagram"].as_str(), file["pages"].as_u64()), (Some("mermaid"), Some("class"), Some(1)));
    assert_eq!(o.result["imported"]["notes"], json!([]));
    let duck = o.node("Duck");
    assert_eq!((master(&o, duck), text(&o, duck).as_str()), (CLASS, "Duck"));
    let held = info(&mut o.s, duck);
    assert_eq!((held["kind"].as_str(), held["laid"].as_bool()), (Some("classifier"), Some(true)), "{held}");
    let items = items(&held);
    assert_eq!(items.iter().map(|id| master(&o, *id)).collect::<Vec<_>>(), [MEMBER, SEPARATOR, MEMBER, MEMBER]);
    assert_eq!(texts(&o, &items), ["+String beakColor", "", "+swim()", "+quack() : bool"]);
    assert_eq!(classes(&o), [duck]);
}

/// The sizes on a page of US units, which a new drawing has, and that the list's own layout moves nothing.
#[test]
fn v2_a_class_has_the_size_its_list_gives_it_and_a_later_layout_moves_nothing() {
    let mut o = diagram(
        "class Duck{\n+String beakColor\n+swim()\n+quack() bool\n}\nclass A\nclass Long{\n+an operation with a very long name that wraps when the class cannot be any wider than six inches and so has to grow() bool\n+x\n}",
    );
    let duck = o.node("Duck");
    assert_near("width", o.num(duck, "Width"), 2.5);
    assert_near("height", o.num(duck, "Height"), 1.28125);
    let empty = o.node("A");
    assert_near("empty height", o.num(empty, "Height"), 0.5);
    assert!(items(&info(&mut o.s, empty)).is_empty());
    let long = o.node("Long");
    assert_near("widest", o.num(long, "Width"), 6.0);
    let before = placed(&o);
    for class in [duck, long] {
        let first = items(&info(&mut o.s, class))[0];
        run(&mut o.s, "list.reorder", json!({"list": class, "ids": [first], "at": 1}));
    }
    assert_same_places(&before, &placed(&o));
}

/// For the two other masters: on a US page an interface and an enumeration are as high as the ones that are dropped, their items stand one under the other with no
/// gap, and the list's own layout moves nothing.
#[test]
fn an_interface_and_an_enumeration_have_the_size_their_list_gives_them_and_a_later_layout_moves_nothing() {
    let mut o = diagram("class Shape{\n<<interface>>\n+int sides\n+area() float\n}\nclass Color{\n<<enumeration>>\nRED\n+name() String\n}");
    let lists = [(o.node("Shape"), INTERFACE), (o.node("Color"), ENUMERATION)];
    for (list, kind) in lists {
        assert_eq!(master(&o, list), kind);
        assert_near("width", o.num(list, "Width"), 2.5);
        assert_near("height", o.num(list, "Height"), 15.1368 / 25.4 + 0.59375);
        let [left, bottom, right, _] = box_of(&o, list);
        let held = items(&info(&mut o.s, list));
        assert_eq!(held.iter().map(|id| master(&o, *id)).collect::<Vec<_>>(), [MEMBER, SEPARATOR, MEMBER]);
        let boxes: Vec<[f64; 4]> = held.iter().map(|id| box_of(&o, *id)).collect();
        for at in &boxes {
            assert_near("the left margin", at[0] - left, 0.03125);
            assert_near("the right margin", right - at[2], 0.03125);
        }
        assert_near("the separator", boxes[1][3] - boxes[1][1], 0.03125);
        assert_near("the separator under the first member", boxes[0][1], boxes[1][3]);
        assert_near("the second member under the separator", boxes[1][1], boxes[2][3]);
        assert_near("the lower margin", boxes[2][1] - bottom, 0.03125);
    }
    let before = placed(&o);
    for (list, _) in lists {
        let first = items(&info(&mut o.s, list))[0];
        run(&mut o.s, "list.reorder", json!({"list": list, "ids": [first], "at": 1}));
    }
    assert_same_places(&before, &placed(&o));
}

#[test]
fn v3_member_statements_give_a_class_its_members() {
    let mut o = diagram("class A\nA : +int age\nA: -x : int\nB : run()");
    let (a, b) = (o.node("A"), o.node("B"));
    assert_eq!(members(&mut o, a), ["+int age", "-x : int"]);
    assert_eq!(members(&mut o, b), ["run()"]);
}

#[test]
fn v4_generic_types_show_angle_brackets() {
    let mut o = diagram("class Square~Shape~{\nList~int~ position\nsetPoints(List~int~ points)\n+getMatrix() List~List~int~~\n~Map~K, V~ m\n}");
    let square = classes(&o)[0];
    assert_eq!(text(&o, square), "Square<Shape>");
    assert_eq!(members(&mut o, square), ["List<int> position", "~Map<K, V> m", "", "setPoints(List<int> points)", "+getMatrix() : List<List<int>>"]);
}

#[test]
fn v5_static_members_are_underlined_and_abstract_ones_italic() {
    let mut o = diagram("class A{\n+count$\n+draw()*\n+make()$ A\n}");
    let a = o.node("A");
    let held = items(&info(&mut o.s, a));
    assert_eq!(texts(&o, &held), ["+count", "", "+draw()", "+make() : A"]);
    assert_eq!([held[0], held[2], held[3]].map(|id| o.letter(id, "Style")), ["4", "2", "4"]);
}

#[test]
fn v6_the_first_annotation_names_the_master_and_a_service_is_shown() {
    let o = diagram("class S <<interface>>\nclass C{\n<<enumeration>>\nRED\n}\nclass V\n<<Service>> V");
    let masters: Vec<&str> = ["S", "C", "V"].iter().map(|name| master(&o, o.node(name))).collect();
    assert_eq!(masters, [INTERFACE, ENUMERATION, CLASS]);
    let keyword = o.shape(o.node("V")).children.get(2).unwrap().text.as_ref().unwrap();
    assert!(format!("{keyword:?}").contains("\u{ab}Service\u{bb}"), "{keyword:?}");
    let dir = Dir::new();
    let file = dir.write("t.mmd", b"classDiagram\n<<x>> Z");
    let said = Session::isolated().execute("file.open", &json!({"path": file})).unwrap_err().to_string();
    assert!(said.contains("class diagram") && said.contains("line 2"), "{said}");
}

#[test]
fn v7_labels_and_backticked_names_are_the_texts() {
    let o = diagram("class A[\"Animal, with *!\"]\nclass `Car Class`\n`Car Class` --> A : has");
    assert_eq!(texts(&o, &classes(&o)), ["Animal, with *!", "Car Class"]);
    assert_eq!(texts(&o, &o.connectors()), ["has"]);
}

/// The eight kinds, with the mark at either end.
#[test]
fn v8_each_kind_of_relation_has_its_master_and_direction() {
    let kinds = [
        ("A <|-- B", GENERALIZATION, "B"),
        ("A *-- B", COMPOSITION, "A"),
        ("A o-- B", AGGREGATION, "A"),
        ("A --> B", DIRECTED, "A"),
        ("A -- B", ASSOCIATION, "A"),
        ("A ..> B", DEPENDENCY, "A"),
        ("A ..|> B", REALIZATION, "A"),
        ("A .. B", ASSOCIATION, "A"),
        ("A --|> B", GENERALIZATION, "A"),
        ("A --* B", COMPOSITION, "B"),
        ("A --o B", AGGREGATION, "B"),
        ("A <-- B", DIRECTED, "B"),
        ("A <.. B", DEPENDENCY, "B"),
        ("A <|.. B", REALIZATION, "B"),
    ];
    for (text, wanted, begins) in kinds {
        let o = diagram(text);
        let connector = o.connectors()[0];
        assert_eq!(master(&o, connector), wanted, "{text}");
        let (begin, end) = ends(&o, connector);
        let other = if begins == "A" { "B" } else { "A" };
        assert_eq!((begin, end), (o.node(begins), o.node(other)), "{text}");
        let pattern = o.text_cell(connector, "LinePattern");
        if text == "A .. B" {
            assert_eq!(pattern, "2", "{text}");
        } else if wanted == ASSOCIATION {
            assert_eq!(pattern, "1", "{text}");
        }
    }
}

#[test]
fn v9_two_marks_are_one_master_and_one_cell() {
    let o = diagram("A <|--|> B");
    let connector = o.connectors()[0];
    assert_eq!((master(&o, connector), ends(&o, connector)), (GENERALIZATION, (o.node("B"), o.node("A"))));
    assert_eq!(o.text_cell(connector, "BeginArrow"), "14");
    let o = diagram("A o--> B");
    let connector = o.connectors()[0];
    assert_eq!((master(&o, connector), ends(&o, connector)), (AGGREGATION, (o.node("A"), o.node("B"))));
    assert_eq!(o.text_cell(connector, "EndArrow"), "12");
    let o = diagram("A *--* B");
    let connector = o.connectors()[0];
    assert_eq!(master(&o, connector), COMPOSITION);
    assert_eq!([o.text_cell(connector, "BeginArrow"), o.text_cell(connector, "EndArrow")], ["254", "254"]);
    let o = diagram("Foo--Bar");
    assert_eq!((connector_masters(&o), ends(&o, o.connectors()[0])), (vec![ASSOCIATION], (o.node("Foo"), o.node("Bar"))));
}

/// The multiplicity `words` stands at the end of the line that is at `class`, beside the line, and its pin follows the line.
fn beside_end(o: &Opened, words: &str, class: &str) {
    let count = counts(o).into_iter().find(|id| text(o, *id) == words).unwrap();
    let connector = o.connectors()[0];
    let (begin, _) = ends(o, connector);
    let at_begin = begin == o.node(class);
    let far = |x: &str, y: &str| (o.num(count, "PinX") - o.num(connector, x)).hypot(o.num(count, "PinY") - o.num(connector, y));
    let (own, other) = (far("BeginX", "BeginY"), far("EndX", "EndY"));
    let (own, other) = if at_begin { (own, other) } else { (other, own) };
    assert!(own < other, "{words} is {own} from the {class} end and {other} from the other");
    let formula = o.shape(count).sheet.cell("PinX").unwrap().formula.text().unwrap().to_owned();
    assert!(formula.starts_with(&format!("PNTX(PAR(POINTALONGPATH(Sheet.{connector}!Geometry1.Path,")), "{formula}");
}

/// The multiplicities stand beside their ends, before and after a class is moved.
#[test]
fn v10_the_multiplicities_stand_at_the_ends_and_follow_the_line() {
    let mut o = diagram("Customer \"1\" --> \"0..*\" Ticket : buys");
    let connector = o.connectors()[0];
    assert_eq!(text(&o, connector), "buys");
    assert_eq!(texts(&o, &counts(&o)), ["1", "0..*"]);
    beside_end(&o, "1", "Customer");
    beside_end(&o, "0..*", "Ticket");
    for count in counts(&o) {
        let [left, bottom, right, top] = box_of(&o, count);
        for class in classes(&o) {
            let [l, b, r, t] = box_of(&o, class);
            assert!(right <= l + 1.0e-6 || left >= r - 1.0e-6 || top <= b + 1.0e-6 || bottom >= t - 1.0e-6, "{count} touches {class}");
        }
    }
    let before: Vec<f64> = counts(&o).into_iter().map(|id| o.num(id, "PinX")).collect();
    let ticket = o.node("Ticket");
    run(&mut o.s, "shape.move", json!({"ids": [ticket], "dx": 2.0, "dy": 0.0}));
    beside_end(&o, "1", "Customer");
    beside_end(&o, "0..*", "Ticket");
    let after: Vec<f64> = counts(&o).into_iter().map(|id| o.num(id, "PinX")).collect();
    assert!(before != after, "the texts did not follow the line: {before:?}");
}

#[test]
fn v11_a_general_class_is_above_and_the_direction_orders_the_rest() {
    let o = diagram("Animal <|-- Duck\nAnimal <|-- Fish");
    let [animal, duck, fish] = ["Animal", "Duck", "Fish"].map(|name| box_of(&o, o.node(name)));
    assert!(animal[1] > duck[3] && animal[1] > fish[3] && duck[0] < fish[0], "{animal:?} {duck:?} {fish:?}");
    assert_near("level", duck[3], fish[3]);
    for text in ["Duck --|> Animal", "direction BT\nDuck --|> Animal", "direction BT\nAnimal <|-- Duck"] {
        let o = diagram(text);
        assert!(box_of(&o, o.node("Animal"))[1] > box_of(&o, o.node("Duck"))[3], "{text}");
    }
    for (direction, check) in [("TB", [1, 3]), ("BT", [3, 1]), ("LR", [2, 0]), ("RL", [0, 2])] {
        let o = diagram(&format!("direction {direction}\nA --> B"));
        let (a, b) = (box_of(&o, o.node("A")), box_of(&o, o.node("B")));
        // The first edge of `A` clears the second of `B`: A above, below, left and right of B.
        let clear = match check {
            [1, 3] => a[1] >= b[3],
            [3, 1] => a[3] <= b[1],
            [2, 0] => a[2] <= b[0],
            _ => a[0] >= b[2],
        };
        assert!(clear, "{direction}: {a:?} {b:?}");
    }
}

#[test]
fn v16_each_lollipop_is_an_interface_of_its_own_and_is_counted() {
    let o = diagram("Class01 --() bar\nClass02 --() bar");
    assert_eq!(classes(&o).len(), 4);
    assert_eq!(of(&o, &[INTERFACE]).len(), 2);
    assert_eq!(texts(&o, &of(&o, &[INTERFACE])), ["bar", "bar"]);
    assert_eq!(connector_masters(&o), [ASSOCIATION, ASSOCIATION]);
    assert_eq!(o.count("mermaid_lollipop_approximated"), 2);
    assert_eq!(o.cases("mermaid_lollipop_approximated"), ["bar"]);
}

/// What is not drawn yet is counted.
#[test]
fn namespaces_notes_and_styles_are_counted() {
    let o = diagram("namespace Shapes {\nclass Triangle\nclass Square\n}\nclass Main\nMain --> Square");
    assert_eq!((classes(&o).len(), o.connectors().len()), (3, 1));
    assert_eq!((o.count("mermaid_namespaces_unframed"), o.cases("mermaid_namespaces_unframed")), (1, vec!["Shapes".to_owned()]));
    let o = diagram("note \"General\"\nnote for A \"of A\"\nclass A");
    assert_eq!(o.count("mermaid_note_ignored"), 2);
    let o = diagram("class A:::hot\nclassDef hot fill:#f96,stroke:#333\nstyle A color:red");
    assert_eq!(o.count("mermaid_style_unsupported"), 3);
    assert_eq!(o.cases("mermaid_style_unsupported"), ["fill", "stroke", "color"]);
}

#[test]
fn v17_actions_are_counted_and_nothing_is_opened() {
    let o = diagram("class A\nlink A \"https://example.com\" \"tip\"\nclick A call run()");
    assert_eq!(o.count("mermaid_click_ignored"), 2);
    assert!(!format!("{:?}", o.doc()).contains("example.com"));
}

/// A refused text, in the words of the type.
#[test]
fn v18_a_text_outside_the_syntax_is_refused_on_its_line() {
    let dir = Dir::new();
    for (text, line) in [("classDiagram\nclass A{\n+x", "line 2"), ("classDiagram\nA -- ", "line 2"), ("classDiagram\nA => B", "line 2")] {
        let file = dir.write("t.mmd", text.as_bytes());
        let said = Session::isolated().execute("file.open", &json!({"path": file})).unwrap_err().to_string();
        assert!(said.contains("t.mmd is a Mermaid class diagram DiaCraft cannot read: ") && said.contains(line), "{said}");
    }
    let o = diagram("class A %% a comment");
    assert_eq!(classes(&o).len(), 1);
}

fn refusal(text: &str) -> String {
    let dir = Dir::new();
    let file = dir.write("t.mmd", text.as_bytes());
    Session::isolated().execute("file.open", &json!({"path": file})).unwrap_err().to_string()
}

/// Each limit refuses in words that name it, and what stays under it opens.
#[test]
fn v20_hostile_texts_are_refused_at_their_limits_or_cut() {
    let members = |count: usize| format!("classDiagram\nclass A{{\n{}}}", "+m\n".repeat(count));
    let said = refusal(&members(501));
    assert!(said.contains("more than 500 members"), "{said}");
    let mut o = open(&members(500));
    let a = o.node("A");
    assert_eq!(items(&info(&mut o.s, a)).len(), 500);
    let many: String = (0..1001).map(|n| format!("class C{n}\n")).collect();
    let said = refusal(&format!("classDiagram\n{many}"));
    assert!(said.contains("more than 1000 classes"), "{said}");
    let deep = format!("classDiagram\n{}class X\n{}", "namespace n {\n".repeat(33), "}\n".repeat(33));
    let said = refusal(&deep);
    assert!(said.contains("nested deeper than 32 levels"), "{said}");
    let mut o = diagram(&format!("class A{{\n{}\n}}", "~".repeat(20_000)));
    let a = o.node("A");
    let held = items(&info(&mut o.s, a));
    assert_eq!(text(&o, held[0]).chars().count(), 8_192);
}

/// A diagram of a thousand classes, ten thousand members and a thousand relations opens.
#[test]
fn v20_a_thousand_classes_with_their_members_and_relations_open() {
    let classes_text: String = (0..1000).map(|n| format!("class C{n}{{\n{}}}\n", "+m\n".repeat(10))).collect();
    let relations: String = (0..1000).map(|n| format!("C{} --> C{}\n", 2 * (n % 500), 2 * (n % 500) + 1)).collect();
    let o = diagram(&format!("{classes_text}{relations}"));
    assert_eq!((classes(&o).len(), o.connectors().len()), (1000, 1000));
}

fn kept(o: &mut Opened) -> Vec<Kept> {
    let order = ids(o);
    let classes = classes(o);
    let place = |shape: u32| order.iter().position(|other| *other == shape).unwrap();
    let mut found = Vec::new();
    for &id in &order {
        let cells =
            if o.shape(id).sheet.cell("BeginX").is_some() { ["BeginX", "BeginY", "EndX", "EndY"] } else { ["PinX", "PinY", "Width", "Height"] };
        let numbers = cells.map(|cell| (o.num(id, cell) * 1000.0).round() / 1000.0).to_vec();
        let mut glue: Vec<(String, usize, u32)> =
            o.glue().into_iter().filter(|(from, ..)| *from == id).map(|(_, cell, shape, part)| (cell, place(shape), part)).collect();
        glue.sort();
        let items = if classes.contains(&id) {
            let held = info(&mut o.s, id);
            assert_eq!(held["laid"], true, "{held}");
            items(&held).into_iter().map(place).collect()
        } else {
            Vec::new()
        };
        found.push(Kept { numbers, words: words_of(o.doc(), 1, id), glue, items });
    }
    found
}

/// A drawing saved and opened again has the same classes with their items in order, the same texts, glue and places.
#[test]
fn v21_a_saved_drawing_keeps_its_classes_items_texts_glue_and_places() {
    let source = "class Duck{\n+String beakColor\n+swim()\n}\nDuck \"1\" --> \"0..*\" Egg : lays";
    let before = kept(&mut diagram(source));
    for extension in ["vsdx", "odg", "diacraft"] {
        let mut o = diagram(source);
        let dir = Dir::new();
        let path = dir.path(&format!("saved.{extension}"));
        run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
        run(&mut o.s, "file.open", json!({"path": path}));
        assert_eq!(kept(&mut o), before, "{extension}");
    }
}

#[test]
fn v22_labels_of_two_lines_relations_beside_each_other_and_a_loop() {
    let o = diagram("A --> B : one<br>two #9829;\nA --> B\nA --> A");
    let connectors = o.connectors();
    assert_eq!(connectors.len(), 3);
    assert_eq!(text(&o, connectors[0]), "one\ntwo \u{2665}");
    let line = |id: u32| {
        let shape = o.shape(id);
        format!("{:?}", shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry"))
    };
    assert_ne!(line(connectors[0]), line(connectors[1]), "the two lie beside each other");
    let (begin, end) = ends(&o, connectors[2]);
    assert_eq!((begin, end), (o.node("A"), o.node("A")));
}

#[test]
fn v23_a_member_that_says_direction_is_a_member() {
    let mut o = diagram("A : direction TB\ndirection LR\nA --> B");
    let a = o.node("A");
    assert_eq!(members(&mut o, a), ["direction TB"]);
    assert!(box_of(&o, o.node("B"))[0] >= box_of(&o, a)[2]);
}

#[test]
fn v24_accessible_texts_are_the_alt_text_and_configuration_is_counted() {
    let o = open("---\nconfig:\n  theme: dark\n---\nclassDiagram\naccTitle: T\naccDescr {\none\ntwo\n}\nclass A");
    let resolver = Resolver::new(o.doc());
    let alt = alt_text::read(&resolver, &SheetRef::Page(1));
    assert_eq!((alt.title.text, alt.description.text), ("T", "one\ntwo"));
    assert_eq!(o.count("mermaid_config_ignored"), 1);
}

#[test]
fn v25_the_order_the_space_between_ranks_and_the_page() {
    let o = diagram("A \"1\" --> \"2\" B");
    let all = ids(&o);
    assert_eq!(all.iter().map(|id| master(&o, *id)).collect::<Vec<_>>(), [CLASS, CLASS, DIRECTED, "", ""]);
    let (a, b) = (box_of(&o, o.node("A")), box_of(&o, o.node("B")));
    assert!(a[1] - b[3] >= 1.0 - 1.0e-6, "{a:?} {b:?}");
    let boxes: Vec<[f64; 4]> = classes(&o).into_iter().chain(counts(&o)).map(|id| box_of(&o, id)).collect();
    assert_white_space("A to B", &boxes, [o.page("PageWidth"), o.page("PageHeight")]);
    let o = diagram("A --> B");
    let (a, b) = (box_of(&o, o.node("A")), box_of(&o, o.node("B")));
    assert!(a[1] - b[3] >= SPACE - 1.0e-6, "{a:?} {b:?}");
}

/// A header in other letters is a mistake of the header.
#[test]
fn v19_a_header_in_other_letters_is_refused() {
    let said = refusal("classdiagram\nclass A");
    assert!(said.contains("Mermaid"), "{said}");
}
