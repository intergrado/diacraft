//! The help file of one language for the browser: every topic translated already, as Help Markdown, in one packed file as the English one.

use crate::Bundle;
use crate::catalog::pack;
use crate::write::write_topic;

/// The entry of a language's help file that is no topic: the ids of the topics that are still English, one to a line. An id of a topic cannot have a `_`.
pub const STILL_ENGLISH: &str = "_english";

/// Every topic of `bundle` in `locale` (a topic with no catalog there as it is written), each with its header, and the [`STILL_ENGLISH`] entry, packed
/// ([`pack`]). A translated topic carries the English title and keywords beside its own, so that an English word finds it.
pub fn web_pack(bundle: &Bundle, locale: &str) -> String {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut english: Vec<String> = Vec::new();
    for id in bundle.ids() {
        let Some(topic) = bundle.topic(id) else { continue };
        let text = match bundle.catalog(locale, id).and_then(|_| bundle.translated(id, locale)) {
            Some(translated) => write_topic(&translated, Some(topic)),
            None => {
                english.push(id.to_owned());
                write_topic(topic, None)
            }
        };
        entries.push((id.to_owned(), text));
    }
    entries.push((STILL_ENGLISH.to_owned(), english.join("\n")));
    let listed: Vec<(&str, &str)> = entries.iter().map(|(id, text)| (id.as_str(), text.as_str())).collect();
    pack(&listed)
}
