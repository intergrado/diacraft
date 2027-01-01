//! DiaCraft's own Shape Data in a file: whose it is, and where it may stand.

use diacraft_bpmn::model::Row;
use diacraft_bpmn::notes::class;

use super::{diagram, file, link, node, noted, only, process, read, said, said_of, shape, told};

/// The extension of an element with the elements `inside`.
fn extension(inside: &str) -> String {
    format!("<extensionElements>{inside}</extensionElements>")
}

/// `shapeData` with a row called `name`.
fn data(name: &str) -> String {
    extension(&format!(r#"<y:shapeData><y:row name="{name}" value="v"/></y:shapeData>"#))
}

#[test]
fn a_row_says_what_it_says_and_nothing_else() {
    let drawing = read(&process(&format!(
        r#"<task id="a">{}</task>"#,
        extension(
            r#"<y:shapeData><y:row name="Cost" label="Cost of it" type="number" value="12.5" unit="EUR" format="0.0" prompt="" sort="2" hidden="false" ask="1" calendar="0"
            language="en-US" later="yes"><y:note/></y:row><y:row name="Bare"/></y:shapeData>"#
        )
    )));
    let said = |word: &str| Some(word.into());
    let cost = Row {
        name: "Cost".into(),
        label: said("Cost of it"),
        kind: said("number"),
        value: said("12.5"),
        unit: said("EUR"),
        format: said("0.0"),
        prompt: said(""),
        sort: said("2"),
        is_hidden: Some(false),
        asks: Some(true),
        calendar: said("0"),
        language: said("en-US"),
    };
    assert_eq!(*node(&drawing, "a").label.rows, [cost, Row { name: "Bare".into(), ..Row::default() }]);
    assert_eq!(told(&drawing), [class::LAYOUT_MADE]);
}

/// Every kind of thing that a shape stands for holds rows, and none takes another's.
#[test]
fn every_element_holds_its_own_rows() {
    let drawing = read(&file(&format!(
        r#"<message id="msg">{}</message><dataStore id="st">{}</dataStore>
        <collaboration id="Col"><participant id="P" processRef="p">{}</participant><messageFlow id="m" sourceRef="a" targetRef="Q">{}</messageFlow><participant id="Q"/></collaboration>
        <process id="p"><laneSet>{}<lane id="L">{}<flowNodeRef>a</flowNodeRef></lane></laneSet>
        <task id="a">{}<dataInputAssociation id="d">{}<sourceRef>r</sourceRef></dataInputAssociation></task><startEvent id="e">{}<timerEventDefinition>{}</timerEventDefinition></startEvent>
        <exclusiveGateway id="g">{}</exclusiveGateway><dataObjectReference id="r">{}</dataObjectReference><dataStoreReference id="t" dataStoreRef="st">{}</dataStoreReference>
        <textAnnotation id="n">{}</textAnnotation><association id="h" sourceRef="n" targetRef="a">{}</association><sequenceFlow id="f" sourceRef="e" targetRef="a">{}</sequenceFlow></process>"#,
        data("msg"),
        data("store"),
        data("P"),
        data("m"),
        data("set"),
        data("L"),
        data("a"),
        data("d"),
        data("e"),
        data("timer"),
        data("g"),
        data("r"),
        data("t"),
        data("n"),
        data("h"),
        data("f"),
    )));
    let page = only(&drawing);
    assert_eq!(said_of(&page.pools[0].label), [("P", Some("v"))]);
    assert_eq!(said_of(&page.pools[0].lanes[0].label), [("L", Some("v"))]);
    assert!(page.pools[1].label.rows.is_empty() && page.pools[1].lanes[0].label.rows.is_empty());
    for id in ["a", "e", "g", "r", "t", "n"] {
        assert_eq!(said_of(&node(&drawing, id).label), [(id, Some("v"))]);
    }
    for id in ["m", "d", "h", "f"] {
        assert_eq!(said_of(&link(&drawing, id).label), [(id, Some("v"))]);
    }
    assert!(!told(&drawing).contains(&class::EXTENSION_IGNORED), "{:?}", told(&drawing));
}

/// Another program may write its own elements before DiaCraft's, after them and between them, and split what one held.
#[test]
fn the_rows_are_found_wherever_they_stand_in_an_extension() {
    let of = |name: &str| format!(r#"<y:shapeData><y:row name="{name}"/></y:shapeData>"#);
    let foreign = "<o:x><o:shapeData/></o:x>";
    let rows = |inside: &str| {
        let drawing = read(&process(&format!(r#"<task id="a">{inside}</task>"#)));
        let found = said_of(&node(&drawing, "a").label).iter().map(|(name, _)| (*name).to_owned()).collect::<Vec<_>>();
        // What stands in DiaCraft's own element is left out, and any other is kept.
        let foreign = [class::SETTINGS_KEPT, class::EXTENSION_IGNORED].map(|class| noted(&drawing, class));
        let count: u64 = foreign.iter().map(|(count, _)| count).sum();
        let is_other = foreign.iter().flat_map(|(_, cases)| cases).all(|case| *case == "urn:other");
        assert!(count == u64::from(inside.contains("<o:")) && is_other, "{foreign:?}");
        found
    };
    assert_eq!(rows(&extension(&format!("{foreign}{}", of("A")))), ["A"]);
    assert_eq!(rows(&extension(&format!("{}{foreign}{}", of("A"), of("B")))), ["A", "B"]);
    assert_eq!(rows(&format!("{}<documentation/>{}", extension(&of("A")), extension(&of("B")))), ["A", "B"]);
    // Inside another program's element they are that program's, and so are elements of its own with the same names.
    assert_eq!(rows(&extension(&format!("<o:x>{}</o:x>", of("A")))), [""; 0]);
    assert_eq!(rows(&extension(r#"<o:shapeData><o:row name="A"/><y:row name="B"/></o:shapeData>"#)), [""; 0]);
    assert_eq!(rows(&extension(r#"<y:shapeData><o:row name="A"/><y:line name="B"/></y:shapeData><y:row name="C"/>"#)), [""; 0]);
    // The element itself holds none, for the standard lets it hold nothing foreign.
    assert_eq!(rows(&of("A")), [""; 0]);
}

/// A prefix proves nothing: the namespace says whose an element is.
#[test]
fn the_rows_are_known_by_their_namespace() {
    let own = r#"<extensionElements><shapeData xmlns="urn:app.diacraft:extension"><row name="A"/></shapeData></extensionElements>"#;
    let other = r#"<extensionElements><y:shapeData xmlns:y="urn:mine"><y:row name="A"/></y:shapeData></extensionElements>"#;
    let found = |inside: &str| read(&process(&format!(r#"<task id="a">{inside}</task>"#))).pages[0].nodes[0].label.rows.len();
    assert_eq!((found(own), found(other)), (1, 0));
}

#[test]
fn a_page_has_the_rows_of_the_element_its_plane_names() {
    let page = |name: &str| extension(&format!(r#"<y:pageData><y:row name="{name}" value="1.2"/></y:pageData>"#));
    let body = format!(
        r#"<collaboration id="Col">{}<participant id="P" processRef="p"/></collaboration><process id="p">{}<subProcess id="s">{}<task id="x"/></subProcess><task id="a"/></process>"#,
        page("OfCol"),
        page("OfProcess"),
        extension(r#"<y:pageData><y:row name="OfSub"/></y:pageData><y:shapeData><y:row name="Own"/></y:shapeData>"#),
    );
    let diagrams: String = [("Col", "P"), ("p", "s"), ("s", "x"), ("a", "a"), ("none", "a")]
        .iter()
        .map(|(of, shown)| diagram(of, "", &shape(shown, (0.0, 0.0, 9.0, 9.0))))
        .collect();
    let drawing = read(&file(&format!("{body}{diagrams}")));
    let found: Vec<_> = drawing.pages.iter().map(|page| said(&page.rows)).collect();
    assert_eq!(found, [vec![("OfCol", Some("1.2"))], vec![("OfProcess", Some("1.2"))], vec![("OfSub", None)], vec![], vec![]]);
    assert_eq!(said_of(&node(&drawing, "s").label), [("Own", None)]);
    // The second element with an id is not the one that a plane names.
    let twice = format!(
        r#"<process id="p"><task id="a"/></process><process id="p">{}</process>{}"#,
        page("Second"),
        diagram("p", "", &shape("a", (0.0, 0.0, 9.0, 9.0)))
    );
    assert!(only(&read(&file(&twice))).rows.is_empty());
}

/// What is not known of DiaCraft's own is passed over, for a later version may write more: a row without a name, one that says neither yes nor no, and whatever else the namespace holds.
#[test]
fn what_is_not_known_of_diacrafts_own_is_passed_over_in_silence() {
    let drawing = read(&process(&format!(
        r#"<task id="a" y:later="1">{}</task><task id="b" y:shapeData="x"/>"#,
        extension(
            r#"<y:later><y:row name="A"/></y:later><y:shapeData later="1"><y:row value="B"/><y:row name=""/><y:row name="C" hidden="maybe"/><y:row name="D" ask=""/><y:row name="E" hidden="true"/>
            </y:shapeData>"#
        )
    )));
    assert_eq!(said_of(&node(&drawing, "a").label), [("E", None)]);
    assert_eq!(told(&drawing), [class::LAYOUT_MADE]);
}
