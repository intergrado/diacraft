use std::sync::Arc;

use super::super::{state_black_letters, state_no_wrap};
use super::*;
use crate::limits::Limits;
use crate::ns::{OFFICE, STYLE};
use crate::write::WriteWork;

/// What 0.3.0 said in the default graphic style of a new drawing.
const OF_0_3_0: &str = r#"<style:paragraph-properties fo:text-align="center"/><style:text-properties fo:language="en" fo:country="US"/>"#;
/// The two statements.
const BLACK: &str = r##"fo:color="#000000""##;
const NO_WRAP: &str = r#"fo:wrap-option="no-wrap""#;

/// A flat drawing whose common styles are `styles`, the prefix `fo` being declared on the root as `fo` says.
fn flat(styles: &str, fo: &str) -> String {
    format!(
        "<office:document xmlns:office=\"{OFFICE}\" xmlns:style=\"{STYLE}\" {fo} office:mimetype=\"application/vnd.oasis.opendocument.graphics\" office:version=\"1.3\"><office:styles>{styles}</office:styles><office:body><office:drawing/></office:body></office:document>"
    )
}

fn usual_fo() -> String {
    format!("xmlns:fo=\"{FO}\"")
}

/// The first style of a drawing, as the drawing holds it.
fn held(drawing: &str) -> Arc<RawElement> {
    let (doc, _) = crate::read(drawing.as_bytes(), &Limits::default()).unwrap();
    let styles = &doc.ext.get().unwrap().odf.styles;
    Arc::clone(&styles.iter().find(|style| style.family.starts_with("common:") && style.name.is_empty()).unwrap().element)
}

/// The default style of `family` with these children.
fn style_of(family: &str, children: &str) -> String {
    format!("<style:default-style style:family=\"{family}\">{children}</style:default-style>")
}

fn graphic(children: &str) -> Arc<RawElement> {
    held(&flat(&style_of("graphic", children), &usual_fo()))
}

/// Whether the style with the children `found` is the one with the children `kept` and the statements of a save.
fn is_stated(kept: &str, found: &str) -> bool {
    is_default_style_as_stated(&graphic(kept), &graphic(found))
}

/// The drawing after a save stated in it what `statements` name.
fn after_a_save(drawing: &str, statements: &[Statement]) -> String {
    let mut bytes = drawing.as_bytes().to_vec();
    for statement in statements {
        let state = match statement {
            Statement::NoWrap => state_no_wrap,
            Statement::BlackLetters => state_black_letters,
        };
        if let Some(now) = state(&bytes, &Limits::default(), &mut WriteWork::default()).unwrap() {
            bytes = now;
        }
    }
    String::from_utf8(bytes).unwrap()
}

/// What the writer makes of a style is what the rule knows, in every form that it has.
#[test]
fn what_a_save_states_is_no_difference() {
    let both = [Statement::NoWrap, Statement::BlackLetters];
    let graphics = r#"<style:graphic-properties fo:clip="none"/>"#;
    let forms = [
        OF_0_3_0.to_owned(),
        format!("{graphics}{OF_0_3_0}"),
        format!("{graphics}{graphics}{OF_0_3_0}<style:text-properties fo:hyphenate=\"false\"/>"),
        "<style:graphic-properties/><style:text-properties/>".to_owned(),
        r#"<style:graphic-properties><style:columns/></style:graphic-properties><style:text-properties style:use-window-font-color="false"/>"#
            .to_owned(),
        "<style:paragraph-properties/>".to_owned(),
        String::new(),
    ];
    let other = "xmlns:fo=\"urn:example:another\"".to_owned();
    for fo in [usual_fo(), String::new(), other] {
        for form in &forms {
            // (The prefix of what the style says stands for nothing where it is not declared.)
            let form = if fo == usual_fo() { form.clone() } else { form.replace("fo:", "style:") };
            let before = flat(&style_of("graphic", &form), &fo);
            for statements in [&both[..1], &both[1..], &both[..]] {
                let after = after_a_save(&before, statements);
                let (kept, found) = (held(&before), held(&after));
                let black = statements.contains(&Statement::BlackLetters);
                assert!(!black || (after != before && kept != found), "{fo} {form}: the save states the colour");
                assert!(kept == found || is_default_style_as_stated(&kept, &found), "{fo} {form}: {after}");
                assert!(kept == found || !is_default_style_as_stated(&found, &kept), "{fo} {form}: what the style said is gone");
            }
        }
    }
}

