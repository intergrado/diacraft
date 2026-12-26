//! The data of a file made into the simulation of a drawing.

use diacraft_bpsim::{Dropped, Incoming, Name, Unreadable, Value, join};

use super::support::{BPSIM, element, flat, reopened, text};

/// The declaration of the prefix that the data of version 1.0 has here.
const OLD: &str = r#"xmlns:b="http://www.bpsim.org/schemas/1.0""#;

/// What each of `data` together become in a drawing.
fn joined(data: &[&str]) -> Incoming {
    join("dc", data.iter().map(|text| element(&flat(text))).collect())
}

/// What `data` become when all of it is taken and nothing in it is dropped, as text.
fn whole(data: &[&str]) -> String {
    let joined = joined(data);
    assert!(joined.dropped.is_empty() && joined.refused.is_empty(), "{joined:?}");
    assert_eq!(reopened(&joined.simulation), joined.simulation, "the drawing that is saved opens with it");
    text(&joined.simulation)
}

fn dropped(element: &str, attribute: &'static str, count: u64) -> Dropped {
    Dropped { element: element.to_owned(), attribute, count }
}

/// The ids of its scenarios.
fn ids(incoming: &Incoming) -> Vec<&str> {
    incoming.simulation.scenarios().iter().map(|head| &*head.id).collect()
}

#[test]
fn one_data_with_the_prefix_stays_as_it_is() {
    let data = format!(
        r#"<bpsim:BPSimData {BPSIM} xmlns:acme="urn:example:acme" acme:tool="5">
             <!--first-->
             <bpsim:Scenario id="S1" modified="2026-01-05T08:00:00Z" acme:owner="Ann">
               <bpsim:ElementParameters elementRef="t2"><bpsim:TimeParameters><bpsim:ProcessingTime>
                 <bpsim:ResultRequest>mean</bpsim:ResultRequest>
                 <bpsim:FloatingParameter value="0.5"/>
                 <bpsim:FloatingParameter value="0.75" validFor="night"/>
               </bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>
               <bpsim:Calendar id="night" name="Night">text</bpsim:Calendar>
               <bpsim:VendorExtension name="acme"><acme:colour rgb="112233"/></bpsim:VendorExtension>
             </bpsim:Scenario>
           </bpsim:BPSimData>"#
    );
    assert_eq!(whole(&[&data]), flat(&data));
}

#[test]
fn no_data_is_no_simulation() {
    let joined = joined(&[]);
    assert!(joined.simulation.clone().into_nodes().is_empty() && joined.dropped.is_empty() && joined.refused.is_empty());
}

#[test]
fn every_prefix_becomes_the_one_that_is_written() {
    let bound = r#"xmlns:s="http://www.bpsim.org/schemas/2.0""#;
    let expected = format!(
        r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1"><bpsim:ElementParameters elementRef="t"><bpsim:ResourceParameters><bpsim:Selection>
             <bpsim:ExpressionParameter value="bpsim:getResource('clerk',2)"/>
           </bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters></bpsim:Scenario></bpsim:BPSimData>"#
    );
    let default = r#"<BPSimData xmlns="http://www.bpsim.org/schemas/2.0"><Scenario id="S1"><ElementParameters elementRef="t"><ResourceParameters><Selection>
             <ExpressionParameter value="getResource('clerk',2)"/>
           </Selection></ResourceParameters></ElementParameters></Scenario></BPSimData>"#;
    let named = format!(
        r#"<s:BPSimData {bound}><s:Scenario id="S1"><s:ElementParameters elementRef="t"><s:ResourceParameters><s:Selection>
             <s:ExpressionParameter value="s:getResource('clerk',2)"/>
           </s:Selection></s:ResourceParameters></s:ElementParameters></s:Scenario></s:BPSimData>"#
    );
    assert_eq!(whole(&[&named]), flat(&expected));
    // A function without a prefix is read as it stands, so it stays so.
    assert_eq!(whole(&[default]), flat(&expected).replace("bpsim:getResource", "getResource"));
}

