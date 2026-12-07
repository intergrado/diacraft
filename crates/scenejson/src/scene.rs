//! Temporary typed source records; retained only while constructing cells.
use crate::setting::Setting;
use crate::{ErrorKind, ImportError, json, work::Budget};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Deserialize)]
pub(crate) struct Binding {
    #[serde(rename = "elementId")]
    pub target: String,
    #[serde(default, rename = "focus")]
    pub _focus: Option<f64>,
    #[serde(default, rename = "gap")]
    pub _gap: Option<f64>,
    #[serde(default, rename = "fixedPoint")]
    pub _fixed_point: Option<[f64; 2]>,
    #[serde(default, rename = "mode")]
    pub _mode: Option<String>,
}
#[derive(Debug, Deserialize)]
pub(crate) struct BoundElement {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
}
#[derive(Debug, Deserialize)]
pub(crate) struct Element {
    pub id: String,
    #[serde(default, rename = "frameId")]
    pub frame: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "fileId")]
    pub file: Option<String>,
    #[serde(default)]
    pub scale: Vec<f64>,
    #[serde(default)]
    pub crop: Setting,
    #[serde(default, rename = "containerId")]
    pub container: Option<String>,
    #[serde(default, rename = "boundElements")]
    pub bound: Option<Vec<BoundElement>>,
    #[serde(default, rename = "labelPosition")]
    pub label_position: Option<f64>,
    #[serde(rename = "type")]
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub angle: f64,
    #[serde(default, rename = "isDeleted")]
    pub deleted: bool,
    #[serde(default, rename = "groupIds")]
    pub groups: Vec<String>,
    #[serde(default)]
    pub points: Vec<[f64; 2]>,
    #[serde(default)]
    pub pressures: Vec<f64>,
    #[serde(default, rename = "startBinding")]
    pub start_binding: Option<Binding>,
    #[serde(default, rename = "endBinding")]
    pub end_binding: Option<Binding>,
    #[serde(default, rename = "startArrowhead")]
    pub start_arrow: Setting,
    #[serde(default, rename = "endArrowhead")]
    pub end_arrow: Setting,
    #[serde(default)]
    pub roundness: Setting,
    #[serde(skip)]
    pub degenerate: bool,
    #[serde(skip)]
    pub point_centre: [f64; 2],
    #[serde(default, rename = "strokeColor")]
    pub stroke: Setting,
    #[serde(default, rename = "backgroundColor")]
    pub background: Setting,
    #[serde(default, rename = "strokeWidth")]
    pub stroke_width: Setting,
    #[serde(default, rename = "strokeStyle")]
    pub stroke_style: Setting,
    #[serde(default, rename = "fillStyle")]
    pub fill_style: Setting,
    #[serde(default, rename = "opacity")]
    pub opacity: Setting,
    #[serde(default, rename = "roughness")]
    pub roughness: Setting,
    #[serde(default, rename = "fontSize")]
    pub font_size: Setting,
    #[serde(default, rename = "fontFamily")]
    pub font_family: Setting,
    #[serde(default, rename = "textAlign")]
    pub text_align: Setting,
    #[serde(default, rename = "verticalAlign")]
    pub vertical_align: Setting,
    #[serde(default, rename = "lineHeight")]
    pub line_height: Setting,
    #[serde(default)]
    pub locked: bool,
    #[serde(default, rename = "text")]
    pub text: Option<String>,
    #[serde(default, rename = "originalText")]
    pub original_text: Option<String>,
    #[serde(default, rename = "link")]
    pub link: Option<String>,
}
pub(crate) struct Scene {
    pub elements: Vec<Element>,
    pub background: Setting,
}

