//! A Spanish or German region whose own language pack is installed is checked by it, and every other tag as before. The downloads carry a pack for each country.

use std::fs;
use std::path::PathBuf;

use diacraft_proof::{Load, Options, Source, Sources, State};

use crate::shipped::{folder, locales};
use crate::support::{all, check, found, held, tag, write_pack};

/// The Spanish and German packs of the table.
fn spanish_and_german() -> Vec<&'static str> {
    locales().into_iter().filter(|locale| matches!(locale.split('-').next(), Some("es" | "de"))).collect()
}

/// The one word of the pack `locale`.
fn own_word(locale: &str) -> String {
    format!("zq{}", locale.replace('-', ""))
}

/// A folder of the packs `locales`, each with its own word.
fn packs(name: &str, locales: &[&str]) -> PathBuf {
    let shipped = folder(name);
    for locale in locales {
        write_pack(&shipped, locale, &[&own_word(locale)]);
    }
    shipped
}

#[test]
fn each_spanish_and_german_pack_checks_its_own_tag() {
    let _held = held();
    let sources = Sources::new(Load::Now);
    sources.set_folders(None, Some(packs("own-words", &spanish_and_german())));
    let unread: Vec<&str> = spanish_and_german()
        .into_iter()
        .filter(|locale| {
            let text = format!("{} zqnowhere", own_word(locale));
            found(&check(&sources, &text, &all(&text, locale), &Options::default())) != ["zqnowhere"]
        })
        .collect();
    assert_eq!(unread, Vec::<&str>::new(), "checked by another region's list");
    sources.set_folders(None, None);
}

#[test]
fn what_is_known_without_reading_names_the_regions_own_pack() {
    let _held = held();
    let shipped = packs("known", &["es-bo", "es-cl"]);
    let sources = Sources::new(Load::Now);
    sources.set_folders(None, Some(shipped.clone()));
    let available = sources.available();
    assert_eq!(sources.known_among(&tag("es-CL"), &available), Some(Source::Shipped(shipped.join("es-cl"))));
    // A region with no pack of its own is served by another of the Spanishes of the Americas, as before.
    assert_eq!(sources.known_among(&tag("es-AR"), &available), Some(Source::Shipped(shipped.join("es-bo"))));
    sources.set_folders(None, None);
}

#[test]
fn a_regions_own_dictionary_that_cannot_be_read_is_said_to_be_unreadable() {
    let _held = held();
    let shipped = packs("unreadable", &["es-us", "es-ar"]);
    fs::write(shipped.join("es-ar").join("spelling.aff"), "SET SHIFT_JIS\n").expect("aff");
    let sources = Sources::new(Load::Now);
    sources.set_folders(None, Some(shipped));
    let state = sources.load_now(&tag("es-AR"));
    assert!(matches!(&state, State::Unreadable(reason) if reason.contains("encoding")), "{state:?}");
    // Another region reads the list of Latin America.
    let other = sources.load_now(&tag("es-CL"));
    assert!(matches!(&other, State::Ready(Source::Shipped(_))), "{other:?}");
    sources.set_folders(None, None);
}
