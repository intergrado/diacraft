//! What the marks of a structure's parts say of the structure.

use super::changed::Changed;
use crate::draw::Problem;
use crate::draw::container::lists::{Dir, MAX_LIST_MEMBERS, Structure, direction, frame_margin, is_pool, number_of, own_role};
use crate::draw::container::outline::words_are_turned;
use crate::draw::container::page::Page;
use crate::draw::container::settings::Settings;
use crate::draw::container::swimlane_style::style_of;
use crate::stencil::number_text;
use crate::stencil::swimlane::flowchart_style_number;

/// The row of a frame that holds the number of its style, and what every frame of an earlier build of DiaCraft's holds there.
pub(super) const STYLE_NUMBER_ROW: &str = "visCFFStyle";
const EARLIER_NUMBER: f64 = 1.0;

/// What the marks of a structure's parts say of the structure.
pub(super) struct Facts {
    pub(super) structure: Structure,
    /// Whether it is a pool.
    pub(super) pool: bool,
    /// How many lanes it has.
    pub(super) lanes: usize,
    /// Whether its lanes stand upright, side by side.
    pub(super) upright: bool,
    /// The frame's margin, `User.visMargins`, in drawing units.
    pub(super) margin: Option<f64>,
    /// Whether the label of every lane is turned from the way a new lane's runs.
    pub(super) turned: bool,
    /// The number of the frame's style, where that is one of DiaCraft's and the frame holds no number of another program's.
    pub(super) style: Option<usize>,
    /// The settings text of a lane; `None` for a structure with no frame.
    pub(super) settings: Option<String>,
}

impl Facts {
    /// What the structure `s` is, after the edit that made `changed`, or as a drawing that is saved holds it.
    pub(super) fn read(p: &Page<'_>, s: Structure, changed: Option<&Changed>) -> Result<Facts, Problem> {
        let lanes = p.list_members_of(s.lanes)?;
        let dir = direction(p, s.lanes)?.unwrap_or(Dir::Down);
        let turned = labels_turned(p, &lanes, dir)?;
        let (pool, margin) = match s.frame {
            Some(frame) => (is_pool(p, frame)?, frame_margin(p, frame)?),
            None => (false, None),
        };
        let mut facts = Facts { structure: s, pool, lanes: lanes.len(), upright: dir == Dir::Across, margin, turned, style: None, settings: None };
        if let Some(frame) = s.frame {
            facts.style = if pool { None } else { style_number(p, frame, changed)? };
            facts.settings = Some(facts.settings_text(p, frame)?);
        }
        Ok(facts)
    }

    /// The settings text of the lanes of the frame `frame`: six settings in their order.
    fn settings_text(&self, p: &Page<'_>, frame: u32) -> Result<String, Problem> {
        let held = |row: &str| -> Result<String, Problem> { Ok(number_text(number_of(p, frame, row)?.unwrap_or(0.0))) };
        // A list of DiaCraft's is given what its lanes' labels are; another program's says it itself.
        let turned = match own_role(p, self.structure.lanes)? {
            Some(_) => number_text(f64::from(u8::from(self.turned))),
            None => number_text(number_of(p, self.structure.lanes, "visRotateLabel")?.unwrap_or(0.0)),
        };
        Ok(format!(
            "/stg1={}, /stg2={}, /stg3={}, /stg4={}, /stg5={:.4}, /stg6={turned}",
            self.style.map_or_else(|| held(STYLE_NUMBER_ROW), |number| Ok(number.to_string()))?,
            held("visShowPhase")?,
            held("visShowTitle")?,
            self.lanes,
            self.margin.unwrap_or(0.0),
        ))
    }
}

/// The number of the style of the frame `frame`. `None` for a frame with no style of DiaCraft's, and for one that holds the number of another program: that stays until a style is chosen here.
fn style_number(p: &Page<'_>, frame: u32, changed: Option<&Changed>) -> Result<Option<usize>, Problem> {
    let Some(number) = style_of(p, frame)?.and_then(flowchart_style_number) else { return Ok(None) };
    let held = number_of(p, frame, STYLE_NUMBER_ROW)?.map(number_text);
    let is_ours = held.is_none_or(|held| held == number.to_string() || held == number_text(EARLIER_NUMBER));
    Ok((is_ours || changed.is_some_and(|changed| changed.restyled.contains(&frame))).then_some(number))
}

/// Whether the words of the title of every lane of `lanes`, which lie `dir`, run another way than a new lane's: along a lane that lies across the page, and up one that stands. (An older version
/// turned them with their title, to another side of the lane.) A lane another program drew has its label in its own cells, and is not turned.
fn labels_turned(p: &Page<'_>, lanes: &[u32], dir: Dir) -> Result<bool, Problem> {
    for lane in lanes.iter().take(MAX_LIST_MEMBERS) {
        if own_role(p, *lane)?.is_none() {
            return Ok(false);
        }
        let turned = p.shape_ref(*lane).and_then(|at| p.doc.shape(&at)).is_some_and(|shape| words_are_turned(&shape.sheet));
        let upright = Settings::read(p, *lane)?.heading.is_vertical() != turned;
        if upright == (dir == Dir::Down) {
            return Ok(false);
        }
    }
    Ok(!lanes.is_empty())
}
