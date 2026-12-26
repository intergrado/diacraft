//! A page of a language of the website is held to the rules of the English page it is made from.

/// The page of the website that `path` (from the repository's root) is a version of, when `path` is in a language's folder: `site/features.html` for the
/// page of that name in `site/<code>/`. A language's folder is named by its code: two or three small letters, then subtags of two to eight small letters or digits.
pub fn english_page(path: &str) -> Option<String> {
    let (folder, rest) = path.strip_prefix("site/")?.split_once('/')?;
    let mut parts = folder.split('-');
    let language = parts.next().unwrap_or_default();
    let code = (2..=3).contains(&language.len())
        && language.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|part| (2..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
    code.then(|| format!("site/{rest}"))
}
