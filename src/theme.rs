//! Colors for the interface and for syntax highlighting.

use std::str::FromStr;

use ratatui::style::Color;
use syntect::highlighting::{
    Color as SColor, FontStyle, ScopeSelectors, StyleModifier, Theme as SynTheme, ThemeItem, ThemeSettings,
};

#[derive(Clone)]
pub struct Theme {
    pub name: &'static str,
    pub bg: Color,
    pub panel: Color,
    pub elevated: Color,
    pub border: Color,
    pub fg: Color,
    pub muted: Color,
    pub dim: Color,
    pub faint: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub selection: Color,
    pub selection_dim: Color,
    pub line_hl: Color,
    pub hover: Color,
    pub find_match: Color,
    pub find_current: Color,
    pub added: Color,
    pub modified: Color,
    pub deleted: Color,
    pub untracked: Color,
    pub ignored: Color,
    pub warn_bg: Color,
    pub warn_fg: Color,
    pub error: Color,
    pub syntax: SynTheme,
}

fn hex(s: &str) -> (u8, u8, u8) {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0);
    ((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

fn c(s: &str) -> Color {
    let (r, g, b) = hex(s);
    Color::Rgb(r, g, b)
}

fn sc(s: &str) -> SColor {
    let (r, g, b) = hex(s);
    SColor { r, g, b, a: 0xff }
}

struct Syn<'a> {
    fg: &'a str,
    comment: &'a str,
    keyword: &'a str,
    string: &'a str,
    number: &'a str,
    function: &'a str,
    kind: &'a str,
    property: &'a str,
    operator: &'a str,
    punct: &'a str,
    tag: &'a str,
    constant: &'a str,
    heading: &'a str,
}

fn build_syntax(bg: &str, s: &Syn) -> SynTheme {
    let item = |scope: &str, fg: &str, style: Option<FontStyle>| ThemeItem {
        scope: ScopeSelectors::from_str(scope).unwrap_or_default(),
        style: StyleModifier { foreground: Some(sc(fg)), background: None, font_style: style },
    };
    let italic = Some(FontStyle::ITALIC);
    let bold = Some(FontStyle::BOLD);
    SynTheme {
        name: Some("artemys".into()),
        author: None,
        settings: ThemeSettings { foreground: Some(sc(s.fg)), background: Some(sc(bg)), ..Default::default() },
        scopes: vec![
            item("comment, punctuation.definition.comment", s.comment, italic),
            item("string, string.quoted, punctuation.definition.string", s.string, None),
            item("constant.character.escape, string.regexp", s.operator, None),
            item("constant.numeric, constant.language, constant.other", s.number, None),
            item("constant.language.boolean, constant.language.null", s.number, None),
            item("keyword, storage, storage.type, storage.modifier, keyword.control", s.keyword, None),
            item("keyword.operator, punctuation.accessor, punctuation.separator.namespace", s.operator, None),
            item("keyword.operator.word, keyword.operator.new, keyword.operator.logical.python", s.keyword, None),
            item(
                "entity.name.function, support.function, meta.function-call.generic, variable.function",
                s.function,
                None,
            ),
            item(
                "entity.name.type, entity.name.class, entity.name.struct, entity.name.enum, entity.name.trait, support.type, support.class, storage.type.primitive, entity.other.inherited-class",
                s.kind,
                None,
            ),
            item("entity.name.tag, meta.tag.sgml", s.tag, None),
            item("entity.other.attribute-name", s.number, None),
            item(
                "variable.other.member, variable.other.property, meta.property-name, support.type.property-name, entity.name.tag.yaml, meta.mapping.key, string.unquoted.key",
                s.property,
                None,
            ),
            item("meta.object-literal.key, entity.name.label", s.property, None),
            item("variable.parameter", s.fg, None),
            item("variable.language, variable.language.this, variable.language.self", s.keyword, italic),
            item("entity.name.constant, variable.other.constant, constant.other.caps", s.constant, None),
            item("punctuation, meta.brace, punctuation.section, punctuation.terminator", s.punct, None),
            item("entity.name.namespace, entity.name.module, meta.path", s.kind, None),
            item("support.macro, entity.name.macro, meta.macro", s.function, None),
            item("meta.annotation, meta.decorator, punctuation.definition.annotation", s.number, None),
            item("markup.heading, entity.name.section, punctuation.definition.heading", s.heading, bold),
            item("markup.bold", s.number, bold),
            item("markup.italic", s.keyword, italic),
            item("markup.underline.link, markup.link, string.other.link", s.function, None),
            item("markup.raw, markup.inline.raw, markup.fenced_code", s.string, None),
            item("markup.quote", s.comment, italic),
            item("markup.list.numbered, markup.list.unnumbered, punctuation.definition.list_item", s.tag, None),
            item("markup.inserted, meta.diff.header.to-file", s.string, None),
            item("markup.deleted, meta.diff.header.from-file", s.property, None),
            item("markup.changed", s.number, None),
            item("invalid", s.property, None),
        ],
    }
}

impl Theme {
    pub fn by_name(name: &str) -> Theme {
        match name {
            "light" => Theme::light(),
            _ => Theme::dark(),
        }
    }

    pub fn dark() -> Theme {
        let bg = "#282c33";
        Theme {
            name: "dark",
            bg: c(bg),
            panel: c("#2f343e"),
            elevated: c("#363c47"),
            border: c("#464b57"),
            fg: c("#dce0e5"),
            muted: c("#a9afbc"),
            dim: c("#6b717d"),
            faint: c("#3b414d"),
            accent: c("#74ade8"),
            on_accent: c("#1b1e24"),
            selection: c("#3d4f66"),
            selection_dim: c("#373e4a"),
            line_hl: c("#2e333c"),
            hover: c("#3a404b"),
            find_match: c("#4a4536"),
            find_current: c("#7a6a2c"),
            added: c("#a1c181"),
            modified: c("#dec184"),
            deleted: c("#d07277"),
            untracked: c("#a1c181"),
            ignored: c("#5e6470"),
            warn_bg: c("#4d4230"),
            warn_fg: c("#f0d79a"),
            error: c("#d07277"),
            syntax: build_syntax(
                bg,
                &Syn {
                    fg: "#dce0e5",
                    comment: "#6f7684",
                    keyword: "#b477cf",
                    string: "#a1c181",
                    number: "#bf956a",
                    function: "#73ade9",
                    kind: "#6eb4bf",
                    property: "#d07277",
                    operator: "#6eb4bf",
                    punct: "#acb2be",
                    tag: "#74ade8",
                    constant: "#dfc184",
                    heading: "#73ade9",
                },
            ),
        }
    }

    pub fn light() -> Theme {
        let bg = "#fafafa";
        Theme {
            name: "light",
            bg: c(bg),
            panel: c("#efeff0"),
            elevated: c("#ffffff"),
            border: c("#c9c9cc"),
            fg: c("#242529"),
            muted: c("#58585a"),
            dim: c("#9a9aa0"),
            faint: c("#e4e4e6"),
            accent: c("#4f6fd8"),
            on_accent: c("#ffffff"),
            selection: c("#d0d9f7"),
            selection_dim: c("#e2e6f3"),
            line_hl: c("#f1f1f2"),
            hover: c("#e6e6e8"),
            find_match: c("#f5e6b8"),
            find_current: c("#eac65a"),
            added: c("#4b8b3b"),
            modified: c("#a8770f"),
            deleted: c("#c0453a"),
            untracked: c("#4b8b3b"),
            ignored: c("#a8a8ad"),
            warn_bg: c("#fbefcf"),
            warn_fg: c("#6b4e00"),
            error: c("#c0453a"),
            syntax: build_syntax(
                bg,
                &Syn {
                    fg: "#242529",
                    comment: "#9c9ca2",
                    keyword: "#a449ab",
                    string: "#649f57",
                    number: "#ad6e25",
                    function: "#5b79e3",
                    kind: "#3882b7",
                    property: "#d3604f",
                    operator: "#3882b7",
                    punct: "#4d4f52",
                    tag: "#5b79e3",
                    constant: "#a8770f",
                    heading: "#5b79e3",
                },
            ),
        }
    }
}

pub fn to_color(c: SColor) -> Color {
    Color::Rgb(c.r, c.g, c.b)
}
