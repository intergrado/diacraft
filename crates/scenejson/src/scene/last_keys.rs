//! The last value of each key that is read in one object of a scene: a key written twice counts as the editor's JSON parser counts it, and the last one is used.

use super::memory;
use crate::{ImportError, json};
use std::ops::Range;

/// The keys of the root that are read.
pub(crate) const ROOT: &[&str] = &["type", "elements", "appState", "files"];

/// The keys of an element that are read.
pub(super) const ELEMENT: &[&str] = &[
    "id",
    "frameId",
    "name",
    "fileId",
    "scale",
    "crop",
    "containerId",
    "boundElements",
    "labelPosition",
    "type",
    "x",
    "y",
    "width",
    "height",
    "angle",
    "isDeleted",
    "groupIds",
    "points",
    "pressures",
    "startBinding",
    "endBinding",
    "startArrowhead",
    "endArrowhead",
    "roundness",
    "strokeSharpness",
    "font",
    "strokeColor",
    "backgroundColor",
    "strokeWidth",
    "strokeStyle",
    "fillStyle",
    "opacity",
    "roughness",
    "fontSize",
    "fontFamily",
    "textAlign",
    "verticalAlign",
    "lineHeight",
    "locked",
    "text",
    "originalText",
    "link",
    "seed",
    "strokeOptions",
    "arc",
    "autoResize",
];

/// The keys of a binding that are read.
pub(super) const BINDING: &[&str] = &["elementId", "focus", "gap", "fixedPoint", "mode"];

/// The keys of an item of `boundElements` that are read.
pub(super) const BOUND: &[&str] = &["id", "type"];

/// The places of the last value of each of `keys` in one object, and whether one of them is written twice.
pub(crate) struct LastKeys {
    keys: &'static [&'static str],
    found: Vec<(&'static str, Range<usize>)>,
    pub repeated: bool,
}

impl LastKeys {
    /// Nothing found yet.
    pub fn new(keys: &'static [&'static str]) -> Self {
        Self { keys, found: Vec::new(), repeated: false }
    }

    /// The last values of `keys` in the object `raw`.
    pub fn of(keys: &'static [&'static str], raw: &[u8]) -> Result<Self, ImportError> {
        let mut last = Self::new(keys);
        json::object(raw, |key, span| {
            last.see(key, span);
            Ok(())
        })?;
        Ok(last)
    }

    /// Takes in that `key` has its value at `span`. A key that is not read is passed over.
    pub fn see(&mut self, key: &str, span: Range<usize>) {
        let Some(&name) = self.keys.iter().find(|read| **read == key) else {
            return;
        };
        if let Some((_, place)) = self.found.iter_mut().find(|(found, _)| *found == name) {
            *place = span;
            self.repeated = true;
        } else {
            self.found.push((name, span));
        }
    }

    /// The last value of `key` in `raw`, the object the places were found in.
    pub fn value<'a>(&self, raw: &'a [u8], key: &str) -> Option<&'a [u8]> {
        self.found.iter().find(|(found, _)| *found == key).and_then(|(_, place)| raw.get(place.clone()))
    }

    /// Whether an item of `boundElements`, `raw`, names an element: it has an `id` and a `type` that are not `null`.
    pub fn names_an_element(&self, raw: &[u8]) -> bool {
        BOUND.iter().all(|key| self.value(raw, key).is_some_and(|value| value != b"null"))
    }

    /// The object of the last values of `raw` alone, which is what `serde` is given, for it refuses a field written twice. Its bindings are made the same way, and of its
    /// `boundElements` the items that name an element are kept. It is never longer than `raw`, and the caller charges for it.
    pub fn object(&self, raw: &[u8]) -> Result<Vec<u8>, ImportError> {
        let mut out = Vec::new();
        out.try_reserve_exact(raw.len()).map_err(|_| memory())?;
        out.push(b'{');
        for (at, (key, place)) in self.found.iter().enumerate() {
            let value = raw.get(place.clone()).ok_or_else(ImportError::malformed)?;
            if at > 0 {
                out.push(b',');
            }
            out.push(b'"');
            out.extend_from_slice(key.as_bytes());
            out.extend_from_slice(b"\":");
            match *key {
                "startBinding" | "endBinding" if value.first() == Some(&b'{') => out.extend_from_slice(&Self::of(BINDING, value)?.object(value)?),
                "boundElements" if value.first() == Some(&b'[') => named(value, &mut out)?,
                _ => out.extend_from_slice(value),
            }
        }
        out.push(b'}');
        Ok(out)
    }
}

/// The items of `boundElements` that name an element, each of its last values alone.
fn named(list: &[u8], out: &mut Vec<u8>) -> Result<(), ImportError> {
    out.push(b'[');
    let mut first = true;
    json::array(list, |item| {
        if item.first() != Some(&b'{') {
            return Ok(());
        }
        let last = LastKeys::of(BOUND, item)?;
        if last.names_an_element(item) {
            if !first {
                out.push(b',');
            }
            first = false;
            out.extend_from_slice(&last.object(item)?);
        }
        Ok(())
    })?;
    out.push(b']');
    Ok(())
}
