//! Whose a namespace is, in words that a person reads. No list of programs is kept: the name is made from the namespace itself.

use std::borrow::Cow;

use crate::text::shown;

/// The words for no namespace.
pub(super) const NO_NAMESPACE: &str = "no namespace";

/// The most characters of a name.
const MOST_CHARS: usize = 120;

/// The name of the program that `namespace` belongs to: the host of a web address without `www.`, the word after `urn:`, else the whole namespace. It is cut at 120 characters, with control
/// characters and marks that turn the writing direction shown as codes.
#[must_use]
pub fn said_name(namespace: &str) -> String {
    if namespace.is_empty() {
        return NO_NAMESPACE.to_owned();
    }
    match web_host(namespace) {
        Some(host) => shown(&host, MOST_CHARS),
        None => shown(urn_word(namespace).unwrap_or(&without_user(namespace)), MOST_CHARS),
    }
}

/// `address` without what stands before the `@` of its authority: a name and perhaps a password, which nobody is shown. A text that is no `scheme://` address stays as it is.
pub(crate) fn without_user(address: &str) -> Cow<'_, str> {
    let Some((scheme, rest)) = address.split_once("://") else { return Cow::Borrowed(address) };
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at_checked(end).unwrap_or((rest, ""));
    match authority.rsplit_once('@') {
        Some((_, host)) => Cow::Owned(format!("{scheme}://{host}{tail}")),
        None => Cow::Borrowed(address),
    }
}

/// The host of a web address, in lower case, without its port, the name of a person and `www.`: `None` for any other text.
fn web_host(address: &str) -> Option<String> {
    let rest = after(address, "http://").or_else(|| after(address, "https://"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    // An address of version 6 stands in brackets, which hold its colons.
    let end = match host.strip_prefix('[') {
        Some(inner) => inner.find(']').map(|at| at.saturating_add(2)),
        None => host.find(':'),
    };
    let host = end.and_then(|end| host.get(..end)).unwrap_or(host).to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    (!host.is_empty()).then(|| host.to_owned())
}

/// The word after `urn:`.
fn urn_word(namespace: &str) -> Option<&str> {
    after(namespace, "urn:")?.split(':').next().filter(|word| !word.is_empty())
}

/// What follows `start` in `text`, which may write it in any case.
fn after<'a>(text: &'a str, start: &str) -> Option<&'a str> {
    let (head, rest) = text.split_at_checked(start.len())?;
    head.eq_ignore_ascii_case(start).then_some(rest)
}
