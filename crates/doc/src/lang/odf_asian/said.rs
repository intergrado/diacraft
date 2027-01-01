//! What the Asian triplet of one style says.

use std::sync::Arc;

use super::local;
use crate::{RawElement, RawNode};

/// The languages that an Asian triplet may name here.
const ASIAN: [&str; 3] = ["ja", "zh", "ko"];

/// The Asian triplet of one style, where it states a language.
#[derive(Default)]
pub(super) struct Said<'a> {
    language: Option<&'a str>,
    script: Option<&'a str>,
    country: Option<&'a str>,
    tag: Option<&'a str>,
}

impl<'a> Said<'a> {
    /// What the text properties of the style element `element` say, `None` where they name no language.
    pub(super) fn of_element(element: &'a Arc<RawElement>) -> Option<Said<'a>> {
        let properties = element.children.iter().filter_map(|node| match node {
            RawNode::Element(child) if local(&child.name) == "text-properties" => Some(child),
            _ => None,
        });
        Said::of(properties.flat_map(|child| child.attrs.iter()))
    }

    /// The triplet among the attributes `attrs`, `None` where they name no language.
    pub(super) fn of(attrs: impl Iterator<Item = (&'a str, &'a str)>) -> Option<Said<'a>> {
        let mut said = Said::default();
        for (name, value) in attrs {
            match local(name) {
                "language-asian" => said.language = Some(value),
                "script-asian" => said.script = Some(value),
                "country-asian" => said.country = Some(value),
                "rfc-language-tag-asian" => said.tag = Some(value),
                _ => {}
            }
        }
        (said.language.is_some() || said.tag.is_some()).then_some(said)
    }

    /// The language as a tag, `None` for one that is not Japanese, Chinese or Korean: `zxx` and `none` say that there is none.
    pub(super) fn language(&self) -> Option<String> {
        let tag = match (self.tag, self.language) {
            (Some(tag), _) => crate::lang::parse(tag).ok()?,
            (None, Some(language)) => {
                let parts = [self.script, self.country].into_iter().flatten().filter(|part| !part.eq_ignore_ascii_case("none"));
                let joined = parts.fold(language.to_owned(), |mut joined, part| {
                    joined.push('-');
                    joined.push_str(part);
                    joined
                });
                crate::lang::parse(&joined).ok()?
            }
            (None, None) => return None,
        };
        ASIAN.contains(&tag.primary()).then(|| tag.as_str().to_owned())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/lang/odf_asian/said/tests.rs"]
mod tests;
