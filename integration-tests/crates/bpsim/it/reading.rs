//! What is read as a drawing's simulation, whatever prefixes a file gives it.

use diacraft_bpsim::{Name, Reading, Simulation, Value, read};
use proptest::prelude::*;

use crate::support::{BPSIM, data, element, flat, simulation, text};

/// An entry with 5 arrivals for `p0.s1`, its elements with `prefix`.
fn scenario(prefix: &str) -> String {
    let p = prefix;
    format!(
        r#"<{p}Scenario id="S1"><{p}ElementParameters elementRef="p0.s1"><{p}ControlParameters><{p}TriggerCount><{p}NumericParameter value="5"/></{p}TriggerCount></{p}ControlParameters></{p}ElementParameters></{p}Scenario>"#
    )
}

fn arrivals(simulation: &Simulation) -> Option<Value> {
    simulation.value("S1", "p0.s1", Name::Arrivals).map(|found| found.value)
}

#[test]
fn the_prefix_of_the_data_does_not_matter() {
    let uri = "http://www.bpsim.org/schemas/2.0";
    let forms = [
        format!(r#"<bpsim:BPSimData {BPSIM}>{}</bpsim:BPSimData>"#, scenario("bpsim:")),
        format!(r#"<b:BPSimData xmlns:b="{uri}">{}</b:BPSimData>"#, scenario("b:")),
        format!(r#"<BPSimData xmlns="{uri}">{}</BPSimData>"#, scenario("")),
        format!(r#"<b:BPSimData xmlns:b="{uri}" xmlns="{uri}">{}</b:BPSimData>"#, scenario("")),
    ];
    for form in forms {
        let read = simulation(&form);
        assert_eq!(arrivals(&read), Some(Value::Arrivals(5)), "{form}");
        assert_eq!(text(&read), form);
    }
}

#[test]
fn a_prefix_may_be_declared_on_the_data_element_of_the_drawing() {
    let inside = scenario("b:");
    let outer = format!(
        r#"<Data xmlns="urn:app.diacraft:extension" xmlns:b="http://www.bpsim.org/schemas/2.0" version="1"><snap/><simulation><b:BPSimData>{inside}</b:BPSimData></simulation></Data>"#
    );
    let Reading::Data(mut read) = read(&element(&outer)) else { panic!("{outer}") };
    assert_eq!(arrivals(&read), Some(Value::Arrivals(5)));
    // DiaCraft's own element has the prefix of the drawing's data, here none.
    let level = diacraft_bpsim::Changes { level: Some(diacraft_sim::Level::Time), ..Default::default() };
    read.set_settings("S1", &level).unwrap();
    assert!(text(&read).contains(r#"<b:VendorExtension name="app.diacraft"><scenario level="2"/></b:VendorExtension>"#));
}

#[test]
fn an_own_element_declares_its_prefix_where_the_drawings_stands_for_something_else() {
    let mut read = simulation(&format!(r#"<BPSimData xmlns="http://www.bpsim.org/schemas/2.0" xmlns:dc="urn:other">{}</BPSimData>"#, scenario("")));
    let level = diacraft_bpsim::Changes { level: Some(diacraft_sim::Level::Time), ..Default::default() };
    read.set_settings("S1", &level).unwrap();
    assert!(text(&read).contains(r#"<dc:scenario xmlns:dc="urn:app.diacraft:extension" level="2"/>"#));
    assert_eq!(simulation(&text(&read)), read);
}

#[test]
fn a_drawing_without_the_element_has_no_simulation() {
    let none = [
        r#"<dc:Data xmlns:dc="urn:app.diacraft:extension"/>"#.to_owned(),
        r#"<dc:Data xmlns:dc="urn:app.diacraft:extension"><dc:snap/></dc:Data>"#.to_owned(),
        r#"<dc:Data xmlns:dc="urn:app.diacraft:extension"><dc:simulation/></dc:Data>"#.to_owned(),
        format!(r#"<dc:Data xmlns:dc="urn:app.diacraft:extension"><simulation xmlns="urn:other"><bpsim:BPSimData {BPSIM}/></simulation></dc:Data>"#),
    ];
    for text in none {
        assert_eq!(read(&element(&text)), Reading::Nothing, "{text}");
    }
}

#[test]
fn data_of_an_unknown_namespace_is_kept_and_a_new_scenario_stands_beside_it() {
    let strange = r#"<!--kept--><x:BPSimData xmlns:x="http://www.bpsim.org/schemas/1.0"><x:Scenario id="S1"/></x:BPSimData>"#;
    let mut read = simulation(strange);
    assert_eq!(read.scenarios(), []);
    assert_eq!(text(&read), strange);
    read.add_scenario(None, None).unwrap();
    let written = text(&read);
    let (before, after) = written.split_at(strange.len());
    assert_eq!(before, strange);
    assert!(after.starts_with(&format!(r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1" name="Scenario 1""#)), "{after}");
    read.delete_scenario("S1").unwrap();
    assert_eq!(text(&read), strange);
}

#[test]
fn of_two_data_elements_the_first_is_read_and_stays_the_first() {
    let second = format!(r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="other"/></bpsim:BPSimData>"#);
    let first = format!(r#"<b:BPSimData xmlns:b="http://www.bpsim.org/schemas/2.0">{}</b:BPSimData>"#, scenario("b:"));
    let mut read = simulation(&format!("{first}{second}"));
    assert_eq!(read.scenarios().iter().map(|head| head.id.as_str()).collect::<Vec<_>>(), ["S1"]);
    read.delete_scenario("S1").unwrap();
    assert_eq!(simulation(&text(&read)).scenarios(), [], "the second does not take its place: {}", text(&read));
}

#[test]
fn another_programs_element_keeps_its_name_and_its_declarations() {
    let vendor = r#"<bpsim:VendorExtension name="acme"><colour xmlns="urn:example:acme" rgb="112233"><inner a:b="c" xmlns:a="urn:a"/><?go on?></colour></bpsim:VendorExtension>"#;
    let inside = format!(r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1">{vendor}</bpsim:Scenario></bpsim:BPSimData>"#);
    let mut read = simulation(&inside);
    read.set("S1", "p0.s1", &Value::Arrivals(5)).unwrap();
    assert!(text(&read).contains(vendor), "{}", text(&read));
    assert!(read.clear("S1", "p0.s1", Name::Arrivals).unwrap());
    assert_eq!(text(&read), inside);
}

#[test]
fn an_edit_keeps_comments_blanks_and_what_no_one_knows() {
    let kept = r#"<!--a--> <bpsim:Scenario id="S1" zoom="2"> <!--b--><bpsim:ElementParameters elementRef="p0.s1" x="1"><!--c--><bpsim:ControlParameters><bpsim:TriggerCount y="2"><!--d--><bpsim:NumericParameter value="5"/></bpsim:TriggerCount></bpsim:ControlParameters></bpsim:ElementParameters> <!--e--><bpsim:Strange/></bpsim:Scenario><?f g?>"#;
    let inside = format!(r#"<bpsim:BPSimData {BPSIM}>{kept}</bpsim:BPSimData>"#);
    let mut read = simulation(&inside);
    read.set("S1", "p0.s1", &Value::Arrivals(6)).unwrap();
    assert_eq!(text(&read), inside.replace(r#"value="5""#, r#"value="6""#));
    read.set("S1", "p0.s3", &Value::Arrivals(1)).unwrap();
    let written = text(&read);
    let place = written.find(r#"elementRef="p0.s3""#).unwrap();
    assert!(place > written.find(r#"elementRef="p0.s1""#).unwrap() && place < written.find("<!--e-->").unwrap(), "{written}");
    read.clear("S1", "p0.s3", Name::Arrivals).unwrap();
    read.set("S1", "p0.s1", &Value::Arrivals(5)).unwrap();
    assert_eq!(text(&read), inside);
}

#[test]
fn groups_and_parameters_stand_in_the_order_of_the_schema() {
    let mut read = simulation(&format!(r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1"/></bpsim:BPSimData>"#));
    for value in [Value::UnitCost(1.0), Value::Cost(1.0), Value::Quantity(1), Value::Arrivals(1), Value::Probability(1.0)] {
        read.set("S1", "e", &value).unwrap();
    }
    let one = |parameter: &str| format!(r#"<bpsim:{parameter}><bpsim:NumericParameter value="1"/></bpsim:{parameter}>"#);
    let expected = [
        "<bpsim:ControlParameters>",
        &one("Probability"),
        &one("TriggerCount"),
        "</bpsim:ControlParameters><bpsim:ResourceParameters>",
        &one("Quantity"),
        "</bpsim:ResourceParameters><bpsim:CostParameters>",
        &one("FixedCost"),
        &one("UnitCost"),
        "</bpsim:CostParameters>",
    ]
    .concat();
    assert!(text(&read).contains(&expected), "{}", text(&read));
}

proptest! {
    #[test]
    fn what_is_read_comes_back_node_for_node(words in proptest::collection::vec(0_usize..12, 0..60)) {
        let inside = nested(&words);
        let whole = data(&inside);
        if let Reading::Data(read) = read(&whole) {
            prop_assert_eq!(text(&read), flat(&inside));
        }
    }
}

/// Markup that `words` stand for: each opens an element, closes one or puts something into it. An element with nothing in it is one tag, as the writer has it.
fn nested(words: &[usize]) -> String {
    let names = ["bpsim:Scenario", "bpsim:ElementParameters", "bpsim:TimeParameters", "bpsim:ProcessingTime", "bpsim:Calendar", "x"];
    let mut open = vec!["bpsim:BPSimData"];
    let mut text = format!("<bpsim:BPSimData {BPSIM}>");
    for word in words {
        match (names.get(*word), word) {
            (Some(name), _) => {
                text += &format!(r#"<{name} id="i{word}" elementRef="p0.s{}">"#, open.len());
                open.push(name);
            }
            (None, 6 | 7) if open.len() > 1 => close(&mut text, open.pop().unwrap()),
            (None, 8) => text += "<!--c-->",
            (None, 9) => text += r#"<bpsim:NumericParameter value="4"/>"#,
            (None, 10) => text += "t",
            _ => text += "<bpsim:ResultRequest>mean</bpsim:ResultRequest>",
        }
    }
    while let Some(name) = open.pop() {
        close(&mut text, name);
    }
    text
}

/// Closes the element `name` that `text` ends in: its start tag becomes the whole of it when nothing came after that.
fn close(text: &mut String, name: &str) {
    let has_nothing = text.rfind('<').is_some_and(|start| text[start..].starts_with(&format!("<{name} ")) && text.ends_with("\">"));
    if has_nothing {
        text.pop();
        text.push_str("/>");
    } else {
        *text += &format!("</{name}>");
    }
}