/// Beside one statement, or both, nothing else may have changed.
#[test]
fn a_change_beside_the_statement_is_a_difference() {
    let now = OF_0_3_0.replace("\"US\"", &format!("\"US\" {BLACK}"));
    assert!(is_stated(OF_0_3_0, &now));
    assert!(is_stated(OF_0_3_0, &format!("<style:graphic-properties {NO_WRAP}/>{now}")));
    let changed = [
        ("another attribute", now.replace(BLACK, &format!("{BLACK} fo:hyphenate=\"false\""))),
        ("another attribute first", now.replace(BLACK, &format!("fo:hyphenate=\"false\" {BLACK}"))),
        ("another value", now.replace("\"US\"", "\"GB\"")),
        ("a missing attribute", now.replace(" fo:country=\"US\"", "")),
        ("a value of other properties", now.replace("center", "start")),
        ("a missing child", now.replace(r#"<style:paragraph-properties fo:text-align="center"/>"#, "")),
        ("a missing child at the end", format!("<style:text-properties {BLACK}/>")),
        ("another child", format!("{now}<style:drawing-page-properties/>")),
        ("a child of the properties", now.replace(&format!("{BLACK}/>"), &format!("{BLACK}><style:tab-stops/></style:text-properties>"))),
        ("the colour twice", format!("{now}<style:text-properties {BLACK}/>")),
        ("children in another order", {
            let (first, second) = now.split_once("/>").unwrap();
            format!("{second}{first}/>")
        }),
    ];
    for (what, found) in changed {
        assert_ne!(found, now, "{what}: the case is made");
        assert!(!is_stated(OF_0_3_0, &found), "{what}: {found}");
    }
    assert!(!is_stated(OF_0_3_0, r#"<style:paragraph-properties fo:text-align="center"/>"#), "the properties are gone");
}

/// Only the two values that a save writes, each in the properties of its kind and in the first of them.
#[test]
fn another_value_or_another_place_is_a_difference() {
    let letters = |more: &str| OF_0_3_0.replace("\"US\"", &format!("\"US\" {more}"));
    for more in [
        r##"fo:color="#000001""##,
        r##"fo:color="#FF0000""##,
        r#"fo:color="""#,
        r##"fo:background-color="#000000""##,
        r##"style:color="#000000""##,
        NO_WRAP,
        r#"style:use-window-font-color="true""#,
        r##"xmlns:fo2="urn:example:another" fo2:color="#000000""##,
        r##"xmlns:fo="urn:example:another" fo:color="#000000""##,
    ] {
        assert!(!is_stated(OF_0_3_0, &letters(more)), "{more}");
    }
    for more in
        [r#"<style:graphic-properties fo:wrap-option="wrap"/>"#, &format!("<style:graphic-properties {BLACK}/>"), "<style:graphic-properties/>"]
    {
        assert!(!is_stated(OF_0_3_0, &format!("{more}{OF_0_3_0}")), "{more}");
    }
    let two = "<style:text-properties/><style:text-properties/>";
    assert!(is_stated(two, &format!("<style:text-properties {BLACK}/><style:text-properties/>")));
    assert!(!is_stated(two, &format!("<style:text-properties/><style:text-properties {BLACK}/>")), "the second of its kind");
    assert!(!is_stated(two, &format!("<style:text-properties {BLACK}/>{two}")), "properties of their own beside others");
}

/// A style that says a colour, the window's colour or a wrap option is given none, so a changed one is a difference.
#[test]
fn a_style_that_speaks_for_itself_is_given_nothing() {
    for said in [r##"fo:color="#FF0000""##, r#"style:use-window-font-color="true""#] {
        let kept = format!("<style:text-properties {said}/>");
        for found in [format!("<style:text-properties {BLACK}/>"), format!("<style:text-properties {BLACK}/>{kept}")] {
            assert!(!is_stated(&kept, &found), "{kept} {found}");
        }
        let second = format!("<style:text-properties/>{kept}");
        assert!(!is_stated(&second, &format!("<style:text-properties {BLACK}/>{kept}")), "{second}");
    }
    let window = r#"style:use-window-font-color="true""#;
    assert!(!is_stated(&format!("<style:text-properties {window}/>"), &format!("<style:text-properties {window} {BLACK}/>")));
    let wraps = r#"<style:graphic-properties fo:wrap-option="wrap"/>"#;
    assert!(!is_stated(wraps, &format!("<style:graphic-properties {NO_WRAP}/>")));
    assert!(is_stated(wraps, &format!("<style:text-properties {BLACK}/>{wraps}")), "the letters are another thing");
}

/// The default style of the graphics alone is given one.
#[test]
fn another_style_is_given_nothing() {
    let now = format!("<style:text-properties {BLACK}/>");
    let kept = "<style:text-properties/>";
    for family in ["paragraph", "drawing-page", "table-cell"] {
        let style = |children: &str| held(&flat(&style_of(family, children), &usual_fo()));
        assert!(!is_default_style_as_stated(&style(kept), &style(&now)), "{family}");
    }
    let (kept, found) = (graphic(kept), graphic(&now));
    assert!(is_default_style_as_stated(&kept, &found));
    let renamed = |style: &RawElement| RawElement { name: Arc::from("style:style"), ..style.clone() };
    assert!(!is_default_style_as_stated(&renamed(&kept), &renamed(&found)), "a style with a name");
    assert!(!is_default_style_as_stated(&kept, &renamed(&found)), "another element");
    let mut more = (*found).clone();
    more.attrs.push("style:display-name", "x");
    assert!(!is_default_style_as_stated(&kept, &more), "an attribute of the style");
}
