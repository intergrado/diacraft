//! The window's command rows as the browser version holds them: the names of the parameters and whether each may be left out, without their prose.
//!
//! The browser reads a row's `params` as it reads an engine command's, so it keeps the engine's short form of them
//! ([`diacraft_engine::ParamsBytes`]). The rows are made while compiling from the whole tables, so their prose does not reach the module.

use diacraft_engine::{ParamsBytes, short_len};

use super::{COMMAND_TABLES, UiCommand};

const COUNT: usize = row_count(COMMAND_TABLES);
const LEN: usize = params_len(COMMAND_TABLES);
const PARAMS: &ParamsBytes<LEN> = &all_params(COMMAND_TABLES);

/// Every row of [`COMMAND_TABLES`], in the same order, with the short form of its `params`.
pub(crate) static ROWS: [UiCommand; COUNT] = short_rows(COMMAND_TABLES, PARAMS.as_str());

const fn row_count(mut tables: &[&[UiCommand]]) -> usize {
    let mut count = 0;
    while let [table, rest @ ..] = tables {
        count += table.len();
        tables = rest;
    }
    count
}

/// How long the short forms of all the rows' `params` are, one after the other.
const fn params_len(mut tables: &[&[UiCommand]]) -> usize {
    let mut len = 0;
    while let [table, rest @ ..] = tables {
        let mut rows = *table;
        while let [row, more @ ..] = rows {
            len += short_len(row.params);
            rows = more;
        }
        tables = rest;
    }
    len
}

/// The short forms of all the rows' `params`, one after the other.
const fn all_params(mut tables: &[&[UiCommand]]) -> ParamsBytes<LEN> {
    let mut out = ParamsBytes::EMPTY;
    while let [table, rest @ ..] = tables {
        let mut rows = *table;
        while let [row, more @ ..] = rows {
            out.push_doc(row.params);
            rows = more;
        }
        tables = rest;
    }
    out
}

/// The rows of `tables`, each with its own part of `params`.
const fn short_rows(mut tables: &[&[UiCommand]], mut params: &'static str) -> [UiCommand; COUNT] {
    const BLANK: UiCommand = UiCommand { id: "", label: "", menu: &[], shortcut: None, params: "" };
    let mut out = [BLANK; COUNT];
    let mut at = 0;
    while let [table, rest @ ..] = tables {
        let mut rows = *table;
        while let [row, more @ ..] = rows {
            let (mine, after) = params.split_at(short_len(row.params));
            out[at] = UiCommand { id: row.id, label: row.label, menu: row.menu, shortcut: row.shortcut, params: mine };
            params = after;
            at += 1;
            rows = more;
        }
        tables = rest;
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/commands/browser_rows/tests.rs"]
mod tests;
