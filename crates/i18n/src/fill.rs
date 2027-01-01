//! A sentence with several named places, filled in one pass.

/// `form` with each of its places (`{name}`) replaced by its words, in one pass: what looks like a place in the words put in is left as it is.
pub fn filled(form: &str, places: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(form.len());
    let mut rest = form;
    while let Some((before, on)) = rest.find('{').and_then(|at| rest.split_at_checked(at)) {
        out.push_str(before);
        let found = places.iter().find_map(|(name, with)| on.strip_prefix('{')?.strip_prefix(*name)?.strip_prefix('}').map(|after| (with, after)));
        rest = match found {
            Some((with, after)) => {
                out.push_str(with);
                after
            }
            None => {
                out.push('{');
                on.get(1..).unwrap_or_default()
            }
        };
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/i18n/src/fill/tests.rs"]
mod tests;
