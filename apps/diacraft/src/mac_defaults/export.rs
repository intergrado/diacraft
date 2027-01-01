//! The keys and values of a preference store as `defaults export` writes it, an XML property list.

use diacraft_container::xml::{self, ParseOptions};
use diacraft_container::{Work, XmlLimits};

use super::Values;

/// The keys of the export `plist`, each with its value as XML, which `defaults write` takes back.
pub(super) fn values_of(plist: &[u8]) -> Result<Values, String> {
    // The export's header names the property list's document type, which nothing reads or fetches.
    let options = ParseOptions { allow_external_doctype: true, ..ParseOptions::default() };
    let root = xml::parse_with_options(plist, &XmlLimits::default(), options, &mut Work::default())
        .map_err(|e| format!("the store's export could not be read: {e}"))?;
    let dictionary = root.child("dict").ok_or("the store's export holds no dictionary")?;
    let mut elements = dictionary.elements();
    let mut values = Values::new();
    while let Some(key) = elements.next() {
        let value = elements.next().filter(|_| key.is("key")).ok_or("the store's export is not keys and values in turn")?;
        let mut text = Vec::new();
        xml::write_element(&mut text, value).map_err(|e| format!("a value of the store could not be written: {e}"))?;
        values.insert(key.text(), String::from_utf8_lossy(&text).into_owned());
    }
    Ok(values)
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/mac_defaults/export/tests.rs"]
mod tests;
