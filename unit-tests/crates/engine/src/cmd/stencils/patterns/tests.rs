use diacraft_doc::MAX_MASTERS;

use super::*;

/// A session whose drawing holds `count` empty fill patterns.
fn with_patterns(count: usize) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s.edit("patterns", |doc| {
        for n in 0..count {
            let id = u32::try_from(n).unwrap() + 1;
            let name: Arc<str> = Arc::from(format!("P{n}"));
            doc.add_master(Master { id, name: Some(Arc::clone(&name)), name_u: Some(name), pattern_flags: Some(4), ..Master::default() }).unwrap();
        }
        Ok(())
    })
    .unwrap();
    s
}

#[test]
fn the_list_gives_as_many_patterns_as_its_limit_and_says_how_many_there_are() {
    let mut s = with_patterns(MAX_LISTED_PATTERNS + 1);
    let listed = s.execute("pattern.list", &json!({})).unwrap();
    assert_eq!(listed["patterns"].as_array().unwrap().len(), MAX_LISTED_PATTERNS);
    assert_eq!(listed["total"], json!(MAX_LISTED_PATTERNS + 1));
    let mut s = with_patterns(MAX_LISTED_PATTERNS);
    assert_eq!(s.execute("pattern.list", &json!({})).unwrap()["patterns"].as_array().unwrap().len(), MAX_LISTED_PATTERNS);
    const { assert!(MAX_LISTED_PATTERNS < MAX_MASTERS) };
}

#[test]
fn what_a_call_leaves_out_stays_but_the_mode_of_another_kind() {
    let held = Pattern::of_flags(4 | 0x2000 | 0x4000).unwrap();
    let asked =
        |kind, mode, scaled| Asked { kind, mode, scaled }.over(Some(held), "pattern.properties").map(|p| (p.word(), p.mode_word(), p.is_scaled()));
    assert_eq!(asked(None, None, Some(false)).unwrap(), ("fill", "stretched", false));
    assert_eq!(asked(None, Some("Centered"), None).unwrap(), ("fill", "centered", true));
    assert_eq!(asked(Some("LINE"), None, None).unwrap(), ("line", "bent", true));
    assert_eq!(asked(Some("line_end"), Some("upright"), None).unwrap(), ("line_end", "upright", true));
    assert!(asked(Some("line"), Some("stretched"), None).is_err());
}
