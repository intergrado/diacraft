use std::ffi::OsString;

use super::domain_to_keep;

/// The variables of a run: `DIACRAFT_CONFIG_DIR` set to `config_dir`, or not set.
fn env_with(config_dir: Option<&'static str>) -> impl Fn(&str) -> Option<OsString> {
    move |name| config_dir.filter(|_| name == "DIACRAFT_CONFIG_DIR").map(OsString::from)
}

#[test]
fn a_run_with_settings_of_its_own_keeps_the_store_of_its_bundle() {
    for folder in ["/tmp/profile", ""] {
        assert_eq!(domain_to_keep(&env_with(Some(folder)), Some("app.diacraft")), Some("app.diacraft".to_owned()), "{folder:?}");
    }
}

#[test]
fn a_run_without_the_variable_keeps_no_store() {
    assert_eq!(domain_to_keep(&env_with(None), Some("app.diacraft")), None);
}

#[test]
fn a_program_outside_a_bundle_keeps_no_store() {
    for bundle in [None, Some("")] {
        assert_eq!(domain_to_keep(&env_with(Some("/tmp/profile")), bundle), None, "{bundle:?}");
    }
}
