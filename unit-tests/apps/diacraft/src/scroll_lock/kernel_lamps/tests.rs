//! The lamps of Scroll Lock in a folder made as the kernel makes its own. No test reads the machine's.

use std::path::PathBuf;

use super::*;

/// A folder of lamps of the test's own, gone when it is dropped.
struct Lamps(PathBuf);

/// A lamp's name and what its file `brightness` holds; `None`: it has no such file.
type Lamp = (&'static str, Option<&'static str>);

impl Lamps {
    fn new(what: &str, lamps: &[Lamp]) -> Lamps {
        let dir = std::env::temp_dir().join(format!("diacraft-lamps-{what}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (name, brightness) in lamps {
            let lamp = dir.join(name);
            fs::create_dir_all(&lamp).unwrap();
            if let Some(brightness) = brightness {
                fs::write(lamp.join("brightness"), brightness).unwrap();
            }
        }
        Lamps(dir)
    }
}

impl Drop for Lamps {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

#[test]
fn a_lamp_that_is_lit_on_any_keyboard_means_on() {
    let cases: [(&str, &[Lamp], Option<bool>); 9] = [
        ("dark", &[("input3::scrolllock", Some("0\n"))], Some(false)),
        ("lit", &[("input3::scrolllock", Some("1\n"))], Some(true)),
        ("bright", &[("input3::scrolllock", Some("255\n"))], Some(true)),
        ("second", &[("input3::scrolllock", Some("0\n")), ("input7::scrolllock", Some("1\n")), ("input9::scrolllock", Some("0\n"))], Some(true)),
        ("others", &[("input3::capslock", Some("1\n")), ("input3::numlock", Some("1\n")), ("input3::scrolllock", Some("0\n"))], Some(false)),
        ("no-such-lamp", &[("input3::capslock", Some("1\n")), ("tpacpi::kbd_backlight", Some("2\n"))], None),
        ("one-gone", &[("input3::scrolllock", None), ("input7::scrolllock", Some("1\n"))], Some(true)),
        ("all-gone", &[("input3::scrolllock", None)], None),
        ("no-number", &[("input3::scrolllock", Some("on\n")), ("input7::scrolllock", Some("")), ("input9::scrolllock", Some("-1"))], None),
    ];
    for (what, lamps, lit) in cases {
        assert_eq!(any_lit(&Lamps::new(what, lamps).0), lit, "{what}");
    }
}

/// Another system than Linux, and a sandbox that hides the folder.
#[test]
fn with_no_folder_of_lamps_nothing_is_known() {
    let lamps = Lamps::new("none", &[]);
    assert_eq!(any_lit(&lamps.0), None);
    assert_eq!(any_lit(&lamps.0.join("leds")), None);
}
