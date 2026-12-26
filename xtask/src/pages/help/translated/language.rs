//! A language of `i18n/languages.toml`, as the help and the website ask for it.

use std::fs;
use std::io::Read as _;
use std::path::Path;

/// The list of languages.
const LANGUAGES: &str = "i18n/languages.toml";

/// The most bytes of the list that are read.
const MOST_LIST: u64 = 64 * 1024;

/// A language of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Language {
    /// The code, which names the language's folders (`pt-br`).
    pub code: String,
    /// The tag a page and a search engine are given (`pt-BR`).
    pub tag: String,
    /// `help = "translated"`: Help has every topic in the language.
    pub help: bool,
    /// `site = "published"`: the website has pages in the language.
    pub published: bool,
}

impl Language {
    /// The languages of the list of the repository at `root`, in the order of their codes; none when it has no list.
    pub fn all(root: &Path) -> Result<Vec<Language>, String> {
        let path = root.join(LANGUAGES);
        let file = match fs::File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("{LANGUAGES}: {e}")),
        };
        let mut text = String::new();
        file.take(MOST_LIST + 1).read_to_string(&mut text).map_err(|e| format!("{LANGUAGES}: {e}"))?;
        if text.len() as u64 > MOST_LIST {
            return Err(format!("{LANGUAGES}: over {MOST_LIST} bytes"));
        }
        let table: toml::Table = text.parse().map_err(|e| format!("{LANGUAGES}: {e}"))?;
        Ok(table
            .iter()
            .map(|(code, value)| {
                let says = |key: &str| value.get(key).and_then(toml::Value::as_str).unwrap_or_default();
                Language { code: code.clone(), tag: hreflang_of(code), help: says("help") == "translated", published: says("site") == "published" }
            })
            .collect())
    }
}

/// The tag of `code` as `hreflang` writes it: the language in small letters, a script with a capital (`zh-Hans`), a region in capitals (`pt-BR`).
pub fn hreflang_of(code: &str) -> String {
    let mut parts = code.split('-');
    let mut tag = parts.next().unwrap_or_default().to_ascii_lowercase();
    for part in parts {
        tag.push('-');
        match part.len() {
            2 => tag.push_str(&part.to_ascii_uppercase()),
            4 => {
                let mut letters = part.chars();
                tag.extend(letters.next().map(|first| first.to_ascii_uppercase()));
                tag.push_str(&letters.as_str().to_ascii_lowercase());
            }
            _ => tag.push_str(&part.to_ascii_lowercase()),
        }
    }
    tag
}
