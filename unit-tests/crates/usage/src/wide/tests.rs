use super::*;

#[test]
fn a_line_is_broken_between_two_wide_characters_only_where_no_mark_forbids_it() {
    assert!(may_break('図', '形'));
    assert!(may_break('。', '図'), "a full stop may end a line");
    assert!(may_break('図', '「'), "an opening mark may begin a line");
    for closing in ['。', '、', '」', '）', '：', 'っ', 'ー'] {
        assert!(!may_break('図', closing), "a line does not begin with {closing}");
    }
    for opening in ['「', '（', '【'] {
        assert!(!may_break(opening, '図'), "a line does not end with {opening}");
    }
    assert!(!may_break('a', '図') && !may_break('図', 'a') && !may_break('a', 'b') && !may_break('図', ')'), "both must be wide");
}