#[test]
fn an_expression_that_is_no_selection_keeps_its_text_and_the_prefix_in_it() {
    let bound = r#"xmlns:s="http://www.bpsim.org/schemas/2.0""#;
    let data = format!(
        r#"<s:BPSimData {bound}><s:Scenario id="S1"><s:ElementParameters elementRef="f"><s:ControlParameters><s:Condition>
             <s:ExpressionParameter value="s:getProperty('n') = 5"/>
           </s:Condition></s:ControlParameters></s:ElementParameters></s:Scenario></s:BPSimData>"#
    );
    let written = whole(&[&data]);
    assert!(written.contains(r#"<bpsim:ExpressionParameter value="s:getProperty('n') = 5"/>"#), "{written}");
    assert!(written.contains(bound) && written.contains(BPSIM), "{written}");
}

#[test]
fn data_in_which_the_prefix_means_something_else_keeps_its_own() {
    let data = r#"<BPSimData xmlns="http://www.bpsim.org/schemas/2.0" xmlns:bpsim="urn:example:other">
             <Scenario id="S1" bpsim:mark="x"><ElementParameters elementRef="t"><CostParameters><FixedCost><NumericParameter value="3"/></FixedCost></CostParameters>
             </ElementParameters></Scenario></BPSimData>"#;
    let joined = joined(&[data]);
    assert_eq!(joined.simulation.value("S1", "t", Name::Cost).map(|found| found.value), Some(Value::Cost(3.0)));
    assert_eq!(reopened(&joined.simulation), joined.simulation);
    let written = text(&joined.simulation);
    assert!(written.starts_with(&format!("<bpsim:BPSimData {BPSIM}>")) && written.contains(r#"bpsim:mark="x""#), "{written}");
    assert!(written.contains(r#"xmlns:bpsim="urn:example:other""#), "{written}");
}

#[test]
fn version_one_becomes_version_two_and_what_that_has_no_place_for_is_told() {
    let data = format!(
        r#"<b:BPSimData {OLD}><b:Scenario id="S1"><b:ScenarioParameters baseCurrencyUnit="USD" baseTimeUnit="min"/>
             <b:ElementParameters elementRef="t2">
               <b:TimeParameters><b:ProcessingTime kpi="true"><b:NumericParameter value="5"/></b:ProcessingTime>
                 <b:WaitTime kpi="true" sla="false"><b:NumericParameter value="1"/></b:WaitTime></b:TimeParameters>
               <b:CostParameters><b:FixedCost><b:FloatingParameter value="3" currencyUnit="EUR"/></b:FixedCost>
                 <b:UnitCost><b:FloatingParameter value="4" currencyUnit="USD"/></b:UnitCost></b:CostParameters>
             </b:ElementParameters>
             <b:ElementParameters elementRef="t3"><b:CostParameters><b:FixedCost><b:FloatingParameter value="3" currencyUnit="EUR"/></b:FixedCost></b:CostParameters></b:ElementParameters>
           </b:Scenario></b:BPSimData>"#
    );
    let joined = joined(&[&data]);
    assert_eq!(
        joined.dropped,
        [dropped("t2", "kpi", 2), dropped("t2", "sla", 1), dropped("t2", "currencyUnit", 1), dropped("t3", "currencyUnit", 1)]
    );
    assert!(joined.refused.is_empty());
    let expected = format!(
        r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1"><bpsim:ScenarioParameters baseCurrencyUnit="USD" baseTimeUnit="min"/>
             <bpsim:ElementParameters elementRef="t2">
               <bpsim:TimeParameters><bpsim:ProcessingTime><bpsim:NumericParameter value="5"/></bpsim:ProcessingTime>
                 <bpsim:WaitTime><bpsim:NumericParameter value="1"/></bpsim:WaitTime></bpsim:TimeParameters>
               <bpsim:CostParameters><bpsim:UnitCost><bpsim:FloatingParameter value="4"/></bpsim:UnitCost></bpsim:CostParameters>
             </bpsim:ElementParameters>
           </bpsim:Scenario></bpsim:BPSimData>"#
    );
    assert_eq!(text(&joined.simulation), flat(&expected));
}

#[test]
fn a_cost_is_compared_with_the_currency_that_its_scenario_takes_from_another() {
    let data = format!(
        r#"<b:BPSimData {OLD}><b:Scenario id="S1"><b:ScenarioParameters baseCurrencyUnit="EUR"/></b:Scenario>
             <b:Scenario id="S2" inherits="S1"><b:ElementParameters elementRef="t"><b:CostParameters>
               <b:FixedCost><b:FloatingParameter value="3" currencyUnit="EUR"/></b:FixedCost>
               <b:UnitCost><b:FloatingParameter value="4" currencyUnit="USD"/></b:UnitCost>
             </b:CostParameters></b:ElementParameters></b:Scenario></b:BPSimData>"#
    );
    let joined = joined(&[&data]);
    assert_eq!(joined.dropped, [dropped("t", "currencyUnit", 1)]);
    assert_eq!(joined.simulation.value("S2", "t", Name::Cost).map(|found| found.value), Some(Value::Cost(3.0)));
    assert_eq!(joined.simulation.value("S2", "t", Name::UnitCost), None);
}

#[test]
fn the_marks_of_version_one_stay_in_data_of_version_two() {
    let data = format!(
        r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1"><bpsim:ElementParameters elementRef="t"><bpsim:CostParameters><bpsim:FixedCost kpi="true">
             <bpsim:FloatingParameter value="3" currencyUnit="EUR"/>
           </bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters></bpsim:Scenario></bpsim:BPSimData>"#
    );
    assert_eq!(whole(&[&data]), flat(&data));
}

#[test]
fn a_repeated_id_gets_a_new_one_and_what_names_it_in_its_own_data_follows() {
    let first = format!(
        r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1" name="One"/><bpsim:Scenario id="S1_1" inherits="S1"/><bpsim:Scenario id="n1"/></bpsim:BPSimData>"#
    );
    let second = format!(
        r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1" name="Two"><bpsim:ElementParameters elementRef="t"><bpsim:TimeParameters><bpsim:WaitTime>
             <bpsim:NumericParameter value="1" validFor="n1"/>
           </bpsim:WaitTime></bpsim:TimeParameters></bpsim:ElementParameters><bpsim:Calendar id="n1"/></bpsim:Scenario>
           <bpsim:Scenario id="S2" inherits="S1"/><bpsim:Scenario id="R" result="S1" inherits="S2"/></bpsim:BPSimData>"#
    );
    let expected = format!(
        r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1" name="One"/><bpsim:Scenario id="S1_1" inherits="S1"/><bpsim:Scenario id="n1"/>
           <bpsim:Scenario id="S1_2" name="Two"><bpsim:ElementParameters elementRef="t"><bpsim:TimeParameters><bpsim:WaitTime>
             <bpsim:NumericParameter value="1" validFor="n1_1"/>
           </bpsim:WaitTime></bpsim:TimeParameters></bpsim:ElementParameters><bpsim:Calendar id="n1_1"/></bpsim:Scenario>
           <bpsim:Scenario id="S2" inherits="S1_2"/><bpsim:Scenario id="R" result="S1_2" inherits="S2"/></bpsim:BPSimData>"#
    );
    assert_eq!(whole(&[&first, &second]), flat(&expected));
}

#[test]
fn two_scenarios_of_one_data_with_one_id_are_told_apart_and_a_name_means_the_first() {
    let data = format!(
        r#"<bpsim:BPSimData {BPSIM}><bpsim:Scenario id="S1"/><bpsim:Scenario id="S1"/><bpsim:Scenario id="S2" inherits="S1"/></bpsim:BPSimData>"#
    );
    let joined = joined(&[&data, &data]);
    assert_eq!(ids(&joined), ["S1", "S1_1", "S2", "S1_2", "S1_3", "S2_1"]);
    let parents: Vec<Option<&str>> = joined.simulation.scenarios().iter().map(|head| head.inherits.as_deref()).collect();
    assert_eq!(parents, [None, None, Some("S1"), None, None, Some("S1_2")]);
}

#[test]
fn what_the_two_data_call_by_one_prefix_stays_two_things() {
    let one = |uri: &str, id: &str| {
        format!(
            r#"<bpsim:BPSimData {BPSIM} xmlns:t="{uri}" xmlns="{uri}"><bpsim:Scenario id="{id}"><bpsim:VendorExtension name="t"><t:a/><b/></bpsim:VendorExtension></bpsim:Scenario></bpsim:BPSimData>"#
        )
    };
    let expected = format!(
        r#"<bpsim:BPSimData {BPSIM} xmlns:t="urn:one">
             <bpsim:Scenario id="S1" xmlns="urn:one"><bpsim:VendorExtension name="t"><t:a/><b/></bpsim:VendorExtension></bpsim:Scenario>
             <bpsim:Scenario id="S2" xmlns:t="urn:two" xmlns="urn:two"><bpsim:VendorExtension name="t"><t:a/><b/></bpsim:VendorExtension></bpsim:Scenario>
           </bpsim:BPSimData>"#
    );
    assert_eq!(whole(&[&one("urn:one", "S1"), &one("urn:two", "S2")]), flat(&expected));
}

#[test]
fn data_that_would_pass_a_limit_with_the_data_before_it_is_refused_alone() {
    let scenarios = |count: usize, start: &str| {
        let scenarios: String = (0..count).map(|at| format!(r#"<bpsim:Scenario id="{start}{at}"/>"#)).collect();
        format!("<bpsim:BPSimData {BPSIM}>{scenarios}</bpsim:BPSimData>")
    };
    let joined = joined(&[&scenarios(40, "a"), &scenarios(25, "b"), &scenarios(24, "c"), &scenarios(65, "d")]);
    assert_eq!(joined.refused, [Unreadable::Scenarios, Unreadable::Scenarios]);
    let ids = ids(&joined);
    assert_eq!((ids.len(), ids.first().copied(), ids.last().copied()), (64, Some("a0"), Some("c23")));
}

#[test]
fn only_what_is_too_much_makes_nothing() {
    let deep = format!("<bpsim:BPSimData {BPSIM}>{}{}</bpsim:BPSimData>", "<a>".repeat(65), "</a>".repeat(65));
    let joined = joined(&[&deep]);
    assert_eq!(joined.refused, [Unreadable::Depth]);
    assert!(joined.simulation.clone().into_nodes().is_empty());
}
