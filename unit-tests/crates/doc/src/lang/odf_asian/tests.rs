use super::local;

#[test]
fn a_name_is_read_without_its_prefix_and_its_holder() {
    assert_eq!(local("style:text-properties/style:language-asian"), "language-asian");
    assert_eq!(local("s:country-asian"), "country-asian");
}
