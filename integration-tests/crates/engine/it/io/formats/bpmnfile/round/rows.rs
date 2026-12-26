//! What a drawing says in its rows of Shape Data.

use serde_json::Value;

use super::on_page::list;
use super::thing::Thing;

/// The rows that say again what is compared by another name: what `bpmn.graph` tells of the kind, the documentation and the categories, and what a pool puts on its lanes. **A row that
/// belongs here is compared elsewhere.** What the rule of there and back lets differ is in `exception` alone.
const SAID_ELSEWHERE: [&str; 31] = [
    "BpmnId",
    "BpmnElementType",
    "BpmnDocumentation",
    "BpmnCategories",
    "BpmnText",
    "BpmnCategoryRef",
    "BpmnState",
    "BpmnEventType",
    "BpmnTriggerOrResult",
    "BpmnTriggerOrResult_Start",
    "BpmnTriggerOrResult_Start_NonInterrupting",
    "BpmnTriggerOrResult_Intermediate",
    "BpmnTriggerOrResult_Intermediate_NonInterrupting",
    "BpmnTriggerOrResult_End_Throwing",
    "BpmnTriggerOrResult_End",
    "BpmnLoopType",
    "BpmnIsForCompensation",
    "BpmnBoundaryType",
    "BpmnIsATransaction",
    "BpmnAdHoc",
    "BpmnIsCollapsed",
    "BpmnGatewayType",
    "BpmnConnectingObjectType",
    "BpmnConditionType",
    "BpmnDirection",
    "BpmnPoolId",
    "BpmnPoolName",
    "BpmnPoolDocumentation",
    "BPMNPoolLanes",
    "BPMNLanes",
    "BpmnMultiInstance",
];

/// The rows that name who works on an activity, apart at semicolons.
const WHO: [&str; 4] = ["BpmnResponsible", "BpmnAccountable", "BpmnConsulted", "BpmnInformed"];

/// What a row of a person's own has beside its value.
const BESIDE_THE_VALUE: [&str; 9] = ["label", "type", "unit", "format", "prompt", "sort_key", "invisible", "ask", "calendar"];

/// What the row of the name says in a pool, a lane and an annotation that nobody named: the word of their master, which no file says.
const NAMES_OF_A_DROP: [&str; 3] = ["Title", "Function", "Text"];

/// Tells the rows `fields` of what `thing` is, as `shapedata.list` gives them. `names` is what the thing is called where the file says it: a row of the name that says it too says nothing more.
pub(super) fn tell(thing: &mut Thing, fields: &[Value], names: &[&str]) {
    let is_receiving =
        fields.iter().any(|field| field["row"] == "BpmnTaskType" && ["Receive", "Instantiating Receive"].contains(&value(field).as_str()));
    for field in fields {
        let (row, value) = (field["row"].as_str().unwrap(), value(field));
        match row {
            "BpmnDocumentation" => thing.say("documentation", field["value"].as_str().unwrap_or_default()),
            "BpmnCategories" => thing.say("categories", apart(&value)),
            "BpmnName" if names.contains(&value.as_str()) || NAMES_OF_A_DROP.contains(&value.as_str()) => {}
            // The type of a task that receives says whether it starts a process, whatever its row does.
            "BpmnInstantiate" if is_receiving => {}
            _ if SAID_ELSEWHERE.contains(&row) || value.is_empty() => {}
            _ if WHO.contains(&row) => thing.say(&format!("row {row}"), apart(&value)),
            // The label, the list and the rest of such a row are its master's.
            _ if row.starts_with("Bpmn") => thing.say(&format!("row {row}"), value),
            _ => thing.say(&format!("row {row}"), whole(field, &value)),
        }
    }
}

/// The value of a row: a truth and a number in one spelling.
fn value(field: &Value) -> String {
    let said = plain(&field["value"]);
    match field["type"].as_str().unwrap_or_default() {
        "boolean" if ["1", "TRUE"].contains(&said.to_ascii_uppercase().as_str()) => "true".to_owned(),
        "boolean" => "false".to_owned(),
        "number" | "currency" => said.parse::<f64>().map_or(said, |number| number.to_string()),
        _ => said,
    }
}

/// `value` and everything else that the row says of itself.
fn whole(field: &Value, value: &str) -> String {
    let beside = BESIDE_THE_VALUE.iter().map(|key| (key, plain(&field[key]))).filter(|(_, said)| !["", "false", "0"].contains(&said.as_str()));
    let beside: Vec<String> = beside.map(|(key, said)| format!("{key} {said}")).collect();
    format!("{value} ({})", beside.join(", "))
}

fn plain(said: &Value) -> String {
    match said {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// The words of `said` between its semicolons, each once in any letter case.
fn apart(said: &str) -> String {
    let mut words: Vec<&str> = Vec::new();
    for word in said.split(';').map(str::trim).filter(|word| !word.is_empty()) {
        if !words.iter().any(|met| met.to_lowercase() == word.to_lowercase()) {
            words.push(word);
        }
    }
    words.join("; ")
}

/// The fields that an answer of `shapedata.list` has.
pub(super) fn fields(told: &Value) -> Vec<Value> {
    list(&told["fields"]).to_vec()
}
