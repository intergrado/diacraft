//! A drawing's data from text and back.

use diacraft_bpsim::{Reading, Simulation, read};
use diacraft_container::xml::{parse, write_element};
use diacraft_doc::{RawElement, RawNode};
use diacraft_sheetxml::passthrough::{raw_element, to_tree};

/// The declaration of BPSim's prefix.
pub const BPSIM: &str = r#"xmlns:bpsim="http://www.bpsim.org/schemas/2.0""#;

/// `text` without its line ends and the indents after them.
pub fn flat(text: &str) -> String {
    text.lines().map(str::trim_start).collect()
}

/// The element that `text` is.
pub fn element(text: &str) -> RawElement {
    raw_element(&parse(text.as_bytes()).unwrap_or_else(|error| panic!("{error:?}: {text}")))
}

/// The `Data` element of a drawing whose `simulation` element holds `inside`.
pub fn data(inside: &str) -> RawElement {
    let inside = flat(inside);
    element(&format!(r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:simulation>{inside}</dc:simulation></dc:Data>"#))
}

/// The simulation of a drawing whose `simulation` element holds `inside`.
pub fn simulation(inside: &str) -> Simulation {
    match read(&data(inside)) {
        Reading::Data(simulation) => simulation,
        other => panic!("{other:?}: {inside}"),
    }
}

/// The simulation of a drawing with these scenarios.
pub fn of_scenarios(scenarios: &str) -> Simulation {
    simulation(&format!("<bpsim:BPSimData {BPSIM}>{scenarios}</bpsim:BPSimData>"))
}

/// The simulation of a drawing with the scenario `S1`, which holds `entries` and counts in `unit`.
pub fn of_entries(unit: &str, entries: &str) -> Simulation {
    of_scenarios(&format!(r#"<bpsim:Scenario id="S1"><bpsim:ScenarioParameters baseTimeUnit="{unit}"/>{entries}</bpsim:Scenario>"#))
}

/// The text of `nodes`.
pub fn written(nodes: &[RawNode]) -> String {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            RawNode::Element(el) => write_element(&mut out, &to_tree(el)).unwrap(),
            RawNode::Text(text) => out.extend_from_slice(text.as_bytes()),
            RawNode::Comment(text) => out.extend_from_slice(format!("<!--{text}-->").as_bytes()),
            RawNode::Pi { target, data } => out.extend_from_slice(format!("<?{target} {data}?>").as_bytes()),
        }
    }
    String::from_utf8(out).unwrap()
}

/// What the `simulation` element of the drawing holds, as text.
pub fn text(simulation: &Simulation) -> String {
    written(&simulation.clone().into_nodes())
}

/// An entry of `element` with `inside` as the parameter `parameter` of `group`.
pub fn entry(element: &str, group: &str, parameter: &str, inside: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:{group}><bpsim:{parameter}>{inside}</bpsim:{parameter}></bpsim:{group}></bpsim:ElementParameters>"#
    )
}

/// The simulation as a drawing that is saved and opened again has it.
pub fn reopened(simulation: &Simulation) -> Simulation {
    self::simulation(&text(simulation))
}
