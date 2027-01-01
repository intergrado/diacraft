//! The spans that say a size or a face round the characters of a new shape's paragraphs.

use crate::write::splice;

/// `xml`, the paragraphs of a new shape's text, with the characters of each `text:p` inside one `text:span` of the style `style`: a span that holds spans of its own keeps their sizes, and
/// the characters round them take the size of this one. A paragraph with no characters holds one empty span of the style, so that its line is as high as one with letters. Every other element is left
/// as it is.
/// Wrapping stops once the spans add more than `most` bytes: the caller then refuses them.
pub(crate) fn wrap_paragraphs(xml: &str, text: &str, style: &str, most: usize) -> String {
    let open = format!("<{text}:p");
    let close = format!("</{text}:p>");
    let span_open = format!("<{text}:span {text}:style-name=\"{}\">", splice::escape_value(style, b'"'));
    let span_close = format!("</{text}:span>");
    let span_empty = format!("<{text}:span {text}:style-name=\"{}\"/>", splice::escape_value(style, b'"'));
    let mut out = String::with_capacity(xml.len().saturating_add(64));
    let mut rest = xml;
    let longest = xml.len().saturating_add(most);
    while let Some(at) = rest.find(&open)
        && out.len() <= longest
    {
        let (before, tail) = rest.split_at(at);
        out.push_str(before);
        let after = tail.get(open.len()..).unwrap_or_default();
        // A longer name (`text:page-...`) is no paragraph.
        if !after.starts_with(|c: char| c == '>' || c == '/' || c.is_ascii_whitespace()) {
            out.push_str(&tail[..open.len()]);
            rest = after;
            continue;
        }
        // The end of the start tag, with the quotes of its attributes honoured.
        let (mut quote, mut end) = (None, None);
        for (i, c) in after.char_indices() {
            match (quote, c) {
                (Some(q), c) if c == q => quote = None,
                (None, '"' | '\'') => quote = Some(c),
                (None, '>') => {
                    end = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            rest = tail;
            break;
        };
        let (tag, body_and_rest) = tail.split_at(open.len() + end + 1);
        if let Some(head) = tag.strip_suffix("/>") {
            out.push_str(head);
            out.push('>');
            out.push_str(&span_empty);
            out.push_str(&close);
            rest = body_and_rest;
            continue;
        }
        let Some(stop) = body_and_rest.find(&close) else {
            rest = tail;
            break;
        };
        let (body, remainder) = body_and_rest.split_at(stop);
        out.push_str(tag);
        if body.is_empty() {
            out.push_str(&span_empty);
        } else {
            out.push_str(&span_open);
            out.push_str(body);
            out.push_str(&span_close);
        }
        rest = remainder;
    }
    // What is left over (or the whole of an unbalanced markup, which is not changed from where it stops being a paragraph).
    out.push_str(rest);
    out
}
