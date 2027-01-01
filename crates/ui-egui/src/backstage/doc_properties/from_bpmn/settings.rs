//! The settings of other programs that the drawing holds, as `document.inspect` tells them, and the sentence that says who holds what.

use diacraft_engine::said_name;
use diacraft_i18n::{filled, tl, tn};
use serde_json::Value;

/// The most programs that the sentence names.
const MOST_NAMES: usize = 3;

/// The settings of other programs that the drawing holds.
#[derive(Clone, Debug)]
pub(super) struct Settings {
    pub(super) holders: u64,
    programs: u64,
    /// The namespaces, as the engine lists them.
    pub(super) namespaces: Vec<String>,
}

impl Settings {
    /// `bpmn_settings` of `document.inspect`, `None` when no element holds a setting.
    pub(super) fn told(settings: &Value) -> Option<Settings> {
        let holders = settings["holders"].as_u64().filter(|holders| *holders > 0)?;
        let given = settings["namespaces"].as_array().into_iter().flatten();
        let namespaces = given.filter_map(Value::as_str).map(str::to_owned).collect();
        Some(Settings { holders, programs: settings["programs"].as_u64().unwrap_or(0), namespaces })
    }

    /// Who holds what, in one sentence, with at most three names of programs.
    pub(super) fn sentence(&self) -> String {
        let mut names: Vec<String> = Vec::new();
        for name in self.namespaces.iter().map(|namespace| said_name(namespace)) {
            if names.len() < MOST_NAMES && !names.contains(&name) {
                names.push(name);
            }
        }
        if self.programs <= 1 {
            let form = tn!(
                self.holders,
                "{n} element holds settings of another program: {name}. No page shows them, and they may hold a password.",
                "{n} elements hold settings of another program: {name}. No page shows them, and they may hold a password."
            );
            return filled(&form, &[("name", names.first().map_or("", String::as_str))]);
        }
        let form = tn!(
            self.holders,
            "{n} element holds settings of {count} other programs: {names}. No page shows them, and they may hold a password.",
            "{n} elements hold settings of {count} other programs: {names}. No page shows them, and they may hold a password."
        );
        let rest = self.programs.saturating_sub(u64::try_from(names.len()).unwrap_or(u64::MAX));
        filled(&form, &[("count", &self.programs.to_string()), ("names", &listed(&names, rest))])
    }
}

/// `names` as a sentence lists them, with `rest` more that are counted and not named.
fn listed(names: &[String], rest: u64) -> String {
    if rest > 0 {
        let form = tn!(rest, "{names} and {n} more", "{names} and {n} more");
        return filled(&form, &[("names", &names.join(", "))]);
    }
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => filled(tl!("{names} and {last}"), &[("names", &first.join(", ")), ("last", last)]),
    }
}
