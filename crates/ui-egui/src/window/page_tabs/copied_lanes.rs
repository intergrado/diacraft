//! What the Cross-Functional Flowchart tab's Page copies of the page on view into the commands it sends.

use diacraft_engine::stencil::Units;
use serde_json::json;

/// What the tab's Page copies of a structure ("A new lane's margin, and the margin
/// Insert > Page gives", "Insert > Page, the phases" and "A new page after Right to Left"): its orientation and direction, each lane's title and thickness (so the number of lanes), the lanes'
/// length (so, with the thicknesses, the frame's size), its style and the structure's margin, as `swimlane.info` tells them. The new page always gets one phase, whatever the structure on view has.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Copied {
    orientation: String,
    /// The lanes run from right to left.
    right_to_left: bool,
    /// Each lane's title and thickness in paper inches, the first lane first.
    lanes: Vec<(String, f64)>,
    /// How long the lanes are, in paper inches.
    length: f64,
    /// The structure's style, `None` for one that names none.
    style: Option<String>,
    /// The structure's margin, in paper inches: the new frame and lanes take it.
    pub(super) margin: f64,
}

/// What the tab's Page reads of the page on view's `page.setup` (R260, "Insert > Page, the new page's size and the new frame" and "Insert > Page on narrow pages and with portrait paper"):
/// the printer paper's size as the paper is held, which the new page takes, and the widest the copied frame may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct NewPage {
    /// The printer paper's width and height in paper inches, as the paper is held: the new page's size, in the paper's own orientation.
    paper: (f64, f64),
    /// The widest the copied frame may be, in paper inches: the narrower of the page on view's width and the paper's, less twice a new frame's margin.
    frame_cap: f64,
}

/// The structure a `swimlane.info` answer gives the tab's Page to copy: the one holding the first selected part, else the page's first; `None` when the page has no structure.
pub(super) fn structure_to_copy(answer: &serde_json::Value) -> Option<Copied> {
    let structures = answer["structures"].as_array()?;
    let selected_list = answer["selected"].as_array().and_then(|selected| selected.first()).and_then(|s| s["lane_list"].as_u64());
    let chosen = selected_list.and_then(|list| structures.iter().find(|st| st["lane_list"].as_u64() == Some(list))).or_else(|| structures.first())?;
    let lanes = chosen["lanes"]
        .as_array()?
        .iter()
        .map(|lane| (lane["text"].as_str().unwrap_or_default().to_owned(), lane["thickness"].as_f64().unwrap_or(0.0)))
        .collect();
    Some(Copied {
        orientation: chosen["orientation"].as_str()?.to_owned(),
        right_to_left: chosen["direction"].as_str() == Some("right_to_left"),
        lanes,
        length: chosen["length"].as_f64().unwrap_or(0.0),
        style: chosen["style"].as_str().map(str::to_owned),
        margin: chosen["margin"].as_f64().filter(|m| m.is_finite() && *m >= 0.0)?,
    })
}

/// What `page.setup` gives the tab's Page, or `None` when the answer holds no readable paper or page width. The new page takes the printer paper's width and height as the paper is held
/// (`page.setup`'s `paper.width` and `paper.height` are the sheet the way round it is held): portrait paper gives a portrait page. The cap uses `margin`, the copied structure's
/// margin, or a new frame's when the page on view has no structure.
pub(super) fn new_page_on_view(setup: &serde_json::Value, margin: Option<f64>, metric: bool) -> Option<NewPage> {
    let width = setup["width"].as_f64()?;
    let paper_width = setup["paper"]["width"].as_f64()?;
    let paper_height = setup["paper"]["height"].as_f64()?;
    if ![width, paper_width, paper_height].iter().all(|length| length.is_finite() && *length > 0.0) {
        return None;
    }
    let margin = margin.unwrap_or_else(|| new_frame_margin_inches(metric));
    Some(NewPage { paper: (paper_width, paper_height), frame_cap: copied_frame_width_cap(width, paper_width, margin) })
}

