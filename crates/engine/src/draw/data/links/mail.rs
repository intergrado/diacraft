//! Following a mail link: each recipient and parameter is read and written again, so that the mail client gets what was checked.

use super::{Target, is_hidden, percent_decode, percent_encode};
use crate::draw::Problem;

/// The parameters of a mail link a click passes on: the subject, the body and the copies. Anything else, an attachment above all, is not passed.
const MAIL_PARAMS: [&str; 4] = ["subject", "body", "cc", "bcc"];

/// The characters of a mail link's recipient that are written as they are: **none of the marks that start or part the parameters** (`?`, `&`, `=`, `#`, `%`) and not the comma that parts the
/// recipients, which a recipient made of them would otherwise re-make a query or another recipient with.
fn recipient_safe(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~!$'()*+;:@/".contains(c)
}

/// The characters of a mail parameter's value that are written as they are: the same, with the comma (a `cc` lists recipients), and **not the question mark** (a client could take it for the
/// start of another query).
fn value_safe(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~!$'()*+,;:@/".contains(c)
}

/// A mail link: recipients, and `subject`, `body`, `cc` and `bcc` after a question mark. Each recipient and value is read as text (a percent sequence that is none, bytes that
/// are no text, a control character or an invisible mark refuse the link) and **written again** in the form this module gives, so that what reaches the mail client is exactly what was
/// checked. A parameter that is not one of the four, an `attach` or an `attachment` among them, is refused, and so is an empty one.
pub(super) fn follow_mail(address: &str, rest: &str) -> Result<Target, Problem> {
    let refuse = |why: String| Problem::failed(format!("the link's mail address {} is not followed: {why}", crate::error::shown(address)));
    if address.chars().any(is_hidden) {
        return Err(refuse(crate::said!("it holds control characters or invisible marks").to_owned()));
    }
    let (recipients, query) = match rest.split_once('?') {
        Some((to, query)) => (to, Some(query)),
        None => (rest, None),
    };
    if recipients.trim().is_empty() && query.is_none_or(|q| q.trim().is_empty()) {
        return Err(refuse(crate::said!("it names no one").to_owned()));
    }
    let text = |part: &str, what: &str| -> Result<String, Problem> {
        let decoded = percent_decode(part).ok_or_else(|| {
            refuse(format!(
                // i18n: what = recipient | parameter name | subject value | body value | cc value | bcc value
                crate::said!("its {what} has a percent sign that starts no sequence, or bytes that are no text"),
                what = what
            ))
        })?;
        if decoded.chars().any(is_hidden) {
            return Err(refuse(format!(
                // i18n: what = recipient | parameter name | subject value | body value | cc value | bcc value
                crate::said!("its {what} holds control characters or invisible marks"),
                what = what
            )));
        }
        Ok(decoded)
    };
    let mut url = String::from("mailto:");
    let mut people: Vec<String> = Vec::new();
    for person in recipients.split(',').filter(|r| !r.trim().is_empty()) {
        let read = text(person.trim(), "recipient")?;
        // A recipient that reads as nothing (`%20`) names nobody.
        if !read.trim().is_empty() {
            people.push(percent_encode(read.trim(), recipient_safe, false));
        }
    }
    url.push_str(&people.join(","));
    let mut params: Vec<String> = Vec::new();
    for part in query.into_iter().flat_map(|q| q.split('&')) {
        if part.is_empty() {
            return Err(refuse(crate::said!("it has an empty parameter").to_owned()));
        }
        let Some((name, value)) = part.split_once('=') else {
            return Err(refuse(format!(crate::said!("its parameter {name} has no value"), name = crate::error::shown(part))));
        };
        let lower = text(name, "parameter name")?.trim().to_ascii_lowercase();
        if !MAIL_PARAMS.contains(&lower.as_str()) {
            return Err(refuse(format!(
                crate::said!("its parameter {name} is not passed on: a click passes on only subject, body, cc and bcc"),
                name = crate::error::shown(&lower)
            )));
        }
        params.push(format!("{lower}={}", percent_encode(&text(value, &format!("{lower} value"))?, value_safe, false)));
    }
    if people.is_empty() && params.is_empty() {
        return Err(refuse(crate::said!("it names no one").to_owned()));
    }
    if !params.is_empty() {
        url.push('?');
        url.push_str(&params.join("&"));
    }
    Ok(Target::Mail { url })
}