pub(crate) fn decode(bytes: &[u8], budget: &mut Budget<'_>) -> Result<Scene, ImportError> {
    let mut elements = Vec::new();
    let mut ids = BTreeSet::new();
    let mut background = Setting::Missing;
    let mut seen_background = false;
    json::object(bytes, |key, range| {
        if key == "appState" {
            let raw = bytes.get(range.clone()).ok_or_else(ImportError::malformed)?;
            if raw != b"null" {
                json::object(raw, |key, span| {
                    if key == "viewBackgroundColor" {
                        if seen_background {
                            return Err(ImportError::malformed());
                        }
                        seen_background = true;
                        json::capped_string(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, 256)?;
                        if span.len() > 1538 {
                            return Err(ImportError::limit());
                        }
                        background =
                            serde_json::from_slice(raw.get(span).ok_or_else(ImportError::malformed)?).map_err(|_| ImportError::malformed())?;
                    }
                    Ok(())
                })?;
            }
        }
        if key != "elements" {
            return Ok(());
        }
        json::array(bytes.get(range).ok_or_else(ImportError::malformed)?, |raw| {
            if elements.len() >= budget.limits.max_elements.min(100_000) {
                return Err(ImportError::limit());
            }
            budget.charge(u64::try_from(raw.len()).map_err(|_| ImportError::limit())?, 1536)?;
            json::object(raw, |key, span| {
                let string_cap = match key {
                    "id" | "containerId" | "frameId" | "fileId" => Some(budget.limits.max_id_bytes.min(256)),
                    "text" | "originalText" | "link" | "name" => Some(budget.limits.max_label_bytes.min(1 << 20)),
                    "type" | "strokeColor" | "backgroundColor" | "strokeStyle" | "fillStyle" | "textAlign" | "verticalAlign" | "fontFamily"
                    | "strokeWidth" | "opacity" | "roughness" | "fontSize" | "lineHeight" | "startArrowhead" | "endArrowhead" => Some(256),
                    _ => None,
                };
                if let Some(cap) = string_cap {
                    json::capped_string(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, cap)?;
                }
                if key == "boundElements" {
                    let v = raw.get(span.clone()).ok_or_else(ImportError::malformed)?;
                    if v != b"null" {
                        let mut count = 0usize;
                        json::array(v, |item| {
                            count += 1;
                            if count > budget.limits.max_elements.min(100_000) {
                                return Err(ImportError::limit());
                            }
                            budget.charge(1, 1024)?;
                            json::object(item, |key, span| {
                                if matches!(key, "id" | "type") {
                                    json::capped_string(
                                        item.get(span).ok_or_else(ImportError::malformed)?,
                                        if key == "id" { budget.limits.max_id_bytes.min(256) } else { 256 },
                                    )?;
                                }
                                Ok(())
                            })?;
                            if item.len() > 4096 {
                                return Err(ImportError::limit());
                            }
                            Ok(())
                        })?;
                    }
                }
                if key == "scale" {
                    let mut count = 0;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |_| {
                        count += 1;
                        if count > 2 {
                            return Err(ImportError::limit());
                        }
                        Ok(())
                    })?;
                }
                if key == "pressures" {
                    let mut count = 0usize;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |_| {
                        count += 1;
                        if count > budget.limits.max_points_each.min(20_000) {
                            return Err(ImportError::limit());
                        }
                        budget.charge(1, 32)
                    })?;
                }
                if key == "points" {
                    let mut count = 0usize;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |_| {
                        count = count.checked_add(1).ok_or_else(ImportError::limit)?;
                        if count > budget.limits.max_points_each.min(20_000) {
                            return Err(ImportError::limit());
                        }
                        budget.report.work.points = budget.report.work.points.checked_add(1).ok_or_else(ImportError::limit)?;
                        if budget.report.work.points
                            > u64::try_from(budget.limits.max_points_total.min(1_000_000)).map_err(|_| ImportError::limit())?
                        {
                            return Err(ImportError::limit());
                        }
                        budget.charge(1, 64)
                    })?;
                }
                if matches!(key, "startBinding" | "endBinding") {
                    let binding = raw.get(span.clone()).ok_or_else(ImportError::malformed)?;
                    if binding != b"null" {
                        json::object(binding, |field, value| {
                            if matches!(field, "elementId" | "mode") {
                                json::capped_string(
                                    binding.get(value.clone()).ok_or_else(ImportError::malformed)?,
                                    if field == "elementId" { budget.limits.max_id_bytes.min(256) } else { 256 },
                                )?;
                            }
                            if field == "elementId" && value.len() > budget.limits.max_id_bytes.min(256).saturating_mul(6).saturating_add(2) {
                                return Err(ImportError::limit());
                            }
                            Ok(())
                        })?;
                    }
                }
                if key == "groupIds" {
                    let mut count = 0usize;
                    json::array(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, |id| {
                        count = count.checked_add(1).ok_or_else(ImportError::limit)?;
                        if count > budget.limits.max_group_depth.min(64)
                            || id.len() > budget.limits.max_id_bytes.min(256).saturating_mul(6).saturating_add(2)
                        {
                            return Err(ImportError::limit());
                        }
                        json::capped_string(id, budget.limits.max_id_bytes.min(256))?;
                        budget.charge(u64::try_from(id.len()).map_err(|_| ImportError::limit())?, 512)
                    })?;
                }
                let max = if key == "id" { budget.limits.max_id_bytes.min(256) } else { 256 };
                if matches!(key, "id" | "type" | "containerId" | "fileId" | "frameId") && span.len() > max.saturating_mul(6).saturating_add(2) {
                    return Err(ImportError::limit());
                }
                let cap = if matches!(key, "text" | "originalText" | "link" | "name") {
                    budget.limits.max_label_bytes.min(1 << 20)
                } else if matches!(
                    key,
                    "startArrowhead"
                        | "endArrowhead"
                        | "strokeColor"
                        | "backgroundColor"
                        | "strokeWidth"
                        | "strokeStyle"
                        | "fillStyle"
                        | "opacity"
                        | "roughness"
                        | "fontSize"
                        | "fontFamily"
                        | "textAlign"
                        | "verticalAlign"
                        | "lineHeight"
                ) {
                    256
                } else {
                    return Ok(());
                };
                if span.len() > cap.saturating_mul(6).saturating_add(2) {
                    return Err(ImportError::limit());
                }
                Ok(())
            })?;
            let mut e: Element = serde_json::from_slice(raw).map_err(|_| ImportError::malformed())?;
            // Selection rectangles are editor helpers, not drawing content. Identity and budgets still apply.
            e.deleted |= e.kind == "selection";
            if e.id.is_empty() || e.id.len() > budget.limits.max_id_bytes.min(256) || e.kind.len() > 256 {
                return Err(ImportError::limit());
            }
            if e.groups.iter().any(|g| g.is_empty() || g.len() > budget.limits.max_id_bytes.min(256)) {
                return Err(ImportError::new(
                    ErrorKind::InvalidReference,
                    "scenejson_group_invalid",
                    "the scene contains an empty or oversized group ID",
                ));
            }
            budget.identity(e.id.len(), ids.len())?;
            if !ids.insert(e.id.clone()) {
                return Err(ImportError::new(ErrorKind::DuplicateId, "scenejson_duplicate_id", "the scene contains a duplicate element ID"));
            }
            if e.file.as_ref().is_some_and(|s| s.len() > budget.limits.max_id_bytes.min(256)) {
                return Err(ImportError::limit());
            }
            if e.container.as_ref().is_some_and(|s| s.len() > budget.limits.max_id_bytes.min(256))
                || e.bound.iter().flatten().any(|v| v.id.len() > budget.limits.max_id_bytes.min(256) || v.kind.len() > 256)
            {
                return Err(ImportError::limit());
            }
            if e.label_position.is_some_and(|v| !v.is_finite() || !(0.0..=1.0).contains(&v)) {
                return Err(bad_number());
            }
            for binding in [&e.start_binding, &e.end_binding].into_iter().flatten() {
                if binding.target.len() > budget.limits.max_id_bytes.min(256) || binding._mode.as_ref().is_some_and(|s| s.len() > 256) {
                    return Err(ImportError::limit());
                }
            }
            for p in &e.points {
                for n in p {
                    if !n.is_finite() || n.abs() > budget.limits.max_coord.min(1_000_000.) {
                        return Err(bad_number());
                    }
                }
            }
            if let Some(first) = e.points.first() {
                let (mut lo, mut hi) = (*first, *first);
                for p in &e.points {
                    for axis in 0..2 {
                        if let (Some(a), Some(z), Some(v)) = (lo.get_mut(axis), hi.get_mut(axis), p.get(axis)) {
                            *a = a.min(*v);
                            *z = z.max(*v);
                        }
                    }
                }
                let [lx, ly] = lo;
                let [hx, hy] = hi;
                e.point_centre = [(lx + hx) * 0.5, (ly + hy) * 0.5];
                if e.kind == "freedraw" && lx == hx && ly == hy {
                    e.degenerate = true;
                }
            }
            if matches!(e.kind.as_str(), "line" | "arrow" | "freedraw") && e.points.is_empty() {
                return Err(ImportError::new(ErrorKind::Malformed, "scenejson_path_missing", "line and arrow elements require saved points"));
            }
            for n in [e.x, e.y, e.width, e.height] {
                if !n.is_finite() || n.abs() > budget.limits.max_coord.min(1_000_000.0) {
                    return Err(bad_number());
                }
            }
            if e.width < 0.0 || e.height < 0.0 || !e.angle.is_finite() {
                return Err(bad_number());
            }
            e.angle %= std::f64::consts::TAU;
            if !e.deleted && !matches!(e.kind.as_str(), "line" | "arrow" | "freedraw") && (e.width == 0.0 || e.height == 0.0) {
                e.degenerate = true;
                e.width = e.width.max(1.0);
                e.height = e.height.max(1.0);
                budget.note("degenerate_shape", &e.id)?;
            }
            elements.try_reserve(1).map_err(|_| memory())?;
            elements.push(e);
            budget.report.work.elements += 1;
            Ok(())
        })
    })?;
    Ok(Scene { elements, background })
}
pub(crate) fn bad_number() -> ImportError {
    ImportError::new(ErrorKind::InvalidNumber, "scenejson_bad_number", "the scene has a nonfinite, negative-sized or out-of-range coordinate")
}
pub(crate) fn memory() -> ImportError {
    ImportError::new(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "there is not enough memory to import the scene")
}
