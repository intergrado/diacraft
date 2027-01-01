//! One master of an opened stencil, as a listing has it.

use serde_json::{Value, json};

use super::IconState;
use crate::stencil::meta::Pattern;

/// One master of an opened stencil, as a listing has it.
#[derive(Clone, Debug)]
pub struct MasterEntry {
    /// Where the master is in the stencil's model (`Document::masters`).
    pub(crate) position: usize,
    /// The master's `ID`. The first master with an `ID` is the one that has an entry; a hostile file's second one cannot be told from it.
    pub id: u32,
    pub(crate) name: String,
    /// The shape's size in inches: for a master of one shape, its `Width` and `Height`; of several, the box that holds them.
    pub(crate) width: f64,
    pub(crate) height: f64,
    pub(crate) connection_points: usize,
    pub(crate) one_d: bool,
    pub(crate) hidden: bool,
    /// How many shapes the master holds at its top level (a drop takes one).
    pub(crate) top_shapes: usize,
    pub(crate) icon: IconState,
    /// Whether one of the first shapes of the master shows a picture: its tile is then drawn as a page draws the master, where the master has no icon.
    pub pictured: bool,
    /// Whether the master's shape is a part of a structure: typed `Container` or `List` by its `User.msvStructureType`. The AutoConnect strip does
    /// not offer it, and AutoConnect does not join it.
    pub(crate) part: bool,
    /// What the master is as a pattern, by its `PatternFlags`; `None` for a master that is none.
    pub(crate) pattern: Option<Pattern>,
}

impl MasterEntry {
    pub(crate) fn to_json(&self) -> Value {
        let mut v = json!({
            "id": self.id.to_string(),
            "name": self.name,
            "width": self.width,
            "height": self.height,
            "connection_points": self.connection_points,
            "one_d": self.one_d,
            "hidden": self.hidden,
            "icon": match self.icon {
                IconState::Listed(info) => json!({ "format": info.format.word(), "bytes": info.bytes }),
                IconState::None | IconState::Refused(_) => Value::Null,
            },
        });
        if let (IconState::Refused(problem), Some(map)) = (self.icon, v.as_object_mut()) {
            map.insert("icon_refused".to_owned(), json!(problem.words()));
        }
        if let (Some(pattern), Some(map)) = (self.pattern, v.as_object_mut()) {
            map.insert("pattern".to_owned(), json!(pattern.word()));
            map.insert("mode".to_owned(), json!(pattern.mode_word()));
            map.insert("scaled".to_owned(), json!(pattern.is_scaled()));
        }
        if let (true, Some(map)) = (self.part, v.as_object_mut()) {
            map.insert("part".to_owned(), json!(true));
            if !self.one_d {
                map.insert("autoconnect".to_owned(), json!(false));
            }
        }
        v
    }
}
