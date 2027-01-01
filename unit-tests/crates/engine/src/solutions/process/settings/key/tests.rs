use super::super::entry::made_of;
use super::super::fixtures::{element, topic};
use super::*;

fn stamped(text: &str) -> String {
    stamp(&element(text)).text()
}

#[test]
fn a_key_is_sixteen_digits_in_lower_case_and_equal_content_has_one_key() {
    let key = stamp(&made_of(&topic("pay"))).text();
    assert!(key.len() == 16 && key.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)), "{key}");
    assert_eq!(key, stamp(&made_of(&topic("pay"))).text());
    assert_ne!(key, stamp(&made_of(&topic("pay "))).text());
}

/// A key is in people's files, and a later build has to give equal content the same one.
#[test]
fn the_key_of_a_content_does_not_change_between_builds() {
    let mut digest = Digest::new("bpmn_settings");
    digest.text("<").text("entry").bytes(&1_u64.to_le_bytes()).text("a").text("1");
    digest.text("<").text("b").bytes(&0_u64.to_le_bytes()).text("t").text("x").text("/");
    digest.text("c").text("y").text("p").text("go").text("now").text("/");
    assert_eq!(stamped(r#"<entry a="1"><b>x</b><!--y--><?go now?></entry>"#), digest.finish().text());
}

#[test]
fn the_key_itself_is_no_part_of_the_content_and_all_else_is() {
    let plain = stamped(r#"<entry><part of="loop"/></entry>"#);
    assert_eq!(stamped(r#"<entry key="abc"><part of="loop"/></entry>"#), plain);
    for other in [
        r#"<entry later="1"><part of="loop"/></entry>"#,
        r#"<entry><part of="loop" key="abc"/></entry>"#,
        r#"<entry><part of="loop"/><names/></entry>"#,
        r#"<entry><part of="loop"><names/></part></entry>"#,
        r#"<entry><part of="loop">t</part></entry>"#,
        r#"<entry><part of="loop"><!--t--></part></entry>"#,
    ] {
        assert_ne!(stamped(other), plain, "{other}");
    }
}

#[test]
fn the_first_of_a_stamp_has_the_stamp_alone_and_the_others_a_number() {
    let stamp = "0123456789abcdef";
    assert_eq!([1, 2, 3, 40].map(|place| nth(stamp, place).split_off(stamp.len())), ["", "-2", "-3", "-40"]);
    assert!(nth(stamp, 2).starts_with(stamp));
    assert!(nth(&"f".repeat(16), usize::MAX).chars().count() <= 40, "every key can be read again");
}
