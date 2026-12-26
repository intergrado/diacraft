use super::*;
use crate::lang::parse;

fn cased(text: &str) -> bool {
    has_letter_case(&parse(text).expect("a tag"))
}

#[test]
fn latin_greek_cyrillic_and_armenian_have_capitals_and_the_scripts_of_one_form_have_none() {
    for tag in ["en-US", "de", "el-GR", "ru-RU", "sr-Latn-RS", "hy-AM", "tr", "vi-VN", "ff-Adlm", "uz"] {
        assert!(cased(tag), "{tag}");
    }
    for tag in ["ja-JP", "zh-CN", "ko", "ar-SA", "he-IL", "hi-IN", "th-TH", "ka-GE", "am-ET", "uz-Arab", "pa-IN"] {
        assert!(!cased(tag), "{tag}");
    }
    assert!(cased("qaa"), "a language with no likely script: its letters say");
}
