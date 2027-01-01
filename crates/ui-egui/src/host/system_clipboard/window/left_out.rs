//! What of a copy's pictures the system clipboard left off, in words.

use std::collections::HashSet;

use diacraft_clipboard::{ClipboardError, Format, Written};
use diacraft_i18n::{filled, reason, tl};

use crate::host::system_clipboard::offer::{shapes_format, web_data_format, web_map_format};

/// Whether `format` of a copy's item is one of its pictures: not the shapes' own formats and not the text.
fn picture_format(format: &Format) -> bool {
    *format != Format::Text && [shapes_format(), web_map_format(), web_data_format(0)].iter().all(|own| own.as_ref() != Some(format))
}

/// The compact name a picture format goes by in the status bar; `None` for a format that is not one of a copy's pictures.
fn picture_name(format: &Format) -> Option<String> {
    if !picture_format(format) {
        return None;
    }
    Some(match format {
        Format::Png => "PNG".to_owned(),
        // `Dib` is only read from another program and a copy never offers it; were it named, it is a bitmap like `DibV5`.
        // i18n: A kind of picture in the list of those left off the system clipboard: "Part of the picture was left off: PNG, bitmap".
        Format::DibV5 | Format::Dib => tl!("bitmap").to_owned(),
        Format::Emf => "EMF".to_owned(),
        Format::Custom(custom) => match custom.mime() {
            "image/svg+xml" => "SVG".to_owned(),
            "application/pdf" => "PDF".to_owned(),
            "image/tiff" => "TIFF".to_owned(),
            "text/html" => "HTML".to_owned(),
            other => other.to_owned(),
        },
        // A list of files is no picture (and, like `Dib`, only ever read from another program).
        Format::Text | Format::FileList => return None,
    })
}

/// What of a copy's pictures the system clipboard left off, in words, when it did: each picture format it did not take, with the reason it was left off.
///
/// An EMF left out has a sentence of its own, first, in the writer's words. Then the names of the others come first, in the order the formats
/// were left off, so that the status bar's bound cuts the reasons and never a name; a later format's reason is still said when it fits.
pub(super) fn what_was_left_out(written: &Written) -> Option<String> {
    let mut seen = HashSet::new();
    // Each format's name and the reason it was left off, in the order they were left off.
    let mut omitted: Vec<(String, String)> = Vec::new();
    let mut emf: Option<String> = None;
    for (format, why) in &written.left_out {
        // A format it also offered was taken: only what is not there is said to be left off.
        if written.offered.contains(format) || !seen.insert(format.clone()) {
            continue;
        }
        if *format == Format::Emf {
            // The words of the writer's refusal as it gave them, or the clipboard's own.
            emf = Some(match why {
                ClipboardError::Render(words) => words.clone(),
                other => other.to_string(),
            });
            continue;
        }
        let Some(name) = picture_name(format) else { continue };
        omitted.push((name, reason(&why.to_string()).into_owned()));
    }
    let emf = emf.map(|why| tl!("The EMF picture was left out: {why}").replace("{why}", &reason(&why)));
    let others = omitted.first().map(|(_, first_why)| {
        let names = omitted.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ");
        if omitted.iter().all(|(_, why)| why == first_why) {
            left_off(&names, first_why)
        } else {
            let reasons: Vec<String> = omitted.iter().map(|(name, why)| format!("{name}: {why}")).collect();
            left_off(&names, &reasons.join("; "))
        }
    });
    match (emf, others) {
        (Some(emf), Some(others)) => Some(format!("{emf}. {others}")),
        (Some(text), None) | (None, Some(text)) => Some(text),
        (None, None) => None,
    }
}

/// "Part of the picture was left off the system clipboard: PNG, SVG (why)".
fn left_off(names: &str, why: &str) -> String {
    filled(tl!("Part of the picture was left off the system clipboard: {names} ({why})"), &[("names", names), ("why", why)])
}
