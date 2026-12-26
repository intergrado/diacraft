//! The window commands' parameter docs keep their entries apart with semicolons and put no semicolon inside brackets.

const PARAM_TYPES: [&str; 6] = ["true or false", "whole number", "number", "text", "array", "object"];

fn param_definition_start(rest: &str) -> Option<&str> {
    let len = rest.char_indices().find(|(_, c)| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')).map_or(rest.len(), |(at, _)| at);
    if len == 0 || !rest.as_bytes().first().is_some_and(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let name = &rest[..len];
    let after = rest[len..].trim_start().strip_prefix(':')?.trim_start();
    PARAM_TYPES.iter().any(|kind| after.strip_prefix(kind).is_some_and(boundary)).then_some(name)
}

fn boundary(tail: &str) -> bool {
    tail.chars().next().is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
}

fn params_doc_problems(id: &str, doc: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut brackets: Vec<char> = Vec::new();
    for (at, c) in doc.char_indices() {
        match c {
            '(' => brackets.push(')'),
            '[' => brackets.push(']'),
            '{' => brackets.push('}'),
            ')' | ']' | '}' => {
                if brackets.last() == Some(&c) {
                    brackets.pop();
                }
            }
            ';' if !brackets.is_empty() => problems.push(format!("`{id}`: a `;` inside brackets")),
            ',' if brackets.is_empty() => {
                if let Some(name) = param_definition_start(doc[at + 1..].trim_start()) {
                    problems.push(format!("`{id}`: `{name}: ...` follows a comma, not a `;`"));
                }
            }
            _ => {}
        }
    }
    problems
}

#[test]
fn no_window_params_doc_hides_a_semicolon_in_brackets_or_joins_entries_with_a_comma() {
    let mut problems = Vec::new();
    for c in diacraft_ui_egui::commands::ui_commands() {
        problems.extend(params_doc_problems(c.id, c.params));
    }
    assert!(problems.is_empty(), "window params docs with a semicolon in brackets or a parameter after a comma:\n{}", problems.join("\n"));
}
