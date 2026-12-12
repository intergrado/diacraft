use std::fmt::Write as _;

use diacraft_opc::{PackageWriter, WriteError};

use super::{SLIDE_H, SLIDE_W};

const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const OPC_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const DECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";
const GROUP: &str = r#"<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>"#;
const COLOR_MAP: &str = r#"<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>"#;
const USE_MASTER: &str = "<p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>";

fn write_text(out: &mut String, words: fmt::Arguments<'_>) {
    // Writing to a String is infallible; formatting introduces no write error.
    let _ = out.write_fmt(words);
}

use std::fmt;

fn types(count: usize) -> String {
    let mut xml = format!(
        r#"{DECL}<Types xmlns="{TYPES}"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="png" ContentType="image/png"/>"#,
    );
    for (name, kind) in [
        ("/ppt/presentation.xml", "presentation.main"),
        ("/ppt/presProps.xml", "presProps"),
        ("/ppt/slideMasters/slideMaster1.xml", "slideMaster"),
        ("/ppt/slideLayouts/slideLayout1.xml", "slideLayout"),
    ] {
        override_type(&mut xml, name, kind);
    }
    xml.push_str(r#"<Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/>"#);
    for n in 1..=count {
        override_type(&mut xml, &format!("/ppt/slides/slide{n}.xml"), "slide");
    }
    xml.push_str("</Types>");
    xml
}

fn override_type(out: &mut String, name: &str, kind: &str) {
    write_text(
        out,
        format_args!(r#"<Override PartName="{name}" ContentType="application/vnd.openxmlformats-officedocument.presentationml.{kind}+xml"/>"#),
    );
}

fn relationships(rows: impl IntoIterator<Item = (usize, &'static str, String)>) -> String {
    let mut xml = format!(r#"{DECL}<Relationships xmlns="{OPC_RELS}">"#);
    for (id, kind, target) in rows {
        write_text(&mut xml, format_args!(r#"<Relationship Id="rId{id}" Type="{R}/{kind}" Target="{target}"/>"#));
    }
    xml.push_str("</Relationships>");
    xml
}

fn root(name: &str) -> String {
    format!(r#"{DECL}<p:{name} xmlns:p="{P}" xmlns:a="{A}" xmlns:r="{R}""#)
}

fn presentation(count: usize) -> String {
    let mut p = root("presentation");
    p.push_str(r#"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>"#);
    for n in 1..=count {
        let id = n + 255;
        let rel = n + 1;
        write_text(&mut p, format_args!(r#"<p:sldId id="{id}" r:id="rId{rel}"/>"#));
    }
    write_text(
        &mut p,
        format_args!(r#"</p:sldIdLst><p:sldSz cx="{SLIDE_W}" cy="{SLIDE_H}"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#),
    );
    p
}

fn master() -> String {
    let root = root("sldMaster");
    format!(
        r#"{root}><p:cSld><p:spTree>{GROUP}</p:spTree></p:cSld>{COLOR_MAP}<p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst></p:sldMaster>"#,
    )
}

fn layout() -> String {
    let root = root("sldLayout");
    let placeholder = title_shape("");
    format!(r#"{root} type="blank" preserve="1"><p:cSld name="Blank"><p:spTree>{GROUP}{placeholder}</p:spTree></p:cSld>{USE_MASTER}</p:sldLayout>"#)
}

/// Keep a real, addressable title placeholder without drawing over the page image.
fn title_shape(title: &str) -> String {
    format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Slide title" hidden="1"/><p:cNvSpPr/><p:nvPr><p:ph type="title" idx="0"/></p:nvPr></p:nvSpPr>
        <p:spPr><a:xfrm><a:off x="0" y="-914400"/><a:ext cx="1" cy="1"/></a:xfrm></p:spPr>
        <p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{title}</a:t></a:r></a:p></p:txBody></p:sp>"#,
    )
}

fn theme() -> String {
    let mut xml = format!(r#"{DECL}<a:theme xmlns:a="{A}" name="DiaCraft"><a:themeElements><a:clrScheme name="DiaCraft">"#);
    for (role, color) in [
        ("dk1", "141B22"),
        ("lt1", "FFFFFF"),
        ("dk2", "324351"),
        ("lt2", "ECF0F1"),
        ("accent1", "216F80"),
        ("accent2", "8D523A"),
        ("accent3", "3D794E"),
        ("accent4", "514788"),
        ("accent5", "87631F"),
        ("accent6", "417A92"),
        ("hlink", "115FB6"),
        ("folHlink", "605087"),
    ] {
        write_text(&mut xml, format_args!(r#"<a:{role}><a:srgbClr val="{color}"/></a:{role}>"#));
    }
    xml.push_str(r#"</a:clrScheme><a:fontScheme name="DiaCraft">"#);
    for role in ["majorFont", "minorFont"] {
        write_text(&mut xml, format_args!(r#"<a:{role}><a:latin typeface="sans-serif"/><a:ea typeface=""/><a:cs typeface=""/></a:{role}>"#));
    }
    xml.push_str(r#"</a:fontScheme><a:fmtScheme name="DiaCraft"><a:fillStyleLst>"#);
    let fill = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    for _ in 0..3 {
        xml.push_str(fill);
    }
    xml.push_str("</a:fillStyleLst><a:lnStyleLst>");
    for width in [6_350, 12_700, 19_050] {
        write_text(&mut xml, format_args!(r#"<a:ln w="{width}">{fill}<a:prstDash val="solid"/></a:ln>"#));
    }
    xml.push_str("</a:lnStyleLst><a:effectStyleLst>");
    for _ in 0..3 {
        xml.push_str("<a:effectStyle><a:effectLst/></a:effectStyle>");
    }
    xml.push_str("</a:effectStyleLst><a:bgFillStyleLst>");
    for _ in 0..3 {
        xml.push_str(fill);
    }
    xml.push_str("</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>");
    xml
}

pub(super) fn start(count: usize) -> Result<PackageWriter, WriteError> {
    let mut package = PackageWriter::new(types(count).as_bytes())?;
    package.add("/_rels/.rels", relationships([(1, "officeDocument", "ppt/presentation.xml".to_owned())]).as_bytes())?;
    package.add("/ppt/presentation.xml", presentation(count).as_bytes())?;
    package.add("/ppt/presProps.xml", format!(r#"{DECL}<p:presentationPr xmlns:p="{P}"/>"#).as_bytes())?;
    let slide_rels = (1..=count).map(|n| (n + 1, "slide", format!("slides/slide{n}.xml")));
    let main_rels = [(1, "slideMaster", "slideMasters/slideMaster1.xml".to_owned()), (count + 2, "presProps", "presProps.xml".to_owned())]
        .into_iter()
        .chain(slide_rels);
    package.add("/ppt/_rels/presentation.xml.rels", relationships(main_rels).as_bytes())?;
    package.add("/ppt/slideMasters/slideMaster1.xml", master().as_bytes())?;
    package.add(
        "/ppt/slideMasters/_rels/slideMaster1.xml.rels",
        relationships([(1, "slideLayout", "../slideLayouts/slideLayout1.xml".to_owned()), (2, "theme", "../theme/theme1.xml".to_owned())]).as_bytes(),
    )?;
    package.add("/ppt/slideLayouts/slideLayout1.xml", layout().as_bytes())?;
    package.add(
        "/ppt/slideLayouts/_rels/slideLayout1.xml.rels",
        relationships([(1, "slideMaster", "../slideMasters/slideMaster1.xml".to_owned())]).as_bytes(),
    )?;
    package.add("/ppt/theme/theme1.xml", theme().as_bytes())?;
    Ok(package)
}

fn escape(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars().take(256) {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\r' | '\n' => out.push(' '),
            c if !c.is_control() && !matches!(c, '\u{fffe}' | '\u{ffff}') => out.push(c),
            _ => {}
        }
    }
    out
}

pub(super) fn slide(package: &mut PackageWriter, n: usize, title: &str, (x, y, w, h): (u64, u64, u64, u64), png: &[u8]) -> Result<(), WriteError> {
    let root = root("sld");
    let title = escape(title);
    let title_shape = title_shape(&title);
    let xml = format!(
        r#"{root}><p:cSld name="{title}"><p:spTree>{GROUP}{title_shape}
        <p:pic><p:nvPicPr><p:cNvPr id="3" name="Drawing" descr="{title}"/><p:cNvPicPr><a:picLocks noChangeAspect="1"/></p:cNvPicPr><p:nvPr/></p:nvPicPr>
        <p:blipFill><a:blip r:embed="rId2"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>
        <p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{w}" cy="{h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>
        </p:spTree></p:cSld>{USE_MASTER}</p:sld>"#,
    );
    package.add(&format!("/ppt/slides/slide{n}.xml"), xml.as_bytes())?;
    let rels = relationships([(1, "slideLayout", "../slideLayouts/slideLayout1.xml".to_owned()), (2, "image", format!("../media/image{n}.png"))]);
    package.add(&format!("/ppt/slides/_rels/slide{n}.xml.rels"), rels.as_bytes())?;
    package.add_with(&format!("/ppt/media/image{n}.png"), png, Some(false))?;
    Ok(())
}
