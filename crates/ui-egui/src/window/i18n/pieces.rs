//! A sentence with input boxes in it: one row of the catalog for the whole sentence, drawn in pieces around the boxes, in the order the translation has them.

/// The words of `form` before its first place `{name}`, then, for each place in the order the sentence has them, the index of its name in `places` and the words after
/// it. The blanks beside a box are left out. A place the sentence lacks comes last with no words, so that no box is lost. A sentence that the pseudo language marks as a
/// whole (`⟦…⟧`) has each of its pieces marked, so that no piece reads as a word that was never looked up.
pub(crate) fn around(form: &str, places: &[&str]) -> (String, Vec<(usize, String)>) {
    let marked = form.strip_prefix('⟦').and_then(|rest| rest.strip_suffix('⟧'));
    let inner = marked.unwrap_or(form);
    let piece = |from: usize, to: usize| {
        let words = inner.get(from..to).unwrap_or_default().trim();
        match marked {
            Some(_) if !words.is_empty() => format!("⟦{words}⟧"),
            _ => words.to_owned(),
        }
    };
    let mut found: Vec<(usize, usize, usize)> = places
        .iter()
        .enumerate()
        .filter_map(|(n, name)| {
            let place = format!("{{{name}}}");
            inner.find(&place).map(|at| (at, at.saturating_add(place.len()), n))
        })
        .collect();
    found.sort_unstable();
    let lead = piece(0, found.first().map_or(inner.len(), |first| first.0));
    let ends = found.iter().skip(1).map(|next| next.0).chain(std::iter::once(inner.len()));
    let mut rest: Vec<(usize, String)> = found.iter().zip(ends).map(|(&(_, end, n), to)| (n, piece(end, to))).collect();
    let missing: Vec<(usize, String)> = (0..places.len()).filter(|n| !rest.iter().any(|(held, _)| held == n)).map(|n| (n, String::new())).collect();
    rest.extend(missing);
    (lead, rest)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/i18n/pieces/tests.rs"]
mod tests;