/// The commands the tab's Page sends as one undo step, "New Page": `page.add` ([`new_page_params`]), `page.size` making the new page `new_page` the printer paper's size as it is held
/// ([`NewPage`]), and, when the page on view has a structure, `swimlane.create` on the new page with its orientation, each lane's title and thickness, the lanes' length,
/// one phase whatever the structure on view has, the style and the structure's margin, then `swimlane.direction` for one that runs from right to left. The lanes' length is
/// capped at [`NewPage::frame_cap`]. A lane whose thickness or length cannot be told keeps `swimlane.create`'s. A page with no structure takes the page and its size alone.
pub(super) fn new_page_steps(page: u32, new_page: Option<u32>, copy: Option<Copied>, on_view: Option<NewPage>) -> Vec<serde_json::Value> {
    let mut steps = vec![json!({ "command": "page.add", "params": new_page_params(page) })];
    if let (Some(new_page), Some(on_view)) = (new_page, on_view) {
        steps.push(json!({ "command": "page.size", "params": {
            "page": new_page, "width": on_view.paper.0, "height": on_view.paper.1
        } }));
    }
    if let (Some(new_page), Some(copy)) = (new_page, copy) {
        let labels: Vec<&str> = copy.lanes.iter().map(|(title, _)| title.as_str()).collect();
        let mut params = json!({ "page": new_page, "lanes": copy.lanes.len(), "phases": 1, "orientation": copy.orientation, "labels": labels });
        if let Some(map) = params.as_object_mut() {
            if copy.lanes.iter().all(|(_, thick)| thick.is_finite() && *thick > 0.0) {
                let thick: Vec<f64> = copy.lanes.iter().map(|(_, thick)| *thick).collect();
                map.insert("thicknesses".to_owned(), json!(thick));
            }
            if copy.length.is_finite() && copy.length > 0.0 {
                let length = on_view.map_or(copy.length, |on_view| copy.length.min(on_view.frame_cap));
                map.insert("length".to_owned(), json!(length));
            }
            if let Some(style) = copy.style {
                map.insert("style".to_owned(), json!(style));
            }
            if copy.margin.is_finite() && copy.margin >= 0.0 {
                map.insert("margin".to_owned(), json!(copy.margin));
            }
        }
        steps.push(json!({ "command": "swimlane.create", "params": params }));
        // A structure is made left to right: one copied from the other way is turned in the same step.
        if copy.right_to_left {
            steps.push(json!({ "command": "swimlane.direction", "params": { "page": new_page, "direction": "right_to_left" } }));
        }
    }
    steps
}

/// A new frame's margin at each side, in paper inches: 0.25 in in a US-units drawing and 7.5 mm in a metric one, the engine's one rule (`new_frame_margin_inches`, as
/// `swimlane.create` makes it). The tab sends the copied structure's own margin, so this is only for a page on view with no structure.
fn new_frame_margin_inches(metric: bool) -> f64 {
    diacraft_engine::draw::container::swimlane::new_frame_margin_inches(if metric { Units::Metric } else { Units::Us })
}

/// The widest the copied frame may be, in paper inches: the narrower of the page on view's width and the paper's width as held, less twice the copied structure's margin (R260
/// "A new lane's margin, and the margin Insert > Page gives": 8.268 - 0.5 = 7.768, 5.827 - 0.5 = 5.327 and 8.5 - 0.5 = 8 in, the margin being 0.25 in there). The old
/// frame's width caps it too ([`new_page_steps`] takes the smaller). For the lanes R260 tried, the frame's width is the lanes' length.
fn copied_frame_width_cap(page_width: f64, paper_width: f64, margin: f64) -> f64 {
    (page_width.min(paper_width) - 2.0 * margin).max(0.0)
}

/// The `page.add` the tab's Page sends: a page like the page on view for its scale, units and grid (the size comes from [`NewPage`] in a `page.size` after it).
fn new_page_params(page: u32) -> serde_json::Value {
    json!({ "like": page })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/page_tabs/copied_lanes/tests.rs"]
mod tests;
