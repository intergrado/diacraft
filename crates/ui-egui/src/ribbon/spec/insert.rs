//! The Insert tab.

use diacraft_i18n::{n_, nc_};

use super::{Body, Ctl, NONE, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::Base;

const NEW_PAGE_ITEMS: &[Ctl] = &[
    c("BlankPageInsert", i(Base::Page).with(PLUS)).l(n_!("Blank Page")).cmd("page.add"),
    // Opens Page Setup on a new background page's draft; its OK adds the page.
    c("BackgroundPageInsert", i(Base::Page))
        .k("B")
        .l(n_!("Background Page..."))
        .cmd_with("window.pageSetup", r#"{"tab":"Page Properties","new":"background"}"#),
    c("DuplicateThisPage", i(Base::Pages)).k("D").l(n_!("Duplicate This Page")).cmd("page.duplicate"),
];
const PICTURE_ITEMS: &[Ctl] = &[
    c("PictureInsertFromFile", i(Base::Picture)).k("P").l(n_!("Pictures")).cmd("window.insertPicture"),
    c("InsertM365Picture", i(Base::Picture)).k("S").l(n_!("Stock Images")),
    c("ClipArtInsertDialog", i(Base::Picture)).k("O").l(n_!("Online Pictures")),
];
/// The rows of the Symbol menu: the symbols a drawing's text most often wants (`insert/symbol.rs`, ours: the map names the gallery and not what is in it), each sending `window.symbol`, and More Symbols.
const SYMBOL_ITEMS: &[Ctl] = &[
    c("SymbolCopyright", i(Base::Symbol)).g(n_!("\u{a9} Copyright")).cmd_with("window.symbol", r#"{"text":"\u00a9"}"#),
    c("SymbolRegistered", i(Base::Symbol)).g(n_!("\u{ae} Registered")).cmd_with("window.symbol", r#"{"text":"\u00ae"}"#),
    c("SymbolTrademark", i(Base::Symbol)).g(n_!("\u{2122} Trademark")).cmd_with("window.symbol", r#"{"text":"\u2122"}"#),
    c("SymbolDegree", i(Base::Symbol)).g(n_!("\u{b0} Degree")).cmd_with("window.symbol", r#"{"text":"\u00b0"}"#),
    c("SymbolPlusMinus", i(Base::Symbol)).g(n_!("\u{b1} Plus-Minus")).cmd_with("window.symbol", r#"{"text":"\u00b1"}"#),
    c("SymbolMultiply", i(Base::Symbol)).g(n_!("\u{d7} Multiplication")).cmd_with("window.symbol", r#"{"text":"\u00d7"}"#),
    c("SymbolDivide", i(Base::Symbol)).g(n_!("\u{f7} Division")).cmd_with("window.symbol", r#"{"text":"\u00f7"}"#),
    c("SymbolEuro", i(Base::Symbol)).g(n_!("\u{20ac} Euro")).cmd_with("window.symbol", r#"{"text":"\u20ac"}"#),
    c("SymbolPound", i(Base::Symbol)).g(n_!("\u{a3} Pound")).cmd_with("window.symbol", r#"{"text":"\u00a3"}"#),
    c("SymbolYen", i(Base::Symbol)).g(n_!("\u{a5} Yen")).cmd_with("window.symbol", r#"{"text":"\u00a5"}"#),
    c("SymbolSection", i(Base::Symbol)).g(n_!("\u{a7} Section")).cmd_with("window.symbol", r#"{"text":"\u00a7"}"#),
    c("SymbolBullet", i(Base::Symbol)).g(n_!("\u{2022} Bullet")).cmd_with("window.symbol", r#"{"text":"\u2022"}"#),
    c("SymbolEllipsis", i(Base::Symbol)).g(n_!("\u{2026} Ellipsis")).cmd_with("window.symbol", r#"{"text":"\u2026"}"#),
    c("SymbolOmega", i(Base::Symbol)).g(n_!("\u{3a9} Omega")).cmd_with("window.symbol", r#"{"text":"\u03a9"}"#),
    c("SymbolAlmostEqual", i(Base::Symbol)).g(n_!("\u{2248} Almost Equal")).cmd_with("window.symbol", r#"{"text":"\u2248"}"#),
    c("SymbolsDialog", i(Base::Symbol)).g(n_!("More Symbols")).cmd("window.symbols"),
];
/// Draw Horizontal Text Box and Vertical Text Box: the Insert tab's button lists them, and so does the mini toolbar's Drawing Tools.
pub(super) const TEXT_BOX_HORIZONTAL: Ctl = c("TextBoxInsertHorizontal", i(Base::TextBlock)).l(n_!("Draw Horizontal Text Box")).cmd("tool.text");
pub(super) const TEXT_BOX_VERTICAL: Ctl = c("TextBoxInsertVertical", i(Base::TextBlock)).k("V").l(n_!("Vertical Text Box")).cmd("tool.vertical_text");
const TEXT_BOX_ITEMS: &[Ctl] = &[TEXT_BOX_HORIZONTAL, TEXT_BOX_VERTICAL];

pub(super) static INSERT: Tab = Tab {
    id: "TabInsert",
    // i18n: The name of the tab whose controls put things into the drawing.
    label: nc_!("ribbon.tab", "Insert"),
    key: "N",
    groups: &[
        g(
            "GroupInsertPages",
            n_!("Pages"),
            true,
            i(Base::Page),
            &[Slot::Big(c("BlankPageInsertMenu", i(Base::Page).with(PLUS)).k("N1").l(n_!("New Page")).split(NEW_PAGE_ITEMS).cmd("page.add"))],
        )
        .k("ZP"),
        g(
            "GroupInsertIllustrations",
            n_!("Illustrations"),
            true,
            i(Base::Picture),
            &[
                Slot::Big(c("FlyoutAnchorInsertPictures", i(Base::Picture)).k("P").l(n_!("Pictures")).menu(PICTURE_ITEMS)),
                Slot::Big(c("IconInsertFromFile", i(Base::Star)).k("NS").l(n_!("Icons"))),
                Slot::Big(c("ChartInsert", i(Base::Chart)).k("C").l(n_!("Chart"))),
                Slot::Big(c("CadDrawing", i(Base::Ruler)).k("D").l(n_!("CAD Drawing"))),
            ],
        )
        .k("ZI"),
        g(
            "GroupDiagramParts",
            n_!("Diagram Parts"),
            true,
            i(Base::Container),
            &[
                Slot::Big(
                    c("ContainerGallery", i(Base::Container))
                        .k("O")
                        .l(n_!("Container"))
                        .cmd("window.containerAdd")
                        .menu(NONE)
                        .body(Body::ContainerStyles),
                ),
                // i18n: A drawn label with a line to the shape it speaks of; the button opens the gallery of them.
                Slot::Big(c("CalloutGallery", i(Base::Callout)).k("A").l(n_!("Callout")).cmd("window.callout").menu(NONE).body(Body::Callouts)),
                Slot::Big(c("QuickConnectorTool", i(Base::Connector)).k("Q").l(n_!("Connector"))),
            ],
        )
        .k("ZD"),
        g(
            "GroupInsertLinks",
            n_!("Links"),
            true,
            i(Base::Link),
            &[Slot::Big(c("HyperlinkInsert", i(Base::Link)).k("H").l(n_!("Link")).cmd("window.hyperlinks"))],
        )
        .k("ZL"),
        g(
            "GroupTextBoxText",
            n_!("Text"),
            true,
            i(Base::TextBlock),
            &[
                Slot::Big(c("TextBoxInsertMenu", i(Base::TextBlock)).k("X").l(n_!("Text Box")).split(TEXT_BOX_ITEMS).cmd("tool.text")),
                Slot::Stack(&[
                    c("ScreenTip", i(Base::Callout)).k("S").l(n_!("ScreenTip")).cmd("window.screenTip"),
                    // i18n: A thing made by another program, put into the drawing whole.
                    c("OleObjectctInsert", i(Base::Window)).k("J").l(n_!("Object")),
                    // i18n: A field in a text: a value the program writes there, such as the date or a value of the shape data.
                    c("FieldInsert", i(Base::Mark)).k("T").l(n_!("Field")).cmd("window.field"),
                ]),
                Slot::Big(c("SymbolInsertGallery", i(Base::Symbol)).k("U").l(n_!("Symbol")).menu(SYMBOL_ITEMS)),
            ],
        )
        .k("ZT"),
    ],
};
