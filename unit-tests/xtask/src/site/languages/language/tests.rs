//! The tags of a language as a page and a search engine write them.

use super::hreflang_of;

#[test]
fn a_tag_is_written_as_search_engines_read_it() {
    for (code, tag) in [("da", "da"), ("pt-br", "pt-BR"), ("zh-hans", "zh-Hans"), ("zh-hans-cn", "zh-Hans-CN"), ("es-419", "es-419")] {
        assert_eq!(hreflang_of(code), tag, "{code}");
    }
}
