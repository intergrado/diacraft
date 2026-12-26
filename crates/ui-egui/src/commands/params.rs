//! The readers of a window command's parameters: each gives the value of one key, or refuses in words.

use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value};

pub(crate) fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

pub(crate) fn number(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<f64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().filter(|n| n.is_finite()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a finite number"))),
    }
}

/// A place or a size in points, that may be left out: a finite number, held to a hundred thousand points either way.
pub(super) fn points(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<f32>> {
    Ok(number(cmd, p, key)?.map(|v| v.clamp(-100_000.0, 100_000.0) as f32))
}

pub(crate) fn flag(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// A whole number, of either sign, that may be left out.
pub(super) fn signed(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<i64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_i64().map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

pub(super) fn text<'a>(cmd: &str, p: &'a Map<String, Value>, key: &str) -> Result<&'a str> {
    match p.get(key) {
        Some(Value::String(s)) => Ok(s),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
        None => Err(bad(cmd, format!("missing `{key}`"))),
    }
}

/// A whole number that may be left out.
pub(crate) fn optional_whole(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<u32>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

/// A list of at most `most` whole numbers that may be left out.
pub(super) fn optional_wholes(cmd: &str, p: &Map<String, Value>, key: &str, most: usize) -> Result<Option<Vec<u32>>> {
    let wrong = || bad(cmd, format!("`{key}` must be a list of whole numbers"));
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) if items.len() <= most => {
            items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)).collect::<Result<Vec<u32>>>().map(Some)
        }
        Some(Value::Array(_)) => Err(bad(cmd, format!("`{key}` holds at most {most} numbers"))),
        Some(_) => Err(wrong()),
    }
}

pub(crate) fn optional_text<'a>(cmd: &str, p: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
    }
}
